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

    // Keeps payments and their events in two tables. Run the migrations after you turn it on.
    'store' => env('PARDAKHT_STORE', false),

    // A gateway is active when its settings are in .env, and all of these can be active at once.
    // For a second account, copy an entry under another name, such as 'shop2'.
    'gateways' => [
        // Facilitators
        'zarinpal' => [
            'driver' => Gateways\Zarinpal::class,
            'merchant_id' => env('ZARINPAL_MERCHANT_ID'),
            'sandbox' => env('ZARINPAL_SANDBOX', false),
        ],
        'zibal' => [
            'driver' => Gateways\Zibal::class,
            'merchant' => env('ZIBAL_MERCHANT'), // "zibal" is for tests
        ],
        'jibit' => [
            'driver' => Gateways\Jibit::class,
            'api_key' => env('JIBIT_API_KEY'),
            'secret_key' => env('JIBIT_SECRET_KEY'),
        ],
        'vandar' => [
            'driver' => Gateways\Vandar::class,
            'api_key' => env('VANDAR_API_KEY'),
        ],
        'payping' => [
            'driver' => Gateways\PayPing::class,
            'token' => env('PAYPING_TOKEN'),
        ],
        'nextpay' => [
            'driver' => Gateways\NextPay::class,
            'api_key' => env('NEXTPAY_API_KEY'),
        ],
        'aqayepardakht' => [
            'driver' => Gateways\AqayePardakht::class,
            'pin' => env('AQAYEPARDAKHT_PIN'), // "sandbox" is for tests
        ],
        'novinopay' => [
            'driver' => Gateways\NovinoPay::class,
            'merchant_id' => env('NOVINOPAY_MERCHANT_ID'), // "test" is for tests
        ],
        'saman' => [
            'driver' => Gateways\Saman::class,
            'terminal_id' => env('SAMAN_TERMINAL_ID'),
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

        // Pays without a bank, for development. It refuses to work in production.
        'fake' => [
            'driver' => Gateways\Fake::class,
            'enabled' => env('PARDAKHT_FAKE', false),
        ],
    ],
];
