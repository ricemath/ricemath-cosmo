<?php

declare(strict_types=1);

namespace RiceMath\Cosmo;

/** A universe model whose seven real fields are measured numbers. */
final readonly class ParamsU
{
    public function __construct(
        public Measured $h0,
        public Measured $om0,
        public Measured $ode0 = new Measured(0.0),
        public Measured $tCmb0 = new Measured(0.0),
        public Measured $nEff = new Measured(0.0),
        public Measured $w0 = new Measured(-1.0),
        public Measured $wa = new Measured(0.0),
        public int $kind = 0,
        public int $darkEnergy = 0,
    ) {
    }

    /** Make a flat Lambda model without radiation. */
    public static function flat(Measured $h0, Measured $om0): self
    {
        return new self($h0, $om0);
    }

    /** Fill a C struct of type rm_cosmo_params_u or rm_cosmo_params_f32_u. */
    public function fill(\FFI\CData $c): void
    {
        $fields = [
            'h0' => $this->h0, 'om0' => $this->om0, 'ode0' => $this->ode0,
            't_cmb0' => $this->tCmb0, 'n_eff' => $this->nEff, 'w0' => $this->w0, 'wa' => $this->wa,
        ];
        foreach ($fields as $name => $measured) {
            $c->$name->value = $measured->value;
            $c->$name->std_dev = $measured->stdDev;
        }
        $c->kind = $this->kind;
        $c->dark_energy = $this->darkEnergy;
    }
}
