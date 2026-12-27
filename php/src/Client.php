<?php

namespace Negahi\Pardakht;

use Closure;
use Illuminate\Contracts\Cache\Repository as Cache;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\Factory;
use Psr\Log\LoggerInterface;
use Throwable;

/** Sends the requests of the gateways, and logs them. */
final class Client
{
    /** @var array<string, mixed> what the log lines of the running operation have in common */
    public array $context = [];

    public function __construct(
        private readonly Factory $http,
        private readonly Cache $cache,
        private readonly LoggerInterface $log,
        private readonly bool $logBodies,
        public int $timeout,
    ) {}

    /**
     * Sends a request once. No answer is Code::GatewayUnreachable; any answer,
     * whatever its status is, is a Response.
     *
     * @param  array<string, mixed>|null  $json
     * @param  array<string, mixed>|null  $form
     * @param  array<string, string>  $headers
     * @param  Soap|null  $soap  a call to an older service
     *
     * @throws PaymentException
     */
    public function send(string $url, ?array $json = null, ?array $form = null, array $headers = [], string $method = 'POST', ?Soap $soap = null): Response
    {
        $request = $this->http->acceptJson()->withHeaders($headers)->timeout($this->timeout)->connectTimeout(min(10, $this->timeout))->withoutRedirecting();
        if ($json !== null) {
            $request->withBody(json_encode($json, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES), 'application/json; charset=UTF-8');
        } elseif ($form !== null) {
            $request->withBody(http_build_query($form), 'application/x-www-form-urlencoded');
        } elseif ($soap !== null) {
            $request->withHeaders(['SOAPAction' => $soap->action()])->withBody($soap->xml(), 'text/xml; charset=UTF-8');
        }

        $started = hrtime(true);
        $context = ['method' => $method, 'url' => Mask::url($url)] + ($this->logBodies ? ['sent' => Mask::fields($json ?? $form ?? $soap->fields ?? [])] : []);
        try {
            $answer = $request->send($method, $url);
        } catch (ConnectionException $e) {
            $this->log('warning', 'no answer', $context + ['duration_ms' => self::since($started), 'error' => Mask::text($e->getMessage())]);

            throw new PaymentException(Code::GatewayUnreachable, previous: $e);
        }
        $body = $soap === null ? $answer->body() : Soap::leaves($answer->body());
        $this->log('info', 'request', $context + ['duration_ms' => self::since($started), 'http_status' => $answer->status()] + ($this->logBodies ? ['received' => Mask::json($body)] : []));

        return new Response($answer->status(), $answer->body(), $answer->headers(), $body);
    }

    /**
     * Sends a request with an access token, which stays in the cache as long as
     * it lives. A gateway that answers 401 did nothing, so the request goes once
     * more with a new token.
     *
     * @param  list<string>  $account  tells the tokens of two accounts apart
     * @param  Closure(): array{string, int}  $login  gets a new token and the seconds it lives
     * @param  array<string, mixed>|null  $json
     * @param  array<string, string>  $headers
     *
     * @throws PaymentException
     */
    public function sendWithToken(array $account, Closure $login, string $url, ?array $json = null, array $headers = [], string $method = 'POST'): Response
    {
        $key = self::key('token', ...$account);
        $token = $this->quietly('no cache', fn (): mixed => $this->cache->get($key));
        $cached = is_string($token);
        while (true) {
            if (! $cached) {
                $token = $this->login($key, $login, $token);
            }
            $response = $this->send($url, $json, headers: ['Authorization' => "Bearer $token"] + $headers, method: $method);
            if ($response->status !== 401 || ! $cached) {
                return $response;
            }
            $cached = false;
        }
    }

    /**
     * Gets a new token, and one is enough for all requests that need it at the
     * same time.
     *
     * @param  Closure(): array{string, int}  $login
     * @param  mixed  $ended  the token that doesn't work any more
     *
     * @throws PaymentException
     */
    private function login(string $key, Closure $login, mixed $ended): string
    {
        $lock = $this->quietly('no lock', function () use ($key): mixed {
            $lock = $this->cache->lock("$key:login", 2 * $this->timeout); // @phpstan-ignore method.notFound
            $lock->block($this->timeout);

            return $lock;
        });
        try {
            $token = $lock === null ? null : $this->quietly('no cache', fn (): mixed => $this->cache->get($key));
            if (is_string($token) && $token !== $ended) {
                return $token;
            }
            [$token, $life] = $login();
            $this->quietly('not cached', fn (): bool => $this->cache->put($key, $token, max($life - 60, 1)));

            return $token;
        } finally {
            $this->quietly('not unlocked', static fn (): mixed => $lock?->release());
        }
    }

    /**
     * Uses the newest value of a secret that its service replaces at each use, such
     * as a refresh token, and keeps the next one.
     *
     * @template T
     *
     * @param  string  $first  the application's setting; a new setting starts over
     * @param  int  $life  how many seconds the next one lives
     * @param  Closure(string): array{string, T}  $use  returns the next value, or an empty one when it stays, and a result
     * @return T
     */
    public function rotating(string $first, int $life, Closure $use): mixed
    {
        $key = self::key('rotating', $first);
        $newest = $this->quietly('no cache', fn (): mixed => $this->cache->get($key));
        $newest = is_string($newest) ? $newest : $first;
        [$next, $result] = $use($newest);
        $this->quietly("a new refresh token is lost, and the application needs one from the gateway's panel", fn (): bool => $this->cache->put($key, $next ?: $newest, $life));

        return $result;
    }

    /**
     * Keeps the receipt that the callback brought for this payment only. It is
     * for a gateway whose bank knows a payment by its receipt and not by its
     * token: without it, a customer could bring the receipt of one order to
     * another order of the same amount. Such banks take a new receipt back
     * within the hour.
     *
     * @throws PaymentException
     */
    public function claim(Payment $payment, string $receipt): void
    {
        $key = self::key('receipt', $payment->gateway, $receipt);
        $owner = $this->quietly('receipt not kept', fn (): mixed => $this->cache->add($key, $payment->token, 86400) ? $payment->token : $this->cache->get($key));
        if ($owner !== null && $owner !== $payment->token) {
            throw new PaymentException(Code::CallbackMismatch, '', 'the receipt is of another payment');
        }
    }

    /** @param  array<string, mixed>  $context */
    public function log(string $level, string $message, array $context = []): void
    {
        $this->log->log($level, "pardakht: $message", $this->context + $context);
    }

    /**
     * Does what a payment must not fail for, such as writing to the cache.
     *
     * @template T
     *
     * @param  Closure(): T  $work
     * @return T|null
     */
    public function quietly(string $message, Closure $work): mixed
    {
        try {
            return $work();
        } catch (Throwable $e) {
            $this->log('error', $message, ['error' => $e->getMessage()]);

            return null;
        }
    }

    /** Hides the parts, because a gateway's token can be a secret. */
    public static function key(string ...$parts): string
    {
        return 'pardakht:'.substr(hash('sha256', implode("\n", $parts)), 0, 40);
    }

    public static function since(int|float $started): int
    {
        return (int) ((hrtime(true) - $started) / 1e6);
    }
}
