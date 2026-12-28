<?php

declare(strict_types=1);

namespace RiceMath\Extreme;

/** The one exception of the package. It holds the kind and the fields of the C error detail. */
final class ExtremeException extends \RuntimeException
{
    /**
     * @param ErrorKind $kind the kind of the error
     * @param int $status the status code of the C call, or 0 when no C call failed
     * @param int $position the zero-based C argument position, or -1 when no argument applies
     * @param array<string, int|float|string> $detail code, set, expected, found, index,
     *     expectedValue, foundValue, field and reason of the C error detail
     */
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $status = 0,
        public readonly int $position = -1,
        public readonly array $detail = [],
    ) {
        parent::__construct($message, $status);
    }

    /** Make the exception of a C call that returned a status other than 0. */
    public static function fromCall(int $status, \FFI\CData $detail): self
    {
        $kind = ErrorKind::fromCode($status & 255);
        $position = ($status >> 8) - 1;
        $fields = [
            'code' => $detail->code,
            'set' => $detail->set,
            'expected' => $detail->expected,
            'found' => $detail->found,
            'index' => $detail->index,
            'expectedValue' => $detail->expected_value,
            'foundValue' => $detail->found_value,
            'field' => \FFI::string($detail->field),
            'reason' => \FFI::string($detail->reason),
        ];
        $text = $kind->name . ' at position ' . $position . ', field "' . $fields['field']
            . '": ' . $fields['reason'];
        return new self($kind, $text, $status, $position, $fields);
    }

    /** Make the exception of a wrong PHP argument. */
    public static function argument(string $message): self
    {
        return new self(ErrorKind::InvalidArgument, $message);
    }

    /** The name of the C argument or output that the error is about, or an empty string. */
    public function field(): string
    {
        return (string) ($this->detail['field'] ?? '');
    }

    /** The reason from the C library, or an empty string. */
    public function reason(): string
    {
        return (string) ($this->detail['reason'] ?? '');
    }
}
