<?php

declare(strict_types=1);

namespace RiceMath\Cosmo;

/** The checked values of a model. h0 is in km/s/Mpc; the density fields have no unit. */
final readonly class ModelValues
{
    public function __construct(
        public float $h0,
        public float $om0,
        public float $ode0,
        public float $ogamma0,
        public float $onu0,
        public float $or0,
        public float $ok0,
        public bool $flat,
    ) {
    }

    /** Read a C struct of type rm_cosmo_model_values or rm_cosmo_model_values_f32. */
    public static function read(\FFI\CData $c): self
    {
        return new self(
            (float) $c->h0,
            (float) $c->om0,
            (float) $c->ode0,
            (float) $c->ogamma0,
            (float) $c->onu0,
            (float) $c->or0,
            (float) $c->ok0,
            (int) $c->flat !== 0,
        );
    }
}
