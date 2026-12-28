<?php

namespace Negahi\Pardakht;

/**
 * Hides secrets, and what tells who the customer is, before anything goes to a
 * log.
 *
 * @internal
 */
final class Mask
{
    /** The parts of field names whose values never go to a log. */
    private const SECRET = '/token|pass|secret|authorization|(?:^|_)api$|api_?key|(?:merchant|terminal)$|(?:merchant|terminal|acceptor)_?(?:id|code|number|user)|login_?account|^tid$|^pin$|^auth$|^wid$|^account$|^sign$|ticket|address|postal|national|mail|mobile|phone|cell|identity|image|fida|signature|ancestor_?name|company_?(?:id|title)|family_?id|identification|unique_?code|register_?num|fax|(?:^|full_?|payer_?|first_?|last_?|father_?|holder_?)name$|owner$|iban|sheba|birth|street|avenue|parish|house_?no|(?:account|deposit)_?number|pan$|card_?(?:no|num(?:ber)?|hash)?$|^cid$|^value$/i';

    /** Hides the middle of the IBANs, and card and mobile numbers, in text. */
    public static function text(string $text): string
    {
        return (string) preg_replace(
            ['/(?<!\d)(\d{2})\d{18}(\d{4})(?!\d)/', '/(?<!\d)(\d{6})\d{6}(\d{4})(?!\d)/', '/(?<!\d)(09\d{2}|989\d{2})\d{3}(\d{4})(?!\d)/'],
            ['$1******$2', '$1******$2', '$1***$2'],
            $text,
        );
    }

    /**
     * @param  array<array-key, mixed>  $fields
     * @param  string  $of  the name of the field that has these, which is the name of each item of a list
     * @return array<array-key, mixed>
     */
    public static function fields(array $fields, string $of = ''): array
    {
        if (isset($fields['account'], $fields['code'])) {
            $fields['code'] = '***'; // the secret of Aqaye Pardakht
        }
        foreach ($fields as $key => $value) {
            $name = is_int($key) ? $of : $key;
            $fields[$key] = is_array($value) ? self::fields($value, $name) : self::field($name, $value);
        }

        return $fields;
    }

    private static function field(string $name, mixed $value): mixed
    {
        if (! is_scalar($value) || is_bool($value) || $value === '') {
            return $value;
        }
        $masked = self::text((string) $value);

        return match (true) {
            $masked !== (string) $value => $masked,
            preg_match(self::SECRET, $name) === 1,
            $name === 'code' && preg_match('/^\d{10}$/', (string) $value) === 1 => '***', // a postal code
            default => $value,
        };
    }

    /**
     * Hides the secrets of a JSON body, and the numbers of any other.
     *
     * @return array<array-key, mixed>|string
     */
    public static function json(string $body): array|string
    {
        $fields = json_decode($body, true, 512, JSON_BIGINT_AS_STRING);

        return is_array($fields) ? self::fields($fields) : self::text($body);
    }

    public static function url(string $url): string
    {
        [$base, $query] = explode('?', $url, 2) + [1 => ''];
        if ($query === '') {
            return self::text($url);
        }
        parse_str($query, $fields);

        return self::text($base).'?'.urldecode(http_build_query(self::fields($fields)));
    }
}
