<?php

namespace Negahi\Pardakht;

/** A gateway's answer. */
final class Response extends Body
{
    /** @param  array<string, list<string>>  $headers */
    public function __construct(
        public readonly int $status,
        /** For the gateways that answer with something other than JSON. */
        public readonly string $raw,
        private readonly array $headers = [],
        ?string $json = null,
    ) {
        parent::__construct(Body::parse($json ?? $raw)->value);
    }

    /** A header, or nothing when the answer doesn't have it. */
    public function header(string $name): string
    {
        return array_change_key_case($this->headers)[strtolower($name)][0] ?? '';
    }

    /**
     * Whether the HTTP status is a 2xx, and the answer is not a web page: a gateway
     * that is closed for repairs can send one with the status 200.
     */
    public function ok(): bool
    {
        return $this->status >= 200 && $this->status < 300 && preg_match('/^\s*<(!doctype )?html/i', $this->raw) === 0;
    }

    /**
     * The error for an answer that has a code of the gateway, or none that the
     * gateway's codes have.
     *
     * @param  array<array-key, Code>  $codes
     */
    public function failure(array $codes, string $bankCode, string $bankMessage): PaymentException
    {
        $code = $codes[$bankCode] ?? match (true) {
            $this->status === 401 => Code::InvalidCredentials,
            $this->status === 429 => Code::TooManyRequests,
            $this->status >= 500 => Code::GatewayError,
            default => Code::UnknownError,
        };

        return new PaymentException($code, $bankCode === '' ? "HTTP $this->status" : $bankCode, $bankMessage);
    }
}
