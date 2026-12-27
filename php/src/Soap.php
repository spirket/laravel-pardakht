<?php

namespace Negahi\Pardakht;

/**
 * A call to one of the banks' older services. The answer is read like JSON:
 * each element that has only text is a field, by its name.
 */
final class Soap
{
    /**
     * @param  array<string, string>  $fields  in the order of the service's WSDL
     * @param  string  $wrapper  the element around the fields, which the .NET services have
     */
    public function __construct(
        public readonly string $namespace,
        public readonly string $method,
        public readonly array $fields,
        public readonly string $wrapper = '',
    ) {}

    /** What a .NET service finds the method by. The others want it empty. */
    public function action(): string
    {
        return $this->wrapper === '' ? '""' : "\"$this->namespace/$this->method\"";
    }

    public function xml(): string
    {
        $fields = '';
        foreach ($this->fields as $name => $value) {
            $fields .= "<$name>".htmlspecialchars($value, ENT_XML1 | ENT_QUOTES)."</$name>";
        }
        $call = $this->wrapper === ''
            ? "<m:$this->method xmlns:m=\"$this->namespace\">$fields</m:$this->method>"
            : "<$this->method xmlns=\"$this->namespace\"><$this->wrapper>$fields</$this->wrapper></$this->method>";

        return '<?xml version="1.0" encoding="utf-8"?><soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/"><soap:Body>'.$call.'</soap:Body></soap:Envelope>';
    }

    /** The elements that have only text, as JSON. */
    public static function leaves(string $xml): string
    {
        preg_match_all('/<(?:[\w.-]+:)?([\w.-]+)(?:\s[^>]*)?>([^<]*)<\//', $xml, $matches, PREG_SET_ORDER);
        $fields = [];
        foreach ($matches as [, $name, $text]) {
            $fields[$name] = trim(html_entity_decode($text, ENT_XML1 | ENT_QUOTES));
        }

        return $fields === [] ? $xml : json_encode($fields, JSON_THROW_ON_ERROR | JSON_INVALID_UTF8_SUBSTITUTE);
    }
}
