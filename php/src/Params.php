<?php

declare(strict_types=1);

namespace RiceMath\Cosmo;

/**
 * A universe model. h0 is in km/s/Mpc, t_cmb0 in K; the other real fields have no unit.
 * kind: 0 flat (the library derives ode0), 1 curved.
 * darkEnergy: 0 Lambda, 1 constant w0, 2 w0 and wa.
 */
final readonly class Params
{
    public function __construct(
        public float $h0,
        public float $om0,
        public float $ode0 = 0.0,
        public float $tCmb0 = 0.0,
        public float $nEff = 0.0,
        public float $w0 = -1.0,
        public float $wa = 0.0,
        public int $kind = 0,
        public int $darkEnergy = 0,
    ) {
    }

    /** Make a flat Lambda model without radiation. */
    public static function flat(float $h0, float $om0): self
    {
        return new self($h0, $om0);
    }

    /** Fill a C struct of type rm_cosmo_params or rm_cosmo_params_f32. */
    public function fill(\FFI\CData $c): void
    {
        $c->h0 = $this->h0;
        $c->om0 = $this->om0;
        $c->ode0 = $this->ode0;
        $c->t_cmb0 = $this->tCmb0;
        $c->n_eff = $this->nEff;
        $c->w0 = $this->w0;
        $c->wa = $this->wa;
        $c->kind = $this->kind;
        $c->dark_energy = $this->darkEnergy;
    }

    /** Read a C struct of type rm_cosmo_params or rm_cosmo_params_f32. */
    public static function read(\FFI\CData $c): self
    {
        return new self(
            (float) $c->h0,
            (float) $c->om0,
            (float) $c->ode0,
            (float) $c->t_cmb0,
            (float) $c->n_eff,
            (float) $c->w0,
            (float) $c->wa,
            (int) $c->kind,
            (int) $c->dark_energy,
        );
    }
}
