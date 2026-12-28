<?php

namespace Negahi\Pardakht\Tests;

use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Http;
use Negahi\Pardakht\Facades\Pardakht;
use Negahi\Pardakht\Money;
use Negahi\Pardakht\Order;

/** The gateways that ask for more than a key. */
final class SigningTest extends TestCase
{
    /** The bank opens the envelope with its private key. */
    public function test_the_envelope_of_irankish(): void
    {
        $private = openssl_pkey_new(['private_key_bits' => 2048]);
        $this->assertNotFalse($private);
        $public = openssl_pkey_get_details($private)['key'] ?? '';
        $this->gateway('irankish', 'irankish', terminal_id: '08001234', acceptor_id: '99', password: '0A1B2C3D4E5F6071', public_key: str_replace("\n", '\n', $public));
        Http::fake(['*' => Http::response(['responseCode' => '00', 'result' => ['token' => 'T']])]);

        Pardakht::start(new Order('1001', Money::rial(250_000), 'https://shop.test/callback'));

        Http::assertSent(function (Request $request) use ($private): bool {
            $envelope = $request['authenticationEnvelope'];
            openssl_private_decrypt((string) hex2bin($envelope['data']), $proof, $private);
            $sealed = openssl_encrypt((string) hex2bin('080012340A1B2C3D4E5F607100000025000000'), 'aes-128-cbc', substr($proof, 0, 16), OPENSSL_RAW_DATA, (string) hex2bin($envelope['iv']));

            return substr($proof, 16) === hash('sha256', (string) $sealed, true);
        });
    }

    public function test_the_signature_of_azki(): void
    {
        $key = '000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f';
        $this->gateway('azki', 'azki', merchant_id: '77', key: $key);
        Http::fake(['*' => Http::response(['rsCode' => 0, 'result' => ['ticket_id' => 'T', 'payment_uri' => 'https://azki.test']])]);

        Pardakht::start(new Order('1001', Money::rial(250_000), 'https://shop.test/callback'));

        Http::assertSent(static function (Request $request) use ($key): bool {
            $text = openssl_decrypt((string) hex2bin($request->header('Signature')[0]), 'aes-256-cbc', (string) hex2bin($key), OPENSSL_RAW_DATA, str_repeat("\0", 16));

            return preg_match("~^/payment/purchase#\d+#POST#$key$~", (string) $text) === 1;
        });
    }
}
