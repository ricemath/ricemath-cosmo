<?php

declare(strict_types=1);

namespace RiceMath\Cosmo;

/**
 * The result of a call with measured inputs. Read $note after each call: a call can succeed
 * and still carry a note. $noteText is the text of the note, or '' when there is none.
 */
final readonly class MeasuredOut
{
    public const NOTE_NEAR_LIMIT = 1;
    public const NOTE_UNAVAILABLE = 2;

    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
    ) {
    }

    /** Return the kind of the note: 0 none, 1 near a limit, 2 unavailable. */
    public function noteKind(): int
    {
        return $this->note & 0xFF;
    }
}
