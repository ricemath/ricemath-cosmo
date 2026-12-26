// Given the halo reference file of tests/data, when the halo functions run in the wasm module,
// then they agree at the tolerance of the Rust tests and invalid input gives CosmoError.
// Usage: node wasm/tests/halo.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, CosmoError } from '../js/cosmo.js';

const m = await load(await WebAssembly.compile(readFileSync(process.argv[2])));
const rows = readFileSync(new URL('../../tests/data/halo.tsv', import.meta.url), 'utf8').split('\n')
  .filter(l => l && !l.startsWith('#')).slice(1).map(l => l.split('\t'));
const eps = { f64: 2 ** -52, f32: 2 ** -23 };
let n = 0;
for (const [f, type, key, ...rest] of rows) {
  if (f === 'tinker_alpha') continue;
  const a = rest.slice(0, 5).map(Number);
  const oracle = Number(rest[5]);
  const k = Number(rest[6]);
  const api = m[type];
  const p = { h0: a[0], om0: a[1] };
  let got;
  switch (f) {
    case 'virial_overdensity_bn98': got = api.virialOverdensityBn98(p, a[2]); break;
    case 'halo_radius_kpc': got = api.haloRadiusKpc(p, a[2], a[3], a[4]); break;
    case 'halo_mass_msun': got = api.haloMassMsun(p, a[2], a[3], a[4]); break;
    case 'nfw_density_msun_kpc3': got = api.nfwDensityMsunKpc3(a[0], a[1], a[2], a[3]); break;
    case 'nfw_enclosed_mass_msun': got = api.nfwEnclosedMassMsun(a[0], a[1], a[2], a[3]); break;
    case 'nfw_circular_velocity_km_s': got = api.nfwCircularVelocityKmS(a[0], a[1], a[2], a[3]); break;
    case 'nfw_potential_km2_s2': got = api.nfwPotentialKm2S2(a[0], a[1], a[2], a[3]); break;
    case 'nfw_convert_concentration': got = api.nfwConvertConcentration(a[0], a[1], a[2]); break;
    case 'halo_concentration': got = api.haloConcentration(key, a[0], a[1]); break;
    case 'halo_multiplicity': got = api.haloMultiplicity(key, a[0], a[1]); break;
    default: assert.fail(`unexpected function ${f}`);
  }
  assert(Math.abs(got - oracle) <= k * eps[type] * Math.abs(oracle), `${f} ${type}: ${got} vs ${oracle}`);
  n++;
}
assert(n >= 135, `only ${n} rows`);
// Named sets: the values come from the Rust table; the relation of ob0 to obH2 is checked here.
const set = m.f64.cosmologySet('planck2018_ttteee_lowe_lensing');
assert(Math.abs(set.ob0 - set.obH2 / (set.h0 / 100) ** 2) <= 1e-12 * set.ob0);
assert(Number.isNaN(m.f64.cosmologySet('wmap9_ecmb_bao_h0').tCmb0));
// One invalid input per function: the error carries the status and the input name.
const bad = (fn, input) => assert.throws(fn, e => e instanceof CosmoError && e.status === 1 && e.input === input);
const lam = { h0: 70, om0: 0.3 };
bad(() => m.f64.virialOverdensityBn98(lam, -1), 'z');
bad(() => m.f64.haloRadiusKpc(lam, 0, -1, 200), 'mass_msun');
bad(() => m.f64.nfwEnclosedMassMsun(1e12, 200, 5, -1), 'r_kpc');
bad(() => m.f64.haloConcentration('duffy2008_200c_full_z0_2', 0, 0), 'mass_msun_per_h');
bad(() => m.f64.haloMultiplicity('none', 1, 0), 'key');
bad(() => m.f64.cosmologySet('none'), 'key');
bad(() => m.f64.properKpcPerArcsec(lam, -1), 'z');
bad(() => m.f64.luminosityErgS(lam, 1, -1), 'flux_erg_s_cm2');
console.log(`wasm halo functions: ${n} reference rows, 8 invalid inputs`);
