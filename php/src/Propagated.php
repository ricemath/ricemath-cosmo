<?php

declare(strict_types=1);

namespace RiceMath\Cosmo;

/** The result of a correlated propagation: the value, its deviation, the note and the gradient. */
final readonly class Propagated
{
    /** @param list<float> $gradient the partial derivatives, in the order of the inputs */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
        public array $gradient,
    ) {
    }
}
