import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load } from '../../wasm/js/cosmo.js';
import { engine, setEngine } from '../src/engine.ts';
import {
  omega_dark_energy,
  omega_matter,
  omega_neutrino,
  omega_photon,
} from '../src/functions.ts';

const path = process.env['RICEMATH_COSMO_WASM'];
const range = [[70, 0.3, 0.7, 2.725, 3.046]];
const params = { flat: false, h0: 70, om0: 0.3, ode0: 0.7, tCmb0: 2.725, nEff: 3.046 };

await test('engine() before setEngine throws', (): void => {
  assert.throws(() => engine(), /setEngine/);
});

await test('functions equal the wrapper bit for bit', async (): Promise<void> => {
  assert.ok(path !== undefined && path !== '', 'RICEMATH_COSMO_WASM is not set');
  const module = await load(readFileSync(path));
  setEngine(module);
  const f = module.f64;
  for (const z of [0, 0.5, 3, 1100]) {
    assert.equal(omega_matter(range, z), f.omegaMatter(params, z));
    assert.equal(omega_dark_energy(range, z), f.omegaDarkEnergy(params, z));
    assert.equal(omega_photon(range, z), f.omegaPhoton(params, z));
    assert.equal(omega_neutrino(range, z), f.omegaNeutrino(params, z));
  }
});

await test('an invalid input throws #NUM! naming the input', (): void => {
  assert.throws(() => omega_matter(range, -2), /^Error: #NUM! .*z/);
});
