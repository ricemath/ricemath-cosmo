// Compare native fixture results with the wasm ABI, then check named wrappers.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createInterface } from 'node:readline';
import { load, CosmoError } from '../js/cosmo.js';
try {
  const module = await WebAssembly.compile(readFileSync(process.argv[2]));
  assert.deepEqual(WebAssembly.Module.imports(module), [], 'module imports');
  const m = await load(module);
  const e = m.exports;
  // Given the bad-call status, when decoded from linear memory, then its text matches.
  const statusBytes = new Uint8Array(e.memory.buffer, e.rm_cosmo_wasm_status_name(100));
  assert.equal(new TextDecoder().decode(statusBytes.subarray(0, statusBytes.indexOf(0))), 'bad_call');
  const scratch = new DataView(new ArrayBuffer(8));
  const fromBits = hex => {
    assert.match(hex, /^[0-9a-f]{16}$/, 'f64 hex encoding');
    scratch.setBigUint64(0, BigInt(`0x${hex}`), true);
    return scratch.getFloat64(0, true);
  };
  const bits = values => Array.from(values, value => {
    scratch.setFloat64(0, value, true);
    return scratch.getBigUint64(0, true).toString(16).padStart(16, '0');
  }).join(',');
  const raw = (type, name, args) => {
    const address = e.rm_cosmo_wasm_args(args.length);
    new Float64Array(e.memory.buffer, address, args.length).set(args);
    const functionNumber = m.functionNames.indexOf(name);
    assert(functionNumber >= 0, `unknown function ${name}`);
    const status = (type === 'f64' ? e.rm_cosmo_wasm_call : e.rm_cosmo_wasm_call_f32)(functionNumber);
    const count = e.rm_cosmo_wasm_result_len();
    const pointer = e.rm_cosmo_wasm_result_ptr();
    const values = new Float64Array(e.memory.buffer, pointer, count).slice();
    const record = e.rm_cosmo_wasm_error_ptr();
    const recordedStatus = new DataView(e.memory.buffer).getInt32(record, true);
    const bytes = new Uint8Array(e.memory.buffer, record + 4, 28);
    const input = new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
    const reasonBytes = new Uint8Array(e.memory.buffer, record + 32, 96);
    const reason = new TextDecoder().decode(reasonBytes.subarray(0, reasonBytes.indexOf(0)));
    const metadata = new Uint8Array(e.memory.buffer, record, 128).slice();
    return { status, recordedStatus, values, input, reason, metadata };
  };
  let count = 0, end = null;
  const counts = { f64: 0, f32: 0 }, seen = new Set(), differences = [];
  for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
    if (line.startsWith('END ')) {
      assert.equal(end, null, 'duplicate END');
      end = Number(line.slice(4));
      continue;
    }
    assert.equal(end, null, 'row after END');
    const [tag, type, name, id, args, status, results, input, ...extra] = line.split('\t');
    assert(tag === 'R' && Object.hasOwn(counts, type) && extra.length === 0 && input !== undefined, 'malformed R line');
    const got = raw(type, name, args.split(',').map(fromBits));
    const expected = Number(status);
    const problems = [];
    if (got.status !== expected || got.recordedStatus !== expected) problems.push('status');
    if (expected === 0 && bits(got.values) !== results) problems.push('result count/bits');
    if (expected !== 0 && got.input !== (input === '-' ? '' : input)) problems.push('error input');
    if (problems.length) differences.push(`${type} ${name} ${id}: ${problems.join(', ')}`);
    count++; counts[type]++; seen.add(name);
  }
  for (const difference of differences.slice(0, 20)) console.error(difference);
  assert.equal(differences.length, 0, `${differences.length} fixture differences`);
  assert.equal(count, end, 'END count');
  assert.equal(count, 17452, 'fixture count');
  assert.deepEqual(counts, { f64: 8731, f32: 8721 }, 'precision counts');
  assert.equal(m.functionNames.length, 61, 'function count');
  for (const name of m.functionNames.slice(0, 32)) assert(seen.has(name), `missing fixture function ${name}`);
  // Given independent rounded-input references, every numeric export and named wrapper
  // must meet its oracle bound in both precisions, including the five extensions.
  const table = path => {
    const lines = readFileSync(new URL(path, import.meta.url), 'utf8')
      .trim().split('\n').filter(line => !line.startsWith('#'));
    const columns = lines.shift().split('\t');
    return lines.map(line => Object.fromEntries(line.split('\t').map((v, i) => [columns[i], v])));
  };
  const freshSeen = { f64: new Set(), f32: new Set() };
  const models = Object.fromEntries(['f64', 'f32'].map(type => [type,
    new Map(table(`../../tests/fixtures/models${type === 'f32' ? '_f32' : ''}.tsv`).map(r => [r.id, r]))]));
  let freshChecks = 0;
  for (const r of table('../../tests/sverif/generated/fresh_points.tsv')) {
    const model = models[r.type].get(r.model);
    const params = { flat: model.kind === 'flat', darkEnergy: model.de === 'w' ? 'w' : model.de,
      h0: Number(r.h0), om0: Number(model.om0), ode0: Number(model.ode0),
      tCmb0: Number(model.t_cmb0), nEff: Number(model.n_eff),
      w: Number(model.w0), w0: Number(model.w0), wa: Number(model.wa) };
    const args = r.function === 'sound_horizon' ? [Number(r.ob0), Number(r.z)] :
      r.function.endsWith('_between') ? [Number(r.z), Number(r.z2)] :
      ['hubble_time', 'hubble_distance'].includes(r.function) ? [] : [Number(r.z)];
    const member = r.function.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
    const oracle = Number(r.o);
    const bound = Number(r.k) * (r.type === 'f64' ? 2 ** -52 : 2 ** -23) * Number(r.scale);
    for (const actual of [m[r.type].call(r.function, params, args)[0], m[r.type][member](params, ...args)]) {
      assert(Math.abs(actual - oracle) <= bound, `${r.type} ${r.function}: ${actual}, oracle ${oracle}, bound ${bound}`);
      if (r.x !== '-') assert(Math.abs(actual - Number(r.x)) <= bound + Math.abs(Number(r.x) - oracle));
      freshChecks++;
    }
    freshSeen[r.type].add(r.function);
  }
  for (const type of ['f64', 'f32']) {
    assert.deepEqual([...freshSeen[type]].sort(), m.functionNames.slice(0, 37).filter(n => n !== 'model').sort(), `${type} numeric coverage`);
  }
  const flat = { h0: 70, om0: 0.3, tCmb0: 2.725, nEff: 3.046 };
  const curved = { ...flat, flat: false, ode0: 0.6, darkEnergy: 'w0wa', w0: -0.9, wa: 0.1 };
  let checks = 0;
  for (const type of ['f64', 'f32']) for (const params of [flat, curved]) {
    for (const [member, name, args] of [
      ['luminosityDistance', 'luminosity_distance', [1]], ['age', 'age', [1]],
      ['hubbleTime', 'hubble_time', []], ['comovingDistanceBetween', 'comoving_distance_between', [0.25, 1]],
      ['redshiftAtAge', 'redshift_at_age', [5]], ['model', 'model', []],
      ['particleHorizon', 'particle_horizon', [1]], ['soundHorizon', 'sound_horizon', [0.049, 1100]],
      ['comovingVolumeBetween', 'comoving_volume_between', [0.25, 1]],
    ]) {
      const call = m[type].call(name, params, args);
      const values = [params.flat === false ? 1 : 0, params.darkEnergy === 'w0wa' ? 2 : 0,
        params.h0, params.om0, params.ode0 ?? 0, params.tCmb0, params.nEff, params.w0 ?? 0, params.wa ?? 0, ...args];
      const exported = raw(type, name, values);
      assert.equal(exported.status, 0, `${type} ${member} export status`);
      assert.equal(bits(call), bits(exported.values), `${type} ${member} call/export bits`);
      const named = m[type][member](params, ...args);
      const namedValues = member === 'model' ? Object.values(named).map(Number) : [named];
      assert.equal(bits(namedValues), bits(call), `${type} ${member} named/call bits`);
      checks++;
    }
  }
  assert.equal(checks, 36, 'named wrapper checks');
  console.log(`wasm independent replay: ${freshChecks} numeric and named wrapper checks`);
  assert.equal(m.f64.lookbackTime(flat, 0), 0); checks++;
  assert.throws(() => m.f64.distanceModulus(flat, 0), error => error instanceof CosmoError && error.status === 2); checks++;
  assert.throws(() => m.f64.age({ h0: -70, om0: 0.3 }, 1), error => error instanceof CosmoError && error.status === 1 && error.input === 'h0'); checks++;
  // Given public failures followed by success, the full raw record and the retained
  // JavaScript error agree with the core error contract and contain no stale fields.
  const plain = { h0: 70, om0: 0.3 };
  const difficult = { ...plain, flat: false, om0: 1e-40, ode0: 0.7 };
  const errorCases = [
    ['age', plain, [-1], 1, 'z', 'must be finite and at least 0'],
    ['distance_modulus', plain, [0], 2, '', 'the luminosity distance is not greater than 0'],
    ['particle_horizon', difficult, [0], 3, '', 'the integration rule reached its bisection or interval limit'],
    ['sound_horizon', plain, [-1, 0], 1, 'ob0', 'must be finite and at least 0'],
    ['comoving_volume_between', plain, [2, 1], 1, 'z2', 'must be at least z1'],
  ];
  for (const type of ['f64', 'f32']) {
    const kept = [];
    for (const [name, params, args, status, input, reason] of errorCases) {
      const packed = [params.flat === false ? 1 : 0, 0, params.h0, params.om0, params.ode0 ?? 0, 0, 0, 0, 0, ...args];
      const got = raw(type, name, packed);
      const expected = new Uint8Array(128);
      new DataView(expected.buffer).setInt32(0, status, true);
      expected.set(new TextEncoder().encode(input), 4);
      expected.set(new TextEncoder().encode(reason), 32);
      assert.equal(got.status, status, `${type} ${name}`);
      assert.equal(got.values.length, 0, 'failure exposes no results');
      assert.deepEqual(got.metadata, expected, `${type} ${name} complete record`);
      const member = name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
      for (const call of [() => m[type].call(name, params, args), () => m[type][member](params, ...args)]) {
        assert.throws(call, error => {
          assert(error instanceof CosmoError);
          assert.deepEqual([error.status, error.code, error.input, error.reason],
            [status, ['ok', 'invalid_input', 'no_value', 'no_convergence'][status], input, reason]);
          kept.push([error, [error.status, error.code, error.input, error.reason]]);
          return true;
        });
      }
      const success = raw(type, 'age', [0, 0, 70, 0.3, 0, 0, 0, 0, 0, 1]);
      assert.equal(success.status, 0);
      assert.equal(success.values.length, 1);
      assert.deepEqual(success.metadata, new Uint8Array(128), 'success clears all metadata');
      assert.equal(m[type].age(plain, 1), success.values[0]);
      for (const [error, original] of kept) {
        assert.deepEqual([error.status, error.code, error.input, error.reason], original, 'retained error isolation');
      }
      checks++;
    }
  }
  const manifest = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  assert.equal(m.version, manifest.match(/^version\s*=\s*"([^"]+)"/m)[1]); checks++;
  console.log(`wasm replay: ${count} fixture rows with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
} catch (error) {
  console.error(`wasm replay: ${error.stack ?? error}`);
  process.exitCode = 1;
}
