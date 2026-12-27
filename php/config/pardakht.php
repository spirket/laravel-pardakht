<?php

use Negahi\Pardakht\Gateways;

return [
    // The gateway of an order that names none. When it is null, the first one below that has settings.
    'default' => env('PARDAKHT_GATEWAY'),

    // How many seconds one request to a gateway may take.
    'timeout' => env('PARDAKHT_TIMEOUT', 30),

    // Adds what is sent and received to the log, without the secrets.
    'log_bodies' => env('PARDAKHT_LOG_BODIES', false),

    // The log channel, or null for the default one.
    'log' => env('PARDAKHT_LOG_CHANNEL'),

    // The cache store for locks, access tokens, and verified payments, or null for the default one.
    // All servers of the application must share it.
    'cache' => env('PARDAKHT_CACHE_STORE'),

    // Keeps payments and their events in two tables. Publish their migration first:
    // php artisan vendor:publish --tag=pardakht-migrations
    'store' => env('PARDAKHT_STORE', false),

    // The gateways when Pardakht::gatewaysUsing() gives no accounts.
    // A gateway is active when its settings are in .env, and all of these can be active at once.
    // For a second account, copy an entry under another name, such as 'shop2'.
    'gateways' => [
        // Facilitators
        'zarinpal' => [
            'driver' => Gateways\Zarinpal::class,
            'merchant_id' => env('ZARINPAL_MERCHANT_ID'),
            'sandbox' => env('ZARINPAL_SANDBOX', false),
            // For refunds: a token of the panel, and the gateway's number there.
            'access_token' => env('ZARINPAL_ACCESS_TOKEN'),
            'terminal_id' => env('ZARINPAL_TERMINAL_ID'),
        ],
        'zibal' => [
            'driver' => Gateways\Zibal::class,
            'merchant' => env('ZIBAL_MERCHANT'), // "zibal" is for tests
            // For refunds, which leave the company's bank account that is connected to Zibal.
            'access_token' => env('ZIBAL_ACCESS_TOKEN'),
            'account_id' => env('ZIBAL_ACCOUNT_ID'),
        ],
        'jibit' => [
            'driver' => Gateways\Jibit::class,
            'api_key' => env('JIBIT_API_KEY'),
            'secret_key' => env('JIBIT_SECRET_KEY'),
            // The inquiries (IDE) and the payouts (Cobank) have their own keys. One product is enough.
            'inquiry_api_key' => env('JIBIT_INQUIRY_API_KEY'),
            'inquiry_secret_key' => env('JIBIT_INQUIRY_SECRET_KEY'),
            'payout_api_key' => env('JIBIT_PAYOUT_API_KEY'),
            'payout_secret_key' => env('JIBIT_PAYOUT_SECRET_KEY'),
            'payout_iban' => env('JIBIT_PAYOUT_IBAN'), // the account that payouts leave
            // The checks of the payer that Jibit turned on for you: national_code,cards
            'payer_checks' => env('JIBIT_PAYER_CHECKS'),
        ],
        'vandar' => [
            'driver' => Gateways\Vandar::class,
            'api_key' => env('VANDAR_API_KEY'),
            // Refunds, payouts, and inquiries. Vandar replaces the refresh token at each use, and the
            // newest is only in the cache: use a store that keeps its data.
            'business' => env('VANDAR_BUSINESS'),
            'refresh_token' => env('VANDAR_REFRESH_TOKEN'),
        ],
        'payping' => [
            'driver' => Gateways\PayPing::class,
            'token' => env('PAYPING_TOKEN'),
        ],
        'nextpay' => [
            'driver' => Gateways\NextPay::class,
            'api_key' => env('NEXTPAY_API_KEY'),
            // The payouts and the inquiries have their own keys. One product is enough.
            'wid' => env('NEXTPAY_WID'),
            'auth' => env('NEXTPAY_AUTH'),
            'inquiry_api' => env('NEXTPAY_INQUIRY_API'),
        ],
        'aqayepardakht' => [
            'driver' => Gateways\AqayePardakht::class,
            'pin' => env('AQAYEPARDAKHT_PIN'), // "sandbox" is for tests
            // For the status of payments, and for payouts.
            'account' => env('AQAYEPARDAKHT_ACCOUNT'),
            'code' => env('AQAYEPARDAKHT_CODE'),
        ],
        'novinopay' => [
            'driver' => Gateways\NovinoPay::class,
            'merchant_id' => env('NOVINOPAY_MERCHANT_ID'), // "test" is for tests
        ],
        'sepal' => [
            'driver' => Gateways\Sepal::class,
            'api_key' => env('SEPAL_API_KEY'),
            'sandbox' => env('SEPAL_SANDBOX', false),
        ],
        'paystar' => [
            'driver' => Gateways\PayStar::class,
            'gateway_id' => env('PAYSTAR_GATEWAY_ID'),
            'sign_key' => env('PAYSTAR_SIGN_KEY'),
        ],
        'bitpay' => [
            'driver' => Gateways\BitPay::class,
            'api_key' => env('BITPAY_API_KEY'),
        ],
        'shepa' => [
            'driver' => Gateways\Shepa::class,
            'api_key' => env('SHEPA_API_KEY'),
            'sandbox' => env('SHEPA_SANDBOX', false),
        ],
        'parspal' => [
            'driver' => Gateways\ParsPal::class,
            'api_key' => env('PARSPAL_API_KEY'),
            'sandbox' => env('PARSPAL_SANDBOX', false),
        ],
        'irandargah' => [
            'driver' => Gateways\IranDargah::class,
            'token' => env('IRANDARGAH_TOKEN'),
            'sandbox' => env('IRANDARGAH_SANDBOX', false),
        ],
        'payfa' => [
            'driver' => Gateways\Payfa::class,
            'api_key' => env('PAYFA_API_KEY'),
        ],
        'sepordeh' => [
            'driver' => Gateways\Sepordeh::class,
            'merchant_id' => env('SEPORDEH_MERCHANT_ID'),
            'sandbox' => env('SEPORDEH_SANDBOX', false),
        ],

        // Banks
        'saman' => [
            'driver' => Gateways\Saman::class,
            'terminal_id' => env('SAMAN_TERMINAL_ID'),
        ],
        'mellat' => [
            'driver' => Gateways\Mellat::class,
            'terminal_id' => env('MELLAT_TERMINAL_ID'),
            'username' => env('MELLAT_USERNAME'),
            'password' => env('MELLAT_PASSWORD'),
        ],
        'parsian' => [
            'driver' => Gateways\Parsian::class,
            'pin' => env('PARSIAN_PIN'),
        ],
        'sadad' => [
            'driver' => Gateways\Sadad::class,
            'merchant_id' => env('SADAD_MERCHANT_ID'),
            'terminal_id' => env('SADAD_TERMINAL_ID'),
            'key' => env('SADAD_KEY'),
        ],
        'pasargad' => [
            'driver' => Gateways\Pasargad::class,
            'username' => env('PASARGAD_USERNAME'),
            'password' => env('PASARGAD_PASSWORD'),
            'terminal_number' => env('PASARGAD_TERMINAL_NUMBER'),
            'url' => env('PASARGAD_URL', 'https://pep.shaparak.ir/dorsa1'),
            'payer_checks' => env('PASARGAD_PAYER_CHECKS'), // those of your contract: national_code,mobile
        ],
        'irankish' => [
            'driver' => Gateways\IranKish::class,
            'terminal_id' => env('IRANKISH_TERMINAL_ID'),
            'acceptor_id' => env('IRANKISH_ACCEPTOR_ID'),
            'password' => env('IRANKISH_PASSWORD'),
            'public_key' => env('IRANKISH_PUBLIC_KEY'),
            'payer_checks' => env('IRANKISH_PAYER_CHECKS'), // national_code, when IranKish turned it on
        ],
        'asanpardakht' => [
            'driver' => Gateways\AsanPardakht::class,
            'username' => env('ASANPARDAKHT_USERNAME'),
            'password' => env('ASANPARDAKHT_PASSWORD'),
            'merchant_config_id' => env('ASANPARDAKHT_MERCHANT_CONFIG_ID'),
        ],
        'sepehr' => [
            'driver' => Gateways\Sepehr::class,
            'terminal_id' => env('SEPEHR_TERMINAL_ID'),
        ],

        // Buy now, pay later
        'digipay' => [
            'driver' => Gateways\Digipay::class,
            'client_id' => env('DIGIPAY_CLIENT_ID'),
            'client_secret' => env('DIGIPAY_CLIENT_SECRET'),
            'username' => env('DIGIPAY_USERNAME'),
            'password' => env('DIGIPAY_PASSWORD'),
            'url' => env('DIGIPAY_URL', 'https://api.mydigipay.com/digipay/api'),
        ],
        'torobpay' => [
            'driver' => Gateways\TorobPay::class,
            'client_id' => env('TOROBPAY_CLIENT_ID'),
            'client_secret' => env('TOROBPAY_CLIENT_SECRET'),
            'username' => env('TOROBPAY_USERNAME'),
            'password' => env('TOROBPAY_PASSWORD'),
            'url' => env('TOROBPAY_URL', 'https://cpg.torobpay.com'),
        ],
        'snapppay' => [
            'driver' => Gateways\SnappPay::class,
            'client_id' => env('SNAPPPAY_CLIENT_ID'),
            'client_secret' => env('SNAPPPAY_CLIENT_SECRET'),
            'username' => env('SNAPPPAY_USERNAME'),
            'password' => env('SNAPPPAY_PASSWORD'),
            'url' => env('SNAPPPAY_URL', 'https://api.snapppay.ir'),
        ],
        'azki' => [
            'driver' => Gateways\Azki::class,
            'merchant_id' => env('AZKI_MERCHANT_ID'),
            'key' => env('AZKI_KEY'),
            'url' => env('AZKI_URL', 'https://api.azkivam.com'),
        ],
        'tara' => [
            'driver' => Gateways\Tara::class,
            'username' => env('TARA_USERNAME'),
            'password' => env('TARA_PASSWORD'),
            'service_id' => env('TARA_SERVICE_ID', '101'),
            'url' => env('TARA_URL', 'https://pay.tara360.ir'),
        ],
        'bajet' => [
            'driver' => Gateways\Bajet::class,
            'username' => env('BAJET_USERNAME'),
            'password' => env('BAJET_PASSWORD'),
            'terminal_id' => env('BAJET_TERMINAL_ID'),
            'url' => env('BAJET_URL', 'https://jetpay.mybajet.ir'),
        ],
        'vibe' => [
            'driver' => Gateways\Vibe::class,
            'api_key' => env('VIBE_API_KEY'),
        ],
        'etebarino' => [
            'driver' => Gateways\Etebarino::class,
            'merchant_code' => env('ETEBARINO_MERCHANT_CODE'),
            'terminal_code' => env('ETEBARINO_TERMINAL_CODE'),
            'username' => env('ETEBARINO_USERNAME'),
            'password' => env('ETEBARINO_PASSWORD'),
        ],

        // Pays without a bank, for development. It refuses to work in production.
        'fake' => [
            'driver' => Gateways\Fake::class,
            'enabled' => env('PARDAKHT_FAKE', false),
        ],
    ],
];
