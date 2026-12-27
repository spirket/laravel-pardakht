<?php

namespace Negahi\Pardakht\Gateways;

use Negahi\Pardakht\Account;
use Negahi\Pardakht\Address;
use Negahi\Pardakht\Body;
use Negahi\Pardakht\Code;
use Negahi\Pardakht\Identity;
use Negahi\Pardakht\Matching;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\PaymentException;
use Negahi\Pardakht\Payout;
use Negahi\Pardakht\Person;
use Negahi\Pardakht\Response;
use Negahi\Pardakht\Status;

/**
 * NextPay's payouts and inquiries.
 *
 * @see https://nextpay.org/nx/docs-withdraw
 * @see https://nextpay.org/nx/docs-inquiry
 *
 * @internal
 */
trait NextPayServices
{
    /** From the balance, which also pays the fee. NextPay needs the name of the account's owner in extra, under "name". */
    public function sendPayout(Payout $payout): void
    {
        if (! is_string($payout->extra['name'] ?? null) || $payout->extra['name'] === '') {
            throw new PaymentException(Code::InvalidRequest, '', "NextPay needs the name of the account's owner in extra");
        }
        if (preg_match('/^[A-Za-z0-9_-]+$/D', $payout->id) !== 1) {
            throw new PaymentException(Code::InvalidRequest, '', 'NextPay takes only letters, digits, - and _ in the id');
        }
        $payout->trackingCode = $this->pay('checkout_withoutfee', $payout->extra + [
            'amount' => $payout->amount->rials,
            'currency' => 'IRR',
            'sheba' => substr($payout->iban, 2),
            'tracker' => $payout->id,
        ])->text('trace');
    }

    /**
     * NextPay explains only the status Completed. Any other is UnknownResult with
     * NextPay's own word, and the payout keeps its status.
     */
    public function payoutStatus(Payout $payout): void
    {
        $res = $this->pay('get_checkout_status_tracker', ['tracker' => $payout->id]);
        $payout->trackingCode = $res->text('checkoutId') ?: $payout->trackingCode;
        $payout->reference = $res->text('trackingNumber') ?: $payout->reference;
        if ($res->text('status') !== 'Completed') {
            throw new PaymentException(Code::UnknownResult, $res->text('status'), $res->text('statusDescription'));
        }
        $payout->status = Status::Paid;
    }

    /** What can be paid out. */
    public function balance(): Money
    {
        return Money::rial($this->pay('get_balance', [])->int('withdrawableBalanceIRR'));
    }

    /** @param  array<string, mixed>  $form */
    private function pay(string $method, array $form): Response
    {
        if ($this->setting('wid') === '') {
            throw new PaymentException(Code::Unsupported, '', "this needs NextPay's wid and auth");
        }

        return $this->service("gateway/$method", [], $form + ['wid' => $this->setting('wid'), 'auth' => $this->setting('auth')]);
    }

    /** Only of a card. NextPay doesn't document what it answers for an IBAN. */
    public function accountOf(string $cardOrIban): Account
    {
        if (str_starts_with($cardOrIban, 'IR')) {
            throw new PaymentException(Code::Unsupported, '', 'NextPay finds only the account of a card');
        }
        $data = $this->inquire('fullcard', ['card' => $cardOrIban]);
        $iban = $data->text('iban');
        $name = $data->text('name');

        return new Account($iban === '' || str_starts_with($iban, 'IR') ? $iban : "IR$iban", '', '', $name === '' ? [] : [$name], null);
    }

    /** A national code with a mobile number (Shahkar). */
    public function match(Person $person): Matching
    {
        if ($person->given() !== 'nationalCode,mobile') {
            throw new PaymentException(Code::Unsupported, '', "NextPay can't compare ".$person->given());
        }

        return new Matching($this->inquire('shahkar', ['national_id' => $person->nationalCode, 'mobile' => $person->mobile])->true('match'));
    }

    public function identityOf(string $nationalCode, string $birthDate): Identity
    {
        $data = $this->inquire('sabtahval', [
            'national_id' => $nationalCode,
            'birth_year' => substr($birthDate, 0, 4),
            'birth_month' => substr($birthDate, 4, 2),
            'birth_day' => substr($birthDate, 6),
        ]);
        if (! $data->true('match')) {
            throw new PaymentException(Code::NotFound, '', "the national code and the birth date don't belong together");
        }

        return new Identity($data->text('first_name'), $data->text('last_name'), $data->text('father_name'), '', $data->text('is_alive') === '1');
    }

    /** NextPay has no addresses. */
    public function addressOf(string $postalCode): Address
    {
        throw new PaymentException(Code::Unsupported, '', 'NextPay has no addresses');
    }

    /** @param  array<string, string>  $form */
    private function inquire(string $method, array $form): Body
    {
        if ($this->setting('inquiry_api') === '') {
            throw new PaymentException(Code::Unsupported, '', "this needs NextPay's inquiry_api");
        }

        return $this->service("inquiry/$method", self::INQUIRY_CODES, $form + ['inquiry_api' => $this->setting('inquiry_api')])->at('data');
    }

    /**
     * @param  array<array-key, Code>  $codes
     * @param  array<string, mixed>  $form
     */
    private function service(string $path, array $codes, array $form): Response
    {
        $res = $this->client->send("https://nextpay.org/nx/$path", form: $form);
        if ($res->text('code') !== '200') {
            throw $res->failure($codes, $res->text('code'), $res->text('message') ?: $res->text('error'));
        }

        return $res;
    }
}
