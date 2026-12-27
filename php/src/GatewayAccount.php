<?php

namespace Negahi\Pardakht;

use SensitiveParameter;

/**
 * One account at a gateway, as the application keeps it, for example in a table
 * that its admins edit. Pardakht::gatewaysUsing() returns a list of these.
 */
final class GatewayAccount
{
    /**
     * @param  string  $name  its own name, which each payment keeps; never give it to another account
     * @param  string  $driver  the gateway, such as "zarinpal", or the class of your own Driver
     * @param  array<string, mixed>  $settings  what the gateway's entry in config/pardakht.php has
     * @param  bool  $active  false takes no new payments; those that started can still be verified and refunded
     * @param  int  $priority  the lowest number goes first
     * @param  Money|null  $limit  the most that one payment may have
     */
    public function __construct(
        public readonly string $name,
        public readonly string $driver,
        #[SensitiveParameter] public readonly array $settings,
        public readonly bool $active = true,
        public readonly int $priority = 0,
        public readonly ?Money $limit = null,
    ) {}
}
