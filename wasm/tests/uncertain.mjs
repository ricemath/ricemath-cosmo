// Given the plain JavaScript API, when records of { value, stdDev } are passed, then the same-name
// function returns value, stdDev and gradient as in tests/data/uncertain_reference.tsv.
// Scenarios: plain compatibility, reference agreement, input errors, limit warnings, seams, delivery.
// Usage: node wasm/tests/uncertain.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, CosmoError } from '../js/cosmo.js';

const m = await load(await WebAssembly.compile(readFileSync(process.argv[2])));
const started = Date.now();
const camel = s => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const rows = readFileSync(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8')
  .split('\n').filter(l => l && !l.startsWith('#')).map(l => l.split('\t'));
const close = (got, want) => Math.abs(got - want) <= 1e-9 * Math.abs(want) + 1e-300;

// Scenario: JavaScript reference agreement (model functions with one measured input).
let checked = 0;
for (const r of rows) {
  const [flat, kind, fn] = r;
  const num = r.slice(3, 27).map(Number);
  const v = num.slice(0, 8), s = num.slice(8, 16), g = num.slice(16, 24), out = Number(r[27]);
  if (v[3] === 0 && v[4] === 0 && fn === 'drag_redshift_eh98') continue;
  if (!(fn in Object.fromEntries(Object.keys(m.f64).map(k => [k, 1])) || camel(fn) in m.f64)) continue;
  const name = camel(fn);
  if (name === 'dragRedshiftEh98' || name === 'recombinationRedshiftHs96') {
    const got = m.f64[name]({ value: v[0], stdDev: s[0] }, { value: v[1], stdDev: s[1] });
    const plain = m.f64[name](v[0], v[1]);
    assert.equal(Object.is(got.value, plain), true, name);
    assert(close(got.stdDev, out), `${name} stdDev ${got.stdDev} vs ${out}`);
    g.slice(0, 2).forEach((x, i) => assert(close(got.gradient[i], x), `${name} gradient ${i}`));
    checked += 1;
    continue;
  }
  const params = { flat: flat === '1', darkEnergy: kind === 'lambda' ? 'lambda' : kind === 'constant' ? 'w' : 'w0wa' };
  const rec = i => ({ value: v[i], stdDev: s[i] });
  Object.assign(params, { h0: rec(0), om0: rec(1), tCmb0: rec(3), nEff: rec(4) });
  if (flat !== '1') params.ode0 = rec(2);
  if (kind === 'constant') params.w = rec(5);
  if (kind === 'cpl') Object.assign(params, { w0: rec(5), wa: rec(6) });
  const plainParams = Object.fromEntries(Object.entries(params).map(([k, x]) => [k, typeof x === 'object' ? x.value : x]));
  const got = m.f64[name](params, rec(7));
  const plain = m.f64[name](plainParams, v[7]);
  assert.equal(Object.is(got.value, plain), true, `${name} value bits`);
  assert(close(got.stdDev, out) || Math.abs(got.stdDev - out) < 1e-12 * Math.abs(got.value), `${name} stdDev ${got.stdDev} vs ${out}`);
  assert.equal(got.gradient.length, 8);
  assert(close(got.gradient[7], g[7]) || Math.abs(got.gradient[7] - g[7]) < 1e-9 * Math.abs(got.gradient[7] + g[7]) + 1e-300, `${name} dz`);
  checked += 1;
}
assert(checked >= 60, `checked ${checked}`);

// Scenario: Plain JavaScript compatibility: numbers give numbers, errors are unchanged.
const flat = { h0: 70, om0: 0.3 };
assert.equal(typeof m.f64.omegaMatter(flat, 1), 'number');
assert.throws(() => m.f64.omegaMatter(flat), e => e instanceof CosmoError && e.code === 'bad_call');
assert.throws(() => m.f64.omegaMatter(flat, -1), CosmoError);
// Zero deviations and all-exact inputs: a mixed call, a record with stdDev 0.
const exact = m.f64.age(flat, { value: 1, stdDev: 0 });
assert.equal(Object.is(exact.value, m.f64.age(flat, 1)), true);
assert.equal(exact.stdDev, 0);
// Independent inputs by default; the full covariance formula for a correlation matrix.
const p = { h0: { value: 70, stdDev: 1 }, om0: { value: 0.3, stdDev: 0.01 } };
const independent = m.f64.luminosityDistance(p, 1);
const dh = independent.gradient[0], dm = independent.gradient[1];
assert(close(independent.stdDev ** 2, (dh * 1) ** 2 + (dm * 0.01) ** 2));
const id = Array.from({ length: 8 }, (_, i) => Array.from({ length: 8 }, (_, j) => (i === j ? 1 : 0)));
const same = m.f64.luminosityDistance(p, 1, { correlation: id });
assert(close(same.stdDev, independent.stdDev));
const linked = id.map(r => r.slice()); linked[0][1] = linked[1][0] = 1;
const correlated = m.f64.luminosityDistance(p, 1, { correlation: linked });
assert(close(correlated.stdDev ** 2, (dh * 1 + dm * 0.01) ** 2));

// Scenario: JavaScript input errors.
for (const bad of [-1, Infinity, NaN]) {
  assert.throws(() => m.f64.omegaMatter(flat, { value: 1, stdDev: bad }), e => e instanceof CosmoError && e.input === 'std_dev');
}
assert.throws(() => m.f64.omegaMatter(flat, independent), e => e instanceof CosmoError && /correlations/.test(e.reason));
assert.throws(() => m.f64.omegaMatter(flat, { value: -1, stdDev: 0.1 }), e => e instanceof CosmoError && e.code === 'invalid_input');
assert.throws(() => m.f64.omegaMatter(flat, 1, { correlation: [[1]] }), e => e instanceof CosmoError && e.input === 'correlation');
const asym = id.map(r => r.slice()); asym[0][1] = 0.5;
assert.throws(() => m.f64.omegaMatter(p, 1, { correlation: asym }), e => e instanceof CosmoError && e.code === 'bad_correlation');

// Scenario: JavaScript limit warnings.
const seen = [];
const warn = console.warn; console.warn = (...a) => seen.push(a.join(' '));
const near = m.f64.omegaMatter(flat, { value: 0.001, stdDev: 0.01 });
console.warn = warn;
assert.equal(near.warnings[0].kind, 'near_limit');
assert.equal(near.warnings[0].input, 'z');
assert(seen.some(t => t.includes('near_limit') && t.includes('z')));
assert.deepEqual(m.f64.omegaMatter(flat, { value: 1, stdDev: 0.01 }).warnings, []);

// Scenario: JavaScript seam outcomes: a corner at ok0 = 0 keeps a finite deviation and gradient.
const corner = m.f64.luminosityDistance({ flat: false, h0: 70, om0: 0.3, ode0: { value: 0.7, stdDev: 0.01 } }, 1);
assert(Number.isFinite(corner.stdDev) && corner.gradient.every(Number.isFinite));
// The f32 module and a function without a model take the same overloads.
assert(Number.isFinite(m.f32.age(flat, { value: 1, stdDev: 0.01 }).stdDev));
assert(m.f64.transferEh98({ value: 0.1, stdDev: 0.001 }, 0.3, 0.05, 0.7, 2.725).stdDev > 0);
assert.equal(m.f64.hubbleTime({ h0: { value: 70, stdDev: 1 } }).gradient.length, 7);

// Scenario: JavaScript delivery checks: under one minute.
assert(Date.now() - started < 60000);
console.log(`uncertain.mjs: ok, ${checked} reference rows`);
