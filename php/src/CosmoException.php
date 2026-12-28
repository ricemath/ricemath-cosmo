<?php

declare(strict_types=1);

namespace RiceMath\Cosmo;

/** The one exception of the package. It holds the error detail of the C library. */
final class CosmoException extends \RuntimeException
{
    /**
     * @param int $status the status code of the C call (0 when no call was made)
     * @param int $argumentPosition the zero-based C argument position, or -1
     * @param int $detailSet the bits 1, 2, 4, 8 and 16 of expected, found, index and the values
     */
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $status = 0,
        public readonly int $argumentPosition = -1,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $detailSet = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($message, $status);
    }

    /** Make the exception of a failed C call from its status and its error detail. */
    public static function fromDetail(int $status, \FFI\CData $detail): self
    {
        $kind = ErrorKind::fromStatus($status);
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);
        $message = $kind->name . ' (status ' . $status . ')'
            . ($field === '' ? '' : ' field=' . $field)
            . ($reason === '' ? '' : ': ' . $reason);
        return new self(
            $kind,
            $message,
            $status,
            ($status >> 8) - 1,
            $field,
            $reason,
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
        );
    }

    /** Make the exception of a library that did not load. */
    public static function loadFailure(string $message): self
    {
        return new self(ErrorKind::LoadFailure, $message);
    }
}
