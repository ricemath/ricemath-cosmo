<?php

declare(strict_types=1);

namespace RiceMath\Cosmo;

/** A number with a standard deviation in the unit of the value. 0 marks an exact input. */
final readonly class Measured
{
    public function __construct(
        public float $value,
        public float $stdDev = 0.0,
    ) {
    }
}
