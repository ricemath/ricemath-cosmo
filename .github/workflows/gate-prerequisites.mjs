// Regression tests of the prerequisite block of tools/gate.sh and of the workflow pin check.
// Run: node --test .github/workflows/gate-prerequisites.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const gate = join(root, 'tools', 'gate.sh');
const pins = join(root, '.github', 'workflows', 'check-pins.sh');

const TOOLS = [
  'aarch64-linux-gnu-gcc', 'c++', 'cargo', 'cc', 'clang-tidy', 'cobc', 'cppcheck', 'fpm', 'g++', 'gcc', 'gfortran', 'go', 'gofumpt',
  'goimports', 'golangci-lint', 'maturin', 'mh_lint', 'mh_metric', 'mh_style', 'mkoctfile', 'node', 'octave',
  'perl', 'perlcritic', 'perltidy', 'podchecker', 'prove', 'python3', 'R', 'Rscript', 'qemu-aarch64', 'qemu-riscv64', 'riscv64-linux-gnu-gcc', 'ruff', 'rustup',
  'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc',
];
const TARGETS = ['aarch64-unknown-linux-gnu', 'riscv64gc-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function stub(bin, name, body) {
  const p = join(bin, name);
  writeFileSync(p, `#!/bin/sh\n${body}\n`);
  chmodSync(p, 0o755);
}

// Builds a folder of stubs. `opts` removes one thing: { without, targetsMissing, rustupFails, perlMissing,
// pytestMissing, noPythonH, noFmt, noClippy }.
function makeBin(base, opts = {}) {
  const bin = join(base, 'bin');
  mkdirSync(bin, { recursive: true });
  const inc = join(base, 'include');
  mkdirSync(inc, { recursive: true });
  if (!opts.noPythonH) writeFileSync(join(inc, 'Python.h'), '');
  const targets = TARGETS.filter((t) => t !== opts.targetMissing).join('\\n');
  for (const tool of TOOLS) {
    if (tool === opts.without) continue;
    let body = 'exit 0';
    if (tool === 'cargo') {
      body = [
        opts.noFmt ? 'if [ "$1" = fmt ]; then exit 1; fi' : '',
        opts.noClippy ? 'if [ "$1" = clippy ]; then exit 1; fi' : '',
        'if { [ "$1" = fmt ] || [ "$1" = clippy ]; } && [ "$2" = --version ]; then exit 0; fi',
        'echo "unexpected cargo invocation"; exit 73',
      ].join('\n');
    } else if (tool === 'rustup') {
      body = opts.rustupFails ? 'exit 9' : `printf '${targets}\\n'`;
    } else if (tool === 'perl') {
      body = opts.perlMissing ? `for a in "$@"; do [ "$a" = "-M${opts.perlMissing}" ] && exit 2; done; exit 0` : 'exit 0';
    } else if (tool === 'python3') {
      body = [
        `if [ "$1" = -c ]; then case "$2" in`,
        `  *sysconfig*) echo '${inc}'; exit 0;;`,
        `  *pytest*) ${opts.pytestMissing ? 'exit 1' : 'exit 0'};;`,
        'esac; fi',
        'exit 0',
      ].join('\n');
    }
    stub(bin, tool, body);
  }
  return bin;
}

function runGate(opts) {
  const base = mkdtempSync(join(tmpdir(), 'gate-prereq-'));
  try {
    const bin = makeBin(base, opts);
    const home = join(base, 'home');
    mkdirSync(home);
    const r = spawnSync('/bin/bash', [gate], {
      cwd: root,
      env: { HOME: home, PATH: bin },
      encoding: 'utf8',
    });
    return { status: r.status, out: `${r.stdout}${r.stderr}` };
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
}

function expectFailure(opts, message) {
  const r = runGate(opts);
  assert.equal(r.status, 1, r.out);
  assert.ok(r.out.includes(`gate: ERROR: ${message}`), r.out);
  assert.ok(!r.out.includes('SKIPPED'), r.out);
  assert.ok(!r.out.includes('GATE GREEN'), r.out);
  assert.ok(!r.out.includes('unexpected cargo invocation'), r.out);
}

for (const tool of TOOLS) {
  test(`missing tool ${tool}`, () => {
    expectFailure({ without: tool }, `required tool ${tool} is not installed`);
  });
}

for (const target of TARGETS) {
  test(`missing Rust target ${target}`, () => {
    expectFailure({ targetMissing: target }, `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}

test('failing rustup', () => {
  expectFailure({ rustupFails: true }, 'cannot list installed Rust targets');
});

test('missing Perl module FFI::Platypus', () => {
  expectFailure({ perlMissing: 'FFI::Platypus' }, 'required Perl module FFI::Platypus is missing');
});

test('missing Perl module Test2::V0', () => {
  expectFailure({ perlMissing: 'Test2::V0' }, 'required Perl module Test2::V0 is missing');
});

test('missing Python.h', () => {
  expectFailure({ noPythonH: true }, 'required Python header Python.h is missing');
});

test('missing Python module pytest', () => {
  expectFailure({ pytestMissing: true }, 'required Python module pytest is missing');
});

test('missing rustfmt component', () => {
  expectFailure({ noFmt: true }, 'required Rust component rustfmt is missing');
});

test('missing clippy component', () => {
  expectFailure({ noClippy: true }, 'required Rust component clippy is missing');
});

test('sysroot check is in the gate', () => {
  // The folder is fixed, so the message cannot be provoked on a host that has it: the source is checked.
  assert.ok(readFileSync(gate, 'utf8').includes('[ -d /usr/aarch64-linux-gnu ] || fail "required sysroot /usr/aarch64-linux-gnu is missing"'));
});

function runPins(lines) {
  const base = mkdtempSync(join(tmpdir(), 'gate-pins-'));
  try {
    if (lines !== null) writeFileSync(join(base, 'w.yml'), lines.join('\n') + '\n');
    const r = spawnSync('/bin/bash', [pins, base], { encoding: 'utf8' });
    return { status: r.status, out: `${r.stdout}${r.stderr}` };
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
}

const HASH = '11bd71901bbe5b1630ceea73d27597364c9af683';

test('pin check: an unpinned uses line fails', () => {
  const r = runPins(['steps:', '  - uses: actions/checkout@v4']);
  assert.equal(r.status, 1, r.out);
  assert.ok(r.out.includes('not pinned'), r.out);
});

test('pin check: a pinned uses line passes', () => {
  const r = runPins(['steps:', `  - uses: actions/checkout@${HASH} # v4.2.2`]);
  assert.equal(r.status, 0, r.out);
});

test('pin check: a hash without a tag comment fails', () => {
  assert.equal(runPins([`      - uses: actions/checkout@${HASH}`]).status, 1);
});

test('pin check: a folder without a workflow passes', () => {
  assert.equal(runPins(null).status, 0);
});

test('pin check: the workflows of this repository pass', () => {
  const r = spawnSync('/bin/bash', [pins, join(root, '.github', 'workflows')], { encoding: 'utf8' });
  assert.equal(r.status, 0, r.stderr);
});

test('CI setup installs the Office.js packages required by the gate', () => {
  const base = mkdtempSync(join(tmpdir(), 'gate-setup-'));
  try {
    const bin = join(base, 'bin');
    mkdirSync(bin);
    for (const tool of ['sudo', 'rustup', 'python3', 'go', 'cargo', 'octave']) stub(bin, tool, 'exit 0');
    stub(bin, 'npm', 'printf "%s\\n" "$@"');
    for (const prefix of [undefined, join(base, 'custom tools')]) {
      const env = { HOME: base, PATH: bin };
      if (prefix) env.RICEMATH_JS_TOOLS = prefix;
      const r = spawnSync('/bin/bash', [join(root, '.github', 'workflows', 'gate-setup.sh')], {
        cwd: root, env, encoding: 'utf8',
      });
      assert.equal(r.status, 0, r.stderr);
      const args = r.stdout.trim().split('\n');
      assert.deepEqual(args.slice(0, 5), [
        'install', '--prefix', prefix ?? join(base, '.local/share/ricemath-js-tools'),
        '--no-audit', '--no-fund',
      ]);
      assert.deepEqual(args.slice(5), [
        '@types/node@22.20.7', 'eslint@9.39.5', 'prettier@3.10.1',
        'typescript@5.9.3', 'typescript-eslint@8.74.0',
      ]);
    }
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
});

test('XLL cross builds do not need MinGW runtime DLLs', () => {
  // Exercise both link commands with thread-local storage, which pulls in the compiler runtime.
  const source = readFileSync(gate, 'utf8');
  const build = source.split('step "XLL: cross build with -Werror"')[1]
    .split('step "XLL: clang-tidy and cppcheck"')[0];
  const commands = build.split('\n').filter((line) => line.startsWith('$XLL_CC '));
  assert.equal(commands.length, 2);
  const base = mkdtempSync(join(tmpdir(), 'gate-xll-link-'));
  try {
    const input = join(base, 'runtime.c');
    writeFileSync(input, '__thread int counter; int main(void) { return ++counter; }\n');
    for (const [i, command] of commands.entries()) {
      const output = join(base, i === 0 ? 'runtime.dll' : 'runtime.exe');
      const prefix = command.slice(0, command.indexOf('excel-xll/'));
      const r = spawnSync('/bin/bash', ['-c', `${prefix} "$1" -o "$2"`, 'link-test', input, output], {
        env: { ...process.env, XLL_CC: 'x86_64-w64-mingw32-gcc', XLL_FLAGS: '-std=c11 -O2' },
        encoding: 'utf8', timeout: 10000,
      });
      assert.equal(r.status, 0, r.stderr);
      const binary = readFileSync(output).toString('latin1');
      assert.match(binary, /KERNEL32\.dll/i, 'the linked PE contains its system DLL imports');
      assert.doesNotMatch(binary, /(?:libgcc_s[^\0]*|libwinpthread[^\0]*)\.dll/i,
        'the artifact must not import a MinGW runtime DLL that is not shipped with it');
    }
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
});

test('gate shell syntax is valid', () => {
  const r = spawnSync('/bin/bash', ['-n', gate], { encoding: 'utf8' });
  assert.equal(r.status, 0, r.stderr);
});

const releaseStep = readFileSync(gate, 'utf8')
  .split('step "release files: CITATION.cff and .zenodo.json"\n')[1]
  .split('\nstep ')[0];

function releaseRun(mutate) {
  const base = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    for (const f of ['CITATION.cff', '.zenodo.json']) {
      writeFileSync(join(base, f), mutate(f, readFileSync(join(root, f), 'utf8')));
    }
    return spawnSync('/bin/bash', ['-eu', '-c', releaseStep], {
      cwd: base, encoding: 'utf8', timeout: 10000,
    });
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
}

test('release files: the real files pass', () => {
  const r = releaseRun((_f, text) => text);
  assert.equal(r.status, 0, r.stderr);
});

test('release files: a filled doi in CITATION.cff fails', () => {
  const r = releaseRun((f, text) => (f === 'CITATION.cff' ? `${text}doi: "10.1234/x"\n` : text));
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /CITATION\.cff: doi/);
});

test('release files: a filled doi in .zenodo.json fails', () => {
  const r = releaseRun((f, text) => (f === '.zenodo.json' ? text.replace('"doi": ""', '"doi": "10.1234/x"') : text));
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /\.zenodo\.json: doi/);
});

const packageStep = readFileSync(gate, 'utf8')
  .split('step "crates.io package: file list and size"\n')[1]
  .split('\nstep ')[0];

const cargoPath = `${process.env.HOME}/.cargo/bin:${process.env.PATH}`;
const repoList = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
  cwd: root, encoding: 'utf8', env: { ...process.env, PATH: cargoPath },
}).stdout;

// Runs the step in a temporary folder with a stub `cargo` that prints `list` and exits `code`.
function packageRun(list, code = 0) {
  const base = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(base, 'bin');
    mkdirSync(bin);
    writeFileSync(join(base, 'list.txt'), list);
    stub(bin, 'cargo', `cat "${join(base, 'list.txt')}"\nexit ${code}`);
    return spawnSync('/bin/bash', ['-eu', '-c', packageStep], {
      cwd: base, encoding: 'utf8', timeout: 10000, env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
}

test('crates.io package: the list of this repository passes', () => {
  assert.match(repoList, /^src\/lib\.rs$/m);
  const r = packageRun(repoList);
  assert.equal(r.status, 0, r.stderr);
  assert.match(r.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('crates.io package: an extra path fails and is named', () => {
  const r = packageRun(`${repoList}tools/gate.sh\n`);
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /not allowed in the package: tools\/gate\.sh/);
});

test('crates.io package: a list without LICENSE-MIT fails', () => {
  const r = packageRun(repoList.replace(/^LICENSE-MIT\n/m, ''));
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /missing from the package: LICENSE-MIT/);
});

test('crates.io package: a failing cargo fails', () => {
  const r = packageRun(repoList, 1);
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /cargo package --list failed/);
});

const releaseSource = readFileSync(join(root, '.github', 'workflows', 'release.yml'), 'utf8');
const tokenFromAuth = '          CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}';

function checkReleaseWorkflow(text) {
  assert.match(text, /^name: release$/m);
  assert.match(text, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n/m);
  assert.doesNotMatch(text, /pull_request|schedule|branches/);
  assert.match(text, /^permissions:\n {2}contents: read$/m);
  assert.doesNotMatch(text, /secrets\./);
  const check = text.split(/^ {2}check:$/m)[1]?.split(/^ {2}\S/m)[0];
  assert.ok(check, 'job check');
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.doesNotMatch(check, /id-token/);
  const publish = text.split(/^ {2}publish-crate:$/m)[1]?.split(/^ {2}\S/m)[0];
  assert.ok(publish, 'job publish-crate');
  assert.match(publish, /^ {4}needs: check$/m);
  assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^ {4}environment: crates-io$/m);
  assert.match(publish, /^ {6}id-token: write$/m);
  assert.match(publish, /^ {8}id: exists$/m);
  assert.match(publish, /https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(publish, /echo "found=true" >> "\$GITHUB_OUTPUT"/);
  assert.match(publish, /echo "found=false" >> "\$GITHUB_OUTPUT"/);
  assert.match(publish, /^ {6}- name: Get a short-lived crates\.io token$/m);
  assert.match(publish, /uses: rust-lang\/crates-io-auth-action@[0-9a-f]{40} # v/);
  const uses = text.match(/uses: .*/g);
  assert.ok(uses.length >= 4);
  for (const line of uses) assert.match(line, /^uses: [\w./-]+@[0-9a-f]{40} # (v\d|stable)/, line);
  const steps = publish.split(/(?=^ {6}- )/m).filter((part) => /^ {6}- /.test(part));
  const cargo = steps.filter((step) => /^ {6}- run: cargo publish --locked$/m.test(step));
  assert.equal(cargo.length, 1, 'one cargo publish step');
  assert.match(cargo[0].trimEnd(), /^ {6}- run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n/,
    'cargo publish step runs only for a new version');
  assert.ok(cargo[0].includes(tokenFromAuth), 'registry token must come from steps.auth.outputs.token');
  assert.equal((text.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length, 1, 'token only in the publish step');
}

// Given the release workflow, when checked, then it uses trusted publishing with no stored token.
test('release workflow: tag trigger, trusted publishing, pinned actions', () => {
  checkReleaseWorkflow(releaseSource);
});

// Given a stored token in the workflow, when checked, then the workflow fails validation.
test('release workflow: a stored secret fails', () => {
  const bad = releaseSource.replace(tokenFromAuth, '          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}');
  assert.notEqual(bad, releaseSource, 'mutation must change the workflow');
  assert.throws(() => checkReleaseWorkflow(bad), /AssertionError|secrets/);
});

// Given id-token moved to the check job, when checked, then the workflow fails validation.
test('release workflow: id-token outside publish-crate fails', () => {
  const bad = releaseSource
    .replace('      id-token: write\n', '')
    .replace('    runs-on: ubuntu-24.04\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n      - uses: dtolnay/rust-toolchain@e97e2d8cc328f1b50210efc529dca0028893a2d9 # stable\n        with:\n          toolchain: ${{ env.LIB_TOOLCHAIN }}\n          components: clippy, rustfmt\n      - run: cargo fetch',
      '    permissions:\n      id-token: write\n    runs-on: ubuntu-24.04\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n      - uses: dtolnay/rust-toolchain@e97e2d8cc328f1b50210efc529dca0028893a2d9 # stable\n        with:\n          toolchain: ${{ env.LIB_TOOLCHAIN }}\n          components: clippy, rustfmt\n      - run: cargo fetch');
  assert.notEqual(bad, releaseSource, 'mutation must change the workflow');
  assert.throws(() => checkReleaseWorkflow(bad), /AssertionError|id-token/);
});

// Given the environment removed from publish-crate, when checked, then the workflow fails validation.
test('release workflow: missing crates-io environment fails', () => {
  const bad = releaseSource.replace('    environment: crates-io\n', '');
  assert.notEqual(bad, releaseSource, 'mutation must change the workflow');
  assert.throws(() => checkReleaseWorkflow(bad), /environment/);
});

// Given the gate commands, when setup runs, then each prerequisite has a provider.
function setupCalls(source) {
  const base = mkdtempSync(join(tmpdir(), 'gate-setup-audit-'));
  try {
    const bin = join(base, 'bin');
    mkdirSync(bin);
    for (const tool of ['sudo', 'rustup', 'npm', 'python3', 'go', 'cargo', 'octave']) {
      stub(bin, tool, `printf '%s\\t' '${tool}' "$@"; printf '\\n'`);
    }
    const script = join(base, 'setup.sh');
    writeFileSync(script, source);
    const r = spawnSync('/bin/bash', [script], {
      cwd: root, env: { HOME: base, PATH: bin }, encoding: 'utf8', timeout: 10000,
    });
    assert.equal(r.status, 0, r.stderr);
    return r.stdout.trim().split('\n').map((line) => line.trimEnd().split('\t'));
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
}

const setupSource = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
const gateSource = readFileSync(gate, 'utf8');
const ciSource = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');

function auditSetup(source) {
  const calls = setupCalls(source);
  const apt = calls.filter((c) => c[0] === 'sudo' && c[1] === 'apt-get' && c.includes('install')).flat();
  const targets = calls.filter((c) => c[0] === 'rustup' && c[1] === 'target' && c[2] === 'add').flat();
  const requiredTargets = new Set([
    ...gateSource.matchAll(/--target (\w+-[\w-]+)|XLL_TARGET=([\w-]+)/g),
  ].map((m) => m[1] ?? m[2]));
  for (const target of requiredTargets) assert.ok(targets.includes(target), `setup misses Rust target ${target}`);

  // Shell utilities come from the base image. Compilers and language tools have explicit providers.
  const image = new Set(['bash', 'git', 'find', 'sort', 'cmp', 'awk', 'diff', 'cp', 'grep', 'sed', 'tail',
    'mkdir', 'rm', 'basename', 'nice', 'perl', 'podchecker', 'prove', 'python3', 'rustup', 'cargo']);
  const packages = {
    'aarch64-linux-gnu-gcc': 'gcc-aarch64-linux-gnu',
    'riscv64-linux-gnu-gcc': 'gcc-riscv64-linux-gnu',
    'cc': 'build-essential', 'c++': 'build-essential', 'gcc': 'build-essential', 'g++': 'build-essential',
    'clang-tidy': 'clang-tidy', 'cppcheck': 'cppcheck', 'qemu-aarch64': 'qemu-user',
    'qemu-riscv64': 'qemu-user', 'wine': 'wine', 'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64',
    'cobc': 'gnucobol3', 'mkoctfile': 'octave-dev', 'gfortran': 'gfortran', 'fpm': 'fortran-fpm', 'R': 'r-base', 'Rscript': 'r-base', 'octave': 'octave', 'perlcritic': 'libperl-critic-perl', 'perltidy': 'perltidy',
  };
  const pip = { ruff: 'ruff', maturin: 'maturin', mh_lint: 'miss_hit', mh_metric: 'miss_hit', mh_style: 'miss_hit' };
  const go = {
    gofumpt: 'mvdan.cc/gofumpt', goimports: 'golang.org/x/tools/cmd/goimports',
    staticcheck: 'honnef.co/go/tools/cmd/staticcheck',
    'golangci-lint': 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint',
  };
  const requiredTools = gateSource.match(/for tool in ([\s\S]*?); do/)[1].replaceAll('\\', '').split(/\s+/).filter(Boolean);
  requiredTools.push(
    ...[...gateSource.matchAll(/LINKER=([\w-]+)|command -v ([\w-]+)|require_js_tool ([\w-]+)/g)]
      .map((m) => m[1] ?? m[2] ?? m[3]).filter((tool) => !tool.endsWith('-static')),
  );
  for (const tool of requiredTools) {
    if (image.has(tool)) continue;
    if (packages[tool]) assert.ok(apt.includes(packages[tool]), `setup misses tool ${tool} (${packages[tool]})`);
    else if (pip[tool]) assert.ok(calls.some((c) => c[0] === 'python3' && c.includes('install') && c.some((a) => a.startsWith(`${pip[tool]}==`))), `setup misses tool ${tool}`);
    else if (go[tool]) assert.ok(calls.some((c) => c[0] === 'go' && c[1] === 'install' && c.some((a) => a.startsWith(`${go[tool]}@v`))), `setup misses tool ${tool}`);
    else if (['tsc', 'eslint', 'prettier'].includes(tool)) {
      const pkg = tool === 'tsc' ? 'typescript' : tool;
      assert.ok(calls.some((c) => c[0] === 'npm' && c.some((a) => a.startsWith(`${pkg}@`))), `setup misses tool ${tool}`);
    } else if (['node', 'go'].includes(tool)) assert.match(ciSource, new RegExp(`${tool}-version: ['"]?\\d+\\.\\d+\\.\\d+`), `setup misses fixed version of ${tool}`);
    else assert.fail(`gate tool ${tool} has no setup provider`);
  }
  for (const pkg of ['libc6-dev-arm64-cross', 'libc6-dev-riscv64-cross', 'python3-dev', 'python3-pip', 'python3-venv',
    'libffi-platypus-perl', 'libtest2-suite-perl']) assert.ok(apt.includes(pkg), `setup misses ${pkg}`);
  for (const pkg of ['pytest', 'ruff', 'maturin', 'miss_hit']) {
    assert.ok(calls.some((c) => c[0] === 'python3' && c.some((a) => new RegExp(`^${pkg}==\\d+\\.\\d+\\.\\d+$`).test(a))), `setup misses pinned Python module ${pkg}`);
  }
  for (const pkg of ['@types/node', 'eslint', 'prettier', 'typescript', 'typescript-eslint']) {
    assert.ok(calls.some((c) => c[0] === 'npm' && c.some((a) => new RegExp(`^${pkg}@\\d+\\.\\d+\\.\\d+$`).test(a))), `setup misses pinned npm package ${pkg}`);
  }
  for (const manifest of ['Cargo.toml', 'python/pyo3/Cargo.toml']) {
    assert.ok(calls.some((c) => c[0] === 'cargo' && c[1] === 'fetch' && c.includes('--locked') &&
      (manifest === 'Cargo.toml' ? !c.includes('--manifest-path') : c[c.indexOf('--manifest-path') + 1] === manifest)), `setup misses fetch for ${manifest}`);
  }
  assert.match(source, /snapshot\.ubuntu\.com\/ubuntu\/\d{8}T\d{6}Z/, 'Ubuntu packages need a fixed snapshot');
  assert.match(source, /Pin: origin snapshot\.ubuntu\.com\nPin-Priority: 1001/, 'snapshot packages must take precedence over installed versions');
  assert.match(source, /Check-Valid-Until: no/, 'the fixed archive must remain usable');
}

test('setup covers gate prerequisites with fixed versions', () => auditSetup(setupSource));

// Given a removed provider, when the audit runs, then it fails and names the prerequisite.
for (const name of ['riscv64gc-unknown-linux-gnu', 'gcc-riscv64-linux-gnu', 'qemu-user',
  'python3-venv', 'ruff==0.17.6', 'cargo fetch --locked\n', 'typescript-eslint@8.74.0',
  'mvdan.cc/gofumpt@v0.8.0', 'python/pyo3/Cargo.toml']) {
  test(`setup audit detects removed ${name.trim()}`, () => {
    assert.ok(setupSource.includes(name), `setup must contain ${name}`);
    const expected = name === 'gcc-riscv64-linux-gnu' ? 'riscv64-linux-gnu-gcc'
      : name === 'qemu-user' ? 'qemu-aarch64'
      : name.startsWith('ruff') ? 'ruff'
      : name.startsWith('cargo') ? 'Cargo.toml'
      : name.startsWith('typescript-eslint') ? 'typescript-eslint'
      : name.startsWith('mvdan') ? 'gofumpt' : name;
    assert.throws(() => auditSetup(setupSource.replace(name, '')), (error) =>
      error.message.includes('setup misses') && error.message.includes(expected));
  });
}


test('setup shell syntax is valid', () => {
  const r = spawnSync('/bin/bash', ['-n', join(root, '.github/workflows/gate-setup.sh')], { encoding: 'utf8' });
  assert.equal(r.status, 0, r.stderr);
});

test('setup pins Rust targets to the gate toolchain', () => {
  const calls = setupCalls(setupSource);
  const target = calls.find((c) => c[0] === 'rustup' && c[1] === 'target');
  assert.equal(target[target.indexOf('--toolchain') + 1], '1.100.1');
  assert.match(ciSource, /toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/);
});


test('setup creates the Octave package-list parent folder', () => {
  const calls = setupCalls(setupSource);
  assert.ok(calls.some((c) => c[0] === 'octave' && c.includes('--no-history') &&
    c.includes("mkdir(fileparts(pkg('local_list')));")), 'setup misses Octave package-list folder');
});

// Given an isolated package list, when Octave runs, then it does not write command history.
test('gate Octave tests disable command history', () => {
  const command = gateSource.split('\n').find((line) => line.startsWith('RICEMATH_COSMO_RESULTS=') && line.includes(' octave '));
  assert.ok(command, 'gate must run the Octave tests');
  assert.ok(command.includes(' --no-history '), 'Octave must disable command history');
});

// Given a fresh home, when the gate starts Octave, then package state stays in the build folder.
function runOctaveInit(source) {
  const command = source.split('\n').find((line) => line.startsWith('RICEMATH_COSMO_RESULTS=') && line.includes(' octave '));
  assert.ok(command, 'gate must run the Octave tests');
  const base = mkdtempSync(join(tmpdir(), 'gate-octave-'));
  try {
    for (const folder of ['home', 'matlab/src', 'matlab/generated', 'matlab/tests', 'target/matlab']) {
      mkdirSync(join(base, folder), { recursive: true });
    }
    writeFileSync(join(base, 'matlab/tests/run_tests.m'), `function failures = run_tests()
  expected = fullfile(pwd, 'target', 'matlab', 'octave_packages');
  assert(strcmp(pkg('local_list'), expected), 'gate must isolate the Octave package list');
  assert(exist(expected, 'file') == 2, 'gate must create the package list');
  failures = 0;
end
`);
    return spawnSync('/bin/bash', ['-eu', '-c', command], {
      cwd: base, env: { ...process.env, HOME: join(base, 'home') },
      encoding: 'utf8', timeout: 10000,
    });
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
}

test('gate isolates Octave package state on a fresh home', () => {
  const r = runOctaveInit(gateSource);
  assert.equal(r.status, 0, r.stderr);
});

test('Octave isolation check rejects the default package list', () => {
  const r = runOctaveInit(gateSource.replace("pkg('local_list', fullfile(pwd, 'target', 'matlab', 'octave_packages')); ", ''));
  assert.notEqual(r.status, 0, r.stderr);
  assert.match(r.stderr, /gate must isolate the Octave package list/);
});

// Given local workflows, when checked, then each workflow owns its jobs and uses portable runners.
test('platform workflows own their jobs and use portable runners', () => {
  for (const name of ['ci', 'release', 'release-ci', 'wheels', 'c-release', 'npm', 'cpan']) {
    const text = readFileSync(join(root, '.github/workflows', `${name}.yml`), 'utf8');
    assert.doesNotMatch(text, /uses:\s*[^\s]+\/\.github\/workflows\//);
    assert.doesNotMatch(text, /macos-1[34]\b|-march=native|target-cpu=native/);
  }
});

// Given release-ci.yml, when checked, then the jobs native, musl (Alpine) and emulated test the unpacked package.
test('release-ci tests the crate package as the user gets it', () => {
  const text = readFileSync(join(root, '.github/workflows/release-ci.yml'), 'utf8');
  const job = name => text.match(new RegExp(`\\n  ${name}:\\n([\\s\\S]*?)(?=\\n  [a-z]+:\\n|$)`))?.[1] ?? '';
  const core = /--config '?"?patch\.crates-io\.ricemath-core\.path=\\?"vendor\/generated\/num-core\\?"/;
  for (const name of ['native', 'musl', 'emulated']) {
    const body = job(name);
    assert.ok(body.length > 0, `${name} job exists`);
    assert.match(body, /cargo package --no-verify --allow-dirty --locked --config /, `${name} packages`);
    assert.match(body, core, `${name} patches the core crate`);
    assert.match(body, /test "(\$\{#crates\[@\]\}|\$#)" -eq 1/, `${name} checks one .crate file`);
    assert.match(body, /cp -R vendor\/generated\/num-core/, `${name} copies the core`);
  }
  const native = job('native');
  assert.match(native, /--workspace --exclude ricemath-cosmo/);
  assert.match(native, /cygpath -u/);
  assert.match(native, /cargo test --release --config /);
  assert.match(job('musl'), /\$\{CARGO_TARGET_DIR:-target\}\/package/);
  assert.match(job('musl'), /cargo test --release --config /);
  assert.match(job('emulated'), /CROSS_CONFIG="\$repo\/\.github\/cross\.toml" cross test --release --target \$\{\{ matrix\.target \}\}/);
  const cross = readFileSync(join(root, '.github/cross.toml'), 'utf8');
  for (const target of text.match(/- [a-z0-9_]+-unknown-linux-gnu[a-z]*/g).map(t => t.slice(2))) {
    assert.match(cross, new RegExp(`^\\[target\\.${target}\\]$`, 'm'), target);
  }
  for (const target of ['s390x-unknown-linux-gnu', 'powerpc64le-unknown-linux-gnu']) {
    assert.match(cross, new RegExp(`\\[target\\.${target}\\]\\nrunner = "native"`));
  }
});

// Given the supplied templates, when adapted, then the platform matrices and LF settings stay intact.
test('platform workflows retain template matrices and library values', () => {
  for (const name of ['release-ci', 'wheels', 'c-release']) {
    const text = readFileSync(join(root, '.github/workflows', `${name}.yml`), 'utf8');
    const source = readFileSync(join(root, 'docs/sources/ci-template', `${name}.yml`), 'utf8');
    const matrices = value => [...value.matchAll(/      matrix:\n([\s\S]*?)(?=    [a-z])/g)].map(m => m[0]);
    // The template matrices come first; the extra- jobs of wheels.yml add their own after them.
    assert.deepEqual(matrices(text).slice(0, matrices(source).length), matrices(source), `${name} matrix`);
    for (const setting of ['GIT_CONFIG_COUNT', 'GIT_CONFIG_KEY_0', 'GIT_CONFIG_VALUE_0', 'GIT_CONFIG_KEY_1', 'GIT_CONFIG_VALUE_1']) {
      assert.equal(text.match(new RegExp(`^  ${setting}:.*$`, 'm'))?.[0], source.match(new RegExp(`^  ${setting}:.*$`, 'm'))?.[0]);
    }
    assert.match(text, /  LIB_CAPI_PACKAGE: ricemath-cosmo-capi\n/);
    assert.doesNotMatch(text, /ricemath[-_]roots|pyrmathroots|catalog/);
    if (name !== 'c-release') {
      assert.match(text, /  LIB_WASM_PACKAGE: ricemath-cosmo-wasm\n/);
      assert.match(text, /  LIB_PYTHON_PACKAGE: pyrmathcosmo\n/);
    } else {
      assert.match(text, /  LIB_CAPI_FILE: ricemath_cosmo_capi\n/);
      assert.match(text, /  LIB_HEADER: ricemath_cosmo\.h\n/);
    }
  }
  const release = readFileSync(join(root, '.github/workflows/release-ci.yml'), 'utf8');
  for (const job of ['native', 'musl', 'emulated']) assert.ok(release.includes(`\n  ${job}:\n`));
  assert.match(release, /tags: \['v\*'\]\n  workflow_dispatch:/);
  // Counts: the build job, the sdist job and the freethreaded job each replay the fixtures.
  const wheels = readFileSync(join(root, '.github/workflows/wheels.yml'), 'utf8');
  assert.equal((wheels.match(/--example fixture_results > fixture_results.tsv/g) ?? []).length, 4);
  assert.equal((wheels.match(/python\/pyo3\/tests\/test_replay.py/g) ?? []).length, 3);
  assert.equal((wheels.match(/RICEMATH_COSMO_TRANSCRIPT=/g) ?? []).length, 3);
  assert.equal((wheels.match(/unset PYTHONPATH RICEMATH_COSMO_LIB/g) ?? []).length, 3);
});
