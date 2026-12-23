// Given the reference files of tests/data, when the seven spectrum functions run in the wasm
// module, then they agree at the tolerance of the Rust tests and invalid input gives CosmoError.
// Usage: node wasm/tests/spectrum.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, CosmoError } from '../js/cosmo.js';

const m = await load(await WebAssembly.compile(readFileSync(process.argv[2])));
const rows = path => readFileSync(new URL(path, import.meta.url), 'utf8').split('\n')
  .filter(l => l && !l.startsWith('#')).slice(1).map(l => l.split('\t'));
const rel = (got, o, bound, extra = 0) => Math.abs(got - o) <= bound * (Math.abs(o) + extra);
let n = 0;
for (const [f, om, ob, h, tc, k, o, bound] of rows('../../tests/data/transfer_eh98.tsv')) {
  const name = f === 'transfer_eh98' ? 'transferEh98' : 'transferEh98Nowiggle';
  const got = m.f64[name](+k, +om, +ob, +h, +tc);
  assert(rel(got, +o, +bound, 1e-3), `${f} k=${k}: ${got} vs ${o}`);
  assert.equal(m.f64.call(f, {}, [+k, +om, +ob, +h, +tc])[0], got);
  n++;
}
assert.equal(n, 80);
const AMPLITUDE = 2.5e4;
let p = 0;
for (const [f, om, ob, h, tc, ns, a1, a2, o, bound] of rows('../../tests/data/power_spectrum.tsv')) {
  const params = { h0: +h * 100, om0: +om };
  const got = f === 'power' ? m.f64.powerSpectrumEh98(params, +a1, +a2, +ns, AMPLITUDE, +ob, +tc)
    : f === 'sigma8' ? m.f64.sigma8FromAmplitude(params, +ns, +a1, +ob, +tc)
      : m.f64.amplitudeFromSigma8(params, +ns, +a1, +ob, +tc);
  assert(rel(got, +o, +bound), `${f}: ${got} vs ${o}`);
  p++;
}
assert.equal(p, 16);
let r = 0;
for (const [f, type, wb, wm, o, , bound] of rows('../../tests/data/recombination.tsv')) {
  if (type !== 'f64') continue;
  const got = f === 'recombination_redshift_hs96' ? m.f64.recombinationRedshiftHs96(+wb, +wm) : m.f64.dragRedshiftEh98(+wb, +wm);
  assert(rel(got, +o, +bound * 2 ** -52), `${f}: ${got} vs ${o}`);
  r++;
}
assert.equal(r, 45);
// One invalid input per function: the error carries the status and the input name.
const bad = (fn, input) => assert.throws(fn, e => e instanceof CosmoError && e.status === 1 && e.input === input);
bad(() => m.f64.transferEh98(-1, 0.3, 0.05, 0.7, 2.725), 'k');
bad(() => m.f64.transferEh98Nowiggle(-1, 0.3, 0.05, 0.7, 2.725), 'k');
bad(() => m.f64.recombinationRedshiftHs96(-1, 0.14), 'baryon_h2');
bad(() => m.f64.dragRedshiftEh98(-1, 0.14), 'baryon_h2');
const lam = { h0: 70, om0: 0.3 };
bad(() => m.f64.powerSpectrumEh98(lam, -1, 0, 1, 1, 0.05, 2.725), 'k');
bad(() => m.f64.sigma8FromAmplitude(lam, 1, -1, 0.05, 2.725), 'amplitude');
bad(() => m.f64.amplitudeFromSigma8(lam, 1, -1, 0.05, 2.725), 'sigma8');
console.log(`wasm spectrum functions: ${n + p + r} reference rows, 7 invalid inputs`);
