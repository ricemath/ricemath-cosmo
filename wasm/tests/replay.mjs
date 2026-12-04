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
    return { status, recordedStatus, values, input };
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
  assert.equal(m.functionNames.length, 37, 'function count');
  for (const name of m.functionNames.slice(0, 32)) assert(seen.has(name), `missing fixture function ${name}`);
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
  assert.equal(m.f64.lookbackTime(flat, 0), 0); checks++;
  assert.throws(() => m.f64.distanceModulus(flat, 0), error => error instanceof CosmoError && error.status === 2); checks++;
  assert.throws(() => m.f64.age({ h0: -70, om0: 0.3 }, 1), error => error instanceof CosmoError && error.status === 1 && error.input === 'h0'); checks++;
  const manifest = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  assert.equal(m.version, manifest.match(/^version\s*=\s*"([^"]+)"/m)[1]); checks++;
  console.log(`wasm replay: ${count} fixture rows with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
} catch (error) {
  console.error(`wasm replay: ${error.stack ?? error}`);
  process.exitCode = 1;
}
