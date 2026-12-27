<?php

namespace Negahi\Pardakht\Facades;

use Closure;
use Illuminate\Container\Container;
use Illuminate\Support\Facades\Facade;
use Negahi\Pardakht\GatewayAccount;
use Negahi\Pardakht\PardakhtServiceProvider;

/**
 * @method static \Negahi\Pardakht\Payment start(\Negahi\Pardakht\Order $order)
 * @method static \Illuminate\Http\RedirectResponse|\Illuminate\Http\Response redirect(\Negahi\Pardakht\Payment $payment)
 * @method static \Negahi\Pardakht\Payment verify(\Negahi\Pardakht\Payment $payment, \Illuminate\Http\Request|array<string, mixed>|null $callback)
 * @method static \Negahi\Pardakht\Payment settle(\Negahi\Pardakht\Payment $payment)
 * @method static \Negahi\Pardakht\Payment reverse(\Negahi\Pardakht\Payment $payment)
 * @method static \Negahi\Pardakht\Refund refund(\Negahi\Pardakht\Payment $payment, \Negahi\Pardakht\Refund $refund)
 * @method static void deliver(\Negahi\Pardakht\Payment $payment, \Negahi\Pardakht\Delivery $delivery)
 * @method static \Negahi\Pardakht\Payment update(\Negahi\Pardakht\Payment $payment, \Negahi\Pardakht\Order $order)
 * @method static list<\Negahi\Pardakht\Info> gateways()
 * @method static list<\Negahi\Pardakht\Info> available(\Negahi\Pardakht\Money $amount)
 * @method static \Negahi\Pardakht\Payment status(\Negahi\Pardakht\Payment $payment)
 * @method static \Negahi\Pardakht\Refund refundStatus(\Negahi\Pardakht\Payment $payment, \Negahi\Pardakht\Refund $refund)
 * @method static \Negahi\Pardakht\Account accountOf(string $gateway, string $cardOrIban)
 * @method static \Negahi\Pardakht\Matching match(string $gateway, \Negahi\Pardakht\Person $person)
 * @method static \Negahi\Pardakht\Identity identityOf(string $gateway, string $nationalCode, string $birthDate)
 * @method static \Negahi\Pardakht\Address addressOf(string $gateway, string $postalCode)
 * @method static \Negahi\Pardakht\Photos photosOf(string $gateway, string $nationalCode, string $birthDate)
 * @method static \Negahi\Pardakht\Foreigner foreignerOf(string $gateway, string $fida)
 * @method static \Negahi\Pardakht\Company companyOf(string $gateway, string $nationalId)
 * @method static \Negahi\Pardakht\Signers signersOf(string $gateway, string $nationalId)
 * @method static \Negahi\Pardakht\Money balanceOf(string $gateway)
 * @method static \Negahi\Pardakht\Payout sendPayout(\Negahi\Pardakht\Payout $payout)
 * @method static \Negahi\Pardakht\Payout payoutStatus(\Negahi\Pardakht\Payout $payout)
 * @method static \Negahi\Pardakht\Payout cancelPayout(\Negahi\Pardakht\Payout $payout)
 * @method static \Negahi\Pardakht\Payment|null find(string $id)
 * @method static \Illuminate\Support\Collection<int, \stdClass> history(string $id)
 *
 * @see \Negahi\Pardakht\Pardakht
 */
final class Pardakht extends Facade
{
    /**
     * Takes the accounts from the application, for example from a table that its
     * admins edit, and not from the config. It is called once in each operation, and
     * its answer is never kept, so a change works at once in Octane and in queue
     * workers too. When it returns nothing, the config's gateways are used.
     *
     * Call it in the boot method of a service provider. Null removes it.
     *
     * @param  (Closure(): (iterable<GatewayAccount>|null))|null  $resolver
     */
    public static function gatewaysUsing(?Closure $resolver): void
    {
        $app = Container::getInstance();
        $app->forgetInstance(PardakhtServiceProvider::RESOLVER);
        if ($resolver !== null) {
            $app->instance(PardakhtServiceProvider::RESOLVER, $resolver);
        }
    }

    protected static function getFacadeAccessor(): string
    {
        return \Negahi\Pardakht\Pardakht::class;
    }
}
