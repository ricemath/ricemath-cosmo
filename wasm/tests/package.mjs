// The npm package: build with wasm/build-npm.sh, npm pack, install the tarball offline into a
// temporary folder, import @ricemath/cosmo from there and check load() against recorded results.
// Usage: node --test wasm/tests/package.mjs
// RICEMATH_COSMO_RESULTS may name a fixture_results.tsv; else the example of wasm/ writes it.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const packageJson = JSON.parse(readFileSync(join(jsDir, 'package.json'), 'utf8'));
const run = (command, args, cwd = root) =>
  execFileSync(command, args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], maxBuffer: 1 << 28 });

let work, packed, cosmo, installedDir;

before(async () => {
  run('bash', [join(root, 'wasm', 'build-npm.sh')]);
  work = mkdtempSync(join(tmpdir(), 'ricemath-cosmo-npm-'));
  const packDir = join(work, 'pack');
  const appDir = join(work, 'app');
  run('mkdir', ['-p', packDir, appDir]);
  const [info] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', packDir], jsDir));
  packed = info;
  writeFileSync(join(appDir, 'package.json'), '{"name":"cosmo-package-test","private":true,"type":"module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
    join(packDir, info.filename)], appDir);
  const entry = createRequire(join(appDir, 'index.js')).resolve('@ricemath/cosmo');
  installedDir = join(appDir, 'node_modules', '@ricemath', 'cosmo');
  assert(entry.startsWith(installedDir), `@ricemath/cosmo resolves inside the install: ${entry}`);
  cosmo = await import(pathToFileURL(entry).href);
});

after(() => { if (work) rmSync(work, { recursive: true, force: true }); });

test('package.json: no private key, version of Cargo.toml, files list', () => {
  assert(!Object.hasOwn(packageJson, 'private'), 'package.json has no "private" key');
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const version = /^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m.exec(cargo)?.[1];
  assert.equal(packageJson.version, version, 'version equals the root Cargo.toml version');
  for (const file of ['cosmo.js', 'cosmo.d.ts', 'cosmo.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert(packageJson.files.includes(file), `"files" names ${file}`);
  }
  assert.deepEqual(packageJson.publishConfig, { access: 'public' });
  assert.equal(packageJson.name, '@ricemath/cosmo');
});

test('package.json: repository, homepage and bugs name the root Cargo.toml repository', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repository = /^repository\s*=\s*"([^"]+)"/m.exec(cargo)?.[1];
  assert(repository, 'root Cargo.toml has a repository field');
  assert.equal(packageJson.repository?.url, `git+${repository}.git`, 'repository.url is "git+" + Cargo.toml repository + ".git"');
  assert.equal(packageJson.repository?.directory, 'wasm/js', 'repository.directory is wasm/js');
  assert(String(packageJson.homepage).startsWith(repository), 'homepage starts with the Cargo.toml repository');
  assert(String(packageJson.bugs?.url).startsWith(repository), 'bugs.url starts with the Cargo.toml repository');
});

test('tarball contains no file that names ricemath-cosmo-rust', () => {
  for (const { path } of packed.files) {
    const text = readFileSync(join(installedDir, path), 'utf8');
    assert(!text.includes('ricemath-cosmo-rust'), `packed file ${path} does not name ricemath-cosmo-rust`);
  }
});

test('tarball lists the .wasm file and no file outside "files"', () => {
  const names = packed.files.map(f => f.path).sort();
  assert(names.includes('cosmo.wasm'), 'tarball holds cosmo.wasm');
  for (const file of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert(names.includes(file), `tarball holds ${file}`);
    assert.deepEqual(readFileSync(join(installedDir, file)), readFileSync(join(root, file)),
      `tarball ${file} matches the root file`);
  }
  const allowed = new Set([...packageJson.files, 'package.json']);
  const extra = names.filter(name => !allowed.has(name));
  assert.deepEqual(extra, [], 'no file outside the "files" list');
  console.log(`npm pack file list: ${names.join(' ')}`);
});

test('load() with no argument and load(bytes) agree with a recorded fixture result', async () => {
  const tsv = process.env.RICEMATH_COSMO_RESULTS
    ? readFileSync(process.env.RICEMATH_COSMO_RESULTS, 'utf8')
    : run('cargo', ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-cosmo-wasm', '--example', 'fixture_results']);
  const row = tsv.split('\n').map(line => line.split('\t'))
    .find(f => f[0] === 'R' && f[1] === 'f64' && f[5] === '0' && f[6] !== '');
  assert(row, 'a recorded f64 result with status 0');
  const [, , name, id, args, , results] = row;
  const scratch = new DataView(new ArrayBuffer(8));
  const fromBits = hex => { scratch.setBigUint64(0, BigInt(`0x${hex}`), true); return scratch.getFloat64(0, true); };
  const bits = values => Array.from(values, value => {
    scratch.setFloat64(0, value, true);
    return scratch.getBigUint64(0, true).toString(16).padStart(16, '0');
  }).join(',');
  const call = m => {
    const e = m.exports;
    const values = args.split(',').map(fromBits);
    const address = e.rm_cosmo_wasm_args(values.length);
    new Float64Array(e.memory.buffer, address, values.length).set(values);
    const status = e.rm_cosmo_wasm_call(m.functionNames.indexOf(name));
    assert.equal(status, 0, `${name} ${id} status`);
    return bits(new Float64Array(e.memory.buffer, e.rm_cosmo_wasm_result_ptr(), e.rm_cosmo_wasm_result_len()));
  };
  const packagedModule = await cosmo.load();
  assert.equal(call(packagedModule), results, `load(): ${name} ${id} equals the recorded result`);
  const bytes = readFileSync(join(installedDir, 'cosmo.wasm'));
  const fromBytes = await cosmo.load(bytes);
  assert.equal(fromBytes.version, packagedModule.version);
  assert.equal(call(fromBytes), results, `load(bytes): ${name} ${id} equals the recorded result`);
});
