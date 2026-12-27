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
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Payout;
use Negahi\Pardakht\Person;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Signers;
use Negahi\Pardakht\Status;

/**
 * Jibit's inquiries (IDE) and payouts (Cobank), which have their own keys.
 *
 * @see https://developers.jibit.ir
 *
 * @internal
 */
trait JibitServices
{
    /** Jibit has a code for each field, such as nationalCode.not_valid. */
    private static function inquiryCode(string $bankCode): ?Code
    {
        [$field, $problem] = explode('.', $bankCode, 2) + [1 => ''];

        return self::INQUIRY_CODES[$bankCode] ?? match (true) {
            in_array($problem, ['not_valid', 'is_required', 'length_exceeded', 'not_provided', 'too_many'], true) => Code::InvalidRequest,
            in_array($problem, ['not_found', 'owner_not_found'], true) => Code::NotFound,
            $problem === 'black_listed' => Code::NotAllowed,
            $field === 'card' && $problem !== '' => Code::InvalidState, // it is lost, expired, or stopped
            default => null,
        };
    }

    public function accountOf(string $cardOrIban): Account
    {
        $info = $this->inquire(str_starts_with($cardOrIban, 'IR') ? 'ibans' : 'cards', str_starts_with($cardOrIban, 'IR') ? ['value' => $cardOrIban] : ['iban' => 'true', 'number' => $cardOrIban])->at('ibanInfo');

        return new Account(
            $info->text('iban'),
            $info->text('bank'),
            $info->text('depositNumber'),
            array_map(static fn (Body $owner): string => trim($owner->text('firstName').' '.$owner->text('lastName')), $info->list('owners')),
            match ($info->text('status')) {
                'ACTIVE' => AccountState::Active,
                'BLOCK_WITH_DEPOSIT', 'BLOCK_WITHOUT_DEPOSIT' => AccountState::Blocked,
                'IDLE' => AccountState::Idle,
                default => null,
            },
        );
    }

    /** A national code with a mobile number (Shahkar), a card, an IBAN, or a name and birth date, a card or an IBAN with a name, and a company with a mobile number or an IBAN. */
    public function match(Person $person): Matching
    {
        $query = self::filled(['birthDate' => $person->birthDate, 'cardNumber' => $person->card, 'iban' => $person->iban, 'legalNationalCode' => $person->companyId, 'mobileNumber' => $person->mobile]);
        $national = self::filled(['nationalCode' => $person->nationalCode]);
        switch ($person->given()) {
            case 'nationalCode,birthDate,firstName,lastName':
                $res = $this->inquire('services/identity/similarity', $query + ['firstName' => $person->firstName, 'lastName' => $person->lastName] + $national);

                return Matching::names(min($res->int('firstNameSimilarityPercentage'), $res->int('lastNameSimilarityPercentage')));
            case 'card,firstName,lastName':
            case 'iban,firstName,lastName':
                $query['name'] = "$person->firstName $person->lastName";
                break;
            case 'nationalCode,mobile':
            case 'nationalCode,card':
            case 'nationalCode,iban':
            case 'nationalCode,card,birthDate':
            case 'nationalCode,iban,birthDate':
            case 'mobile,companyId':
            case 'iban,companyId':
                break;
            default:
                throw new PaymentException(Code::Unsupported, '', "Jibit can't compare ".$person->given());
        }

        return new Matching($this->inquire('services/matching', $query + $national)->true('matched'));
    }

    public function identityOf(string $nationalCode, string $birthDate): Identity
    {
        $info = $this->inquire('services/identity', ['birthDate' => $birthDate, 'nationalCode' => $nationalCode])->at('identityInfo');

        return new Identity($info->text('firstName'), $info->text('lastName'), $info->text('fatherName'), self::gender($info), $info->true('alive'));
    }

    public function addressOf(string $postalCode): Address
    {
        $info = $this->inquire('services/postal', ['code' => $postalCode])->at('addressInfo');

        return new Address($info->text('province'), $info->text('city'), $info->text('address'));
    }

    public function foreignerOf(string $fida): Foreigner
    {
        $info = $this->inquire('services/foreigners/identity', ['fida' => $fida])->at('foreignerIdentityInfo');

        return new Foreigner(
            $info->text('firstName'),
            $info->text('lastName'),
            $info->text('fatherName'),
            $info->text('birthDate'),
            self::gender($info),
            $info->text('nationality'),
            $info->text('provinceName'),
        );
    }

    public function companyOf(string $nationalId): Company
    {
        $info = $this->inquire('services/identity/legal', ['nationalCode' => $nationalId])->at('legalIdentityInfo');

        return new Company(
            $info->text('nationalCode'),
            $info->text('name'),
            $info->text('companyTypeDescription'),
            $info->text('registerNumber'),
            $info->text('registerDate'),
            $info->text('postalCode'),
            $info->text('address'),
        );
    }

    /** Jibit takes a fee for the board and one for the signers. */
    public function signersOf(string $nationalId): Signers
    {
        $info = $this->inquire('services/identity/legal', ['members' => 'true', 'nationalCode' => $nationalId, 'signHolders' => 'true'])->at('legalIdentityInfo');

        return new Signers($info->text('signatureInfo'), array_map(static fn (Body $member): Member => new Member(
            $member->text('name') ?: trim($member->text('firstName').' '.$member->text('lastName')),
            $member->text('nationalCode'),
            $member->text('position'),
            $member->text('startDate'),
            $member->text('endDate'),
        ), $info->list('members')));
    }

    private static function gender(Body $info): string
    {
        return ['MALE' => 'male', 'FEMALE' => 'female'][$info->text('gender')] ?? '';
    }

    /** @param  array<string, string>  $query */
    private function inquire(string $service, array $query): Response
    {
        return $this->service(self::INQUIRY_URL, 'inquiry', 'GET', "$service?".http_build_query($query));
    }

    /** The reason can be one of Jibit's names, such as KHARID_KALA. */
    public function sendPayout(Payout $payout): void
    {
        $this->settlement($payout, 'POST', '', $payout->extra + [
            'recordTrackId' => self::uuid($payout->id),
            'destinationIban' => $payout->iban,
            'amount' => $payout->amount->rials,
        ] + self::filled(['sourceIban' => $this->setting('payout_iban'), 'transferReason' => $payout->reason, 'requestDescription' => $payout->description]));
    }

    public function payoutStatus(Payout $payout): void
    {
        $this->settlement($payout, 'GET', '/'.self::uuid($payout->id));
    }

    /** @param  array<string, mixed>|null  $body */
    private function settlement(Payout $payout, string $method, string $path, ?array $body = null): void
    {
        $res = $this->service(self::PAYOUT_URL, 'payout', $method, "orders/settlement$path", $body);
        // Another record took the place of an archived one.
        $records = array_values(array_filter($res->list('records'), static fn (Body $record): bool => $record->text('recordType') !== 'ARCHIVE'));
        $payout->trackingCode = $res->text('referenceNumber') ?: $payout->trackingCode;
        $payout->reference = implode(',', array_filter(array_map(static fn (Body $record): string => $record->text('bankReferenceNumber'), $records))) ?: $payout->reference;
        $payout->status = self::together(array_map(static fn (Body $record): Status => match ($record->text('state')) {
            'RECEIVED', 'WAITING_FOR_FEE', 'WAITING_FOR_BALANCE', 'SOURCE_PROCESSING', 'DESTINATION_PROCESSING', 'WAITING_FOR_AUTO_RENEW' => Status::Pending,
            'TRANSFERRED' => Status::Paid,
            'CANCELLED' => Status::Canceled,
            'FAILED', 'TRANSFERRED_REVERTED' => Status::Failed,
            default => Status::Unknown,
        }, $records));
    }

    /** What is left in the account of payout_iban. */
    public function balance(): Money
    {
        $iban = $this->setting('payout_iban');
        if ($iban === '') {
            throw new PaymentException(Code::Unsupported, '', "this needs Jibit's payout_iban");
        }

        return Money::rial($this->service(self::PAYOUT_URL, 'payout', 'GET', 'orders/balance/'.rawurlencode($iban).'/aug-balance')->int('realBalance', 'remainingBalance'));
    }

    /** @param  array<string, mixed>|null  $body */
    private function service(string $url, string $product, string $method, string $path, ?array $body = null): Response
    {
        [$apiKey, $secretKey] = [$this->setting("{$product}_api_key"), $this->setting("{$product}_secret_key")];
        if ($apiKey === '') {
            throw new PaymentException(Code::Unsupported, '', "this needs Jibit's {$product}_api_key and {$product}_secret_key");
        }
        $login = function () use ($url, $apiKey, $secretKey): array {
            $res = $this->client->send($url.'tokens/generate', ['apiKey' => $apiKey, 'secretKey' => $secretKey]);

            return [$res->text('accessToken') ?: throw self::serviceFailure($res), 86400];
        };
        $res = $this->client->sendWithToken([$url, $apiKey], $login, $url.$path, $body, method: $method);

        return $res->ok() ? $res : throw self::serviceFailure($res);
    }

    private static function serviceFailure(Response $res): PaymentException
    {
        $error = $res->list('errors')[0] ?? $res;
        $code = self::inquiryCode($error->text('code'));

        return $code === null ? $res->failure(self::CODES, $error->text('code'), $error->text('message')) : new PaymentException($code, $error->text('code'), $error->text('message'));
    }

    /** The id that Jibit takes: the payout's own when it is a UUID, or one that is always the same for it. */
    private static function uuid(string $id): string
    {
        if (preg_match('/^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/D', $id) === 1) {
            return $id;
        }
        $hash = hash('sha256', $id, true);
        $hash[6] = chr(ord($hash[6]) & 0x0F | 0x80);
        $hash[8] = chr(ord($hash[8]) & 0x3F | 0x80);

        return implode('-', sscanf(bin2hex($hash), '%8s%4s%4s%4s%12s') ?? []);
    }
}
