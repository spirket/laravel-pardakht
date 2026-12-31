<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Account;
use Negahi\Pardakht\AccountState;
use Negahi\Pardakht\Address;
use Negahi\Pardakht\Body;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Company;
use Negahi\Pardakht\Foreigner;
use Negahi\Pardakht\Identity;
use Negahi\Pardakht\Matching;
use Negahi\Pardakht\Member;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Payment;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Payout;
use Negahi\Pardakht\Person;
use Negahi\Pardakht\Photos;
use Negahi\Pardakht\Refund;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Signers;
use Negahi\Pardakht\Status;

/**
 * Vandar's business API: refunds, payouts, and inquiries.
 *
 * @internal
 */
trait VandarServices
{
    /** From the wallet, and only for the payments that went through Saman or Behpardakht. */
    public function refund(Payment $payment, Refund $refund): void
    {
        if ($payment->trackingCode === '') {
            throw new PaymentException(Code::InvalidState, '', 'the payment has no trackingCode, so it was not verified');
        }
        $res = $this->call('POST', 'v3', 'transaction/'.rawurlencode($payment->trackingCode).'/refund', [
            'amount' => $refund->amount->rials,
            'payment_number' => (string) self::number($refund->id),
        ] + self::filled(['description' => $refund->reason]));
        // A big refund goes in several parts.
        $parts = [];
        foreach (self::oneOrMore($res) as $data) {
            foreach ($data->list('results') as $part) {
                $parts[] = $part->text('gateway_transaction_id');
            }
        }
        if ($parts === []) {
            throw new PaymentException(Code::UnknownResult, '', 'the answer has no refund');
        }
        $refund->status = Status::RefundPending;
        $refund->trackingCode = implode(',', $parts);
    }

    /**
     * Vandar can't find a refund by the application's id, so when its answer was
     * lost, a person must look in Vandar's panel.
     */
    public function refundStatus(Payment $payment, Refund $refund): void
    {
        if ($refund->trackingCode === '') {
            throw new PaymentException(Code::UnknownResult, '', "look for the refund in Vandar's panel");
        }
        $parts = [];
        foreach (explode(',', $refund->trackingCode) as $id) {
            $state = '';
            foreach (self::oneOrMore($this->call('GET', 'v3', 'transaction?channel=refund&id='.urlencode($id))) as $transaction) {
                if ($transaction->text('id') === $id) {
                    $state = $transaction->text('status');
                }
            }
            $parts[] = match ($state) {
                '2' => Status::Paid,
                '-2', '3' => Status::Pending,
                '-1', '-3', '-4', '-6' => Status::Failed,
                default => Status::Unknown,
            };
        }
        $refund->status = match ($status = self::together($parts)) {
            Status::Paid => Status::Refunded,
            Status::Pending => Status::RefundPending,
            default => $status,
        };
    }

    /**
     * From the wallet, or from what extra says. The reason is one of the central
     * bank's codes, such as GDDS for goods, and is required.
     */
    public function sendPayout(Payout $payout): void
    {
        if ($payout->reason === '') {
            throw new PaymentException(Code::InvalidRequest, '', 'Vandar needs a reason, such as GDDS');
        }
        if ($payout->amount->rials % 10 !== 0) {
            throw new PaymentException(Code::AmountOutOfRange, '', 'Vandar takes only whole tomans');
        }
        $res = $this->call('POST', 'v3', 'settlement/store', $payout->extra + [
            'amount' => intdiv($payout->amount->rials, 10),
            'iban' => $payout->iban,
            'track_id' => $payout->id,
            'reason_code' => $payout->reason,
        ] + self::filled(['description' => $payout->description]));
        self::settled($payout, $res->list('data', 'settlement'));
    }

    public function payoutStatus(Payout $payout): void
    {
        self::settled($payout, $this->call('GET', 'v4', 'settlement/'.rawurlencode($payout->id))->list('data', 'settlements'));
    }

    /** Only while no part of it has arrived. */
    public function cancelPayout(Payout $payout): void
    {
        self::settled($payout, $this->call('DELETE', 'v4', 'settlement/'.rawurlencode($payout->id), ['cancel_mode' => 'ALL'])->list('data', 'settlements'));
    }

    /** @param  list<Body>  $settlements */
    private static function settled(Payout $payout, array $settlements): void
    {
        $text = static fn (string $key): string => implode(',', array_filter(array_map(static fn (Body $part): string => $part->text($key), $settlements)));
        $payout->trackingCode = $text('transaction_id') ?: $payout->trackingCode;
        $payout->reference = $text('tracking_code') ?: $payout->reference;
        $payout->status = self::together(array_map(static fn (Body $part): Status => match ($part->text('status')) {
            'PENDING', 'INIT' => Status::Pending,
            'DONE' => Status::Paid,
            'CANCELED' => Status::Canceled,
            'RETURNED', 'FAILED' => Status::Failed,
            default => Status::Unknown,
        }, $settlements));
    }

    /** What the wallet can pay out. */
    public function balance(): Money
    {
        return Money::toman($this->call('GET', 'v2', 'balance')->int('data', 'wallet_deductible_amount'));
    }

    /** For a card it asks twice, with two fees. */
    public function accountOf(string $cardOrIban): Account
    {
        $iban = str_starts_with($cardOrIban, 'IR') ? $cardOrIban : $this->inquire('card-to-iban', ['card_number' => $cardOrIban])->text('iban');
        $data = $this->inquire('iban', ['iban' => $iban]);

        return new Account(
            $iban,
            $data->text('bank_name'),
            $data->text('account_number'),
            array_map(static fn (Body $owner): string => trim($owner->text('firstName').' '.$owner->text('lastName')), $data->list('account_owners')),
            $data->text('account_description') === 'حساب فعال است' ? AccountState::Active : null,
        );
    }

    /** A national code with a mobile number (Shahkar), an IBAN, or a name and birth date, and a card with a mobile number. */
    public function match(Person $person): Matching
    {
        switch ($person->given()) {
            case 'nationalCode,mobile':
                try {
                    return new Matching($this->inquire('shahkar', ['national_code' => $person->nationalCode, 'mobile' => $person->mobile])->text('status') === 'MATCHED');
                } catch (PaymentException $e) {
                    return $e->bankCode === 'UNMATCHED' ? new Matching(false) : throw $e;
                }
            case 'nationalCode,iban':
                return new Matching($this->inquire('match-national-code-iban', ['national_code' => $person->nationalCode, 'iban' => $person->iban])->text('result') === 'MATCH');
            case 'mobile,card':
                return new Matching($this->inquire('match-mobile-card', ['mobile' => $person->mobile, 'card_number' => $person->card])->text('result') === 'MATCH');
            case 'nationalCode,birthDate,firstName,lastName':
                return Matching::names($this->inquire('kyc', [
                    'national_code' => $person->nationalCode,
                    'birthday' => $person->birthDate,
                    'first_name' => $person->firstName,
                    'last_name' => $person->lastName,
                ])->int('similarity_percentage'));
        }

        throw new PaymentException(Code::Unsupported, '', "Vandar can't compare ".$person->given());
    }

    public function identityOf(string $nationalCode, string $birthDate): Identity
    {
        $data = $this->inquire('nid', ['national_code' => $nationalCode, 'birth_date' => $birthDate, 'inquiry_type' => 'normal']);

        return new Identity($data->text('first_name'), $data->text('last_name'), $data->text('father_name'), $data->text('gender'), $data->text('aliveness') === 'alive');
    }

    public function addressOf(string $postalCode): Address
    {
        $data = $this->inquire('postal-code', ['postal_code' => $postalCode]);
        $text = [];
        foreach (['village' => '', 'parish' => '', 'pre_avenue' => '', 'avenue' => '', 'house_no' => 'پلاک ', 'building_name' => '', 'floor_no' => 'طبقه '] as $field => $before) {
            $value = trim($data->text($field));
            if ($value !== '') {
                $text[] = $before.($before !== '' && str_ends_with($value, '.0') ? substr($value, 0, -2) : $value);
            }
        }

        return new Address($data->text('state'), $data->text('location') ?: $data->text('town_ship'), implode('، ', $text));
    }

    public function photosOf(string $nationalCode, string $birthDate): Photos
    {
        $photos = [];
        foreach ($this->inquire('nid-image', ['national_code' => $nationalCode, 'birth_date' => $birthDate])->list('images') as $image) {
            $photos[$image->text('type')] = $image->text('image');
        }
        if (implode('', $photos) === '') {
            throw new PaymentException(Code::NotFound, 'image_not_found');
        }

        return new Photos($photos['Card'] ?? '', $photos['Cert'] ?? '');
    }

    public function foreignerOf(string $fida): Foreigner
    {
        $data = $this->inquire('fida', ['fida_code' => $fida]);

        return new Foreigner(
            $data->text('first_name'),
            $data->text('last_name'),
            $data->text('father_name'),
            self::day($data->text('birth_date')),
            strtolower($data->text('gender')),
            $data->text('nationality_name'),
            $data->text('province_name'),
        );
    }

    public function companyOf(string $nationalId): Company
    {
        $data = $this->inquire('company-information', ['company_national_id' => $nationalId]);

        return new Company(
            $data->text('national_id'),
            $data->text('name'),
            $data->text('company_type'),
            $data->text('register_number'),
            $data->text('register_date'),
            $data->text('post_code'),
            $data->text('address'),
        );
    }

    /** Vandar doesn't tell the national codes of the board. */
    public function signersOf(string $nationalId): Signers
    {
        $data = $this->inquire('company-signature', ['company_national_id' => $nationalId]);

        return new Signers($data->text('obligatory_signature_holders'), array_map(static fn (Body $member): Member => new Member(
            $member->text('name'),
            '',
            $member->text('position_name'),
            self::day($member->text('start_date')),
            self::day($member->text('end_date')),
        ), $data->list('board_members')));
    }

    /** The date of a time such as 2001-01-06T00:00:00. */
    private static function day(string $at): string
    {
        return explode('T', $at)[0];
    }

    /**
     * The data of an inquiry. Vandar answers 400 when it finds nothing.
     *
     * @param  array<string, string>  $body
     */
    private function inquire(string $service, array $body): Body
    {
        return $this->call('POST', 'v3', "customers/inquiry/$service", $body, static fn (Response $res): PaymentException => self::serviceFailure($res, $res->status === 400 ? Code::NotFound : null))->at('data');
    }

    /**
     * @param  array<string, mixed>|null  $body
     * @param  (\Closure(Response): PaymentException)|null  $failure
     */
    private function call(string $method, string $version, string $path, ?array $body = null, ?\Closure $failure = null): Response
    {
        [$business, $refreshToken] = [$this->setting('business'), $this->setting('refresh_token')];
        if ($refreshToken === '') {
            throw new PaymentException(Code::Unsupported, '', "this needs Vandar's business and refresh_token");
        }
        $res = $this->client->sendWithToken(
            [self::SERVICE_URL, $business, $refreshToken],
            fn (): array => $this->client->rotating($refreshToken, 10 * 86400, $this->serviceLogin(...)),
            self::SERVICE_URL."$version/business/".rawurlencode($business)."/$path",
            $body,
            method: $method,
        );
        if (! $res->ok()) {
            throw $failure === null ? self::serviceFailure($res) : $failure($res);
        }

        return $res;
    }

    /**
     * Vandar replaces the refresh token too, and the old one ends.
     *
     * @return array{string, array{string, int}}
     */
    private function serviceLogin(string $refreshToken): array
    {
        $res = $this->client->send(self::SERVICE_URL.'v3/refreshtoken', ['refreshtoken' => $refreshToken]);
        $token = $res->text('access_token') ?: throw self::serviceFailure($res);

        return [$res->text('refresh_token'), [$token, max($res->int('expires_in'), 3600)]];
    }

    /** @param  Code|null  $other  the code for what is in no list */
    private static function serviceFailure(Response $res, ?Code $other = null): PaymentException
    {
        $code = $res->text('code');
        $message = $res->text('message') ?: $res->text('error') ?: $res->text('errors', 'error');
        foreach (['track_id', 'payment_number'] as $field) {
            $wrong = $res->list('errors', $field);
            if ($wrong !== []) {
                // Both are made here, so the only thing wrong is that Vandar has it.
                return new PaymentException(Code::DuplicateOrder, $code, $wrong[0]->text() ?: $message);
            }
        }
        // Vandar says what it didn't find. Any other page of this status isn't its answer.
        if ($code === '' && $message !== '' && $res->status === 404) {
            return new PaymentException(Code::NotFound, 'HTTP 404', $message);
        }
        if ($other !== null && ! isset(self::SERVICE_CODES[$code])) {
            return new PaymentException($other, $code ?: "HTTP $res->status", $message);
        }

        return $res->failure(self::SERVICE_CODES, $code, $message);
    }

    /** @return list<Body> Vandar writes data as an object or as a list of them */
    private static function oneOrMore(Response $res): array
    {
        return $res->list('data') ?: [$res->at('data')];
    }
}
