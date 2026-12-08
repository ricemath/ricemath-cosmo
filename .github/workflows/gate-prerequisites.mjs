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
  'aarch64-linux-gnu-gcc', 'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go', 'gofumpt',
  'goimports', 'golangci-lint', 'maturin', 'mh_lint', 'mh_metric', 'mh_style', 'mkoctfile', 'node', 'octave',
  'perl', 'perlcritic', 'perltidy', 'podchecker', 'prove', 'python3', 'qemu-aarch64', 'ruff', 'rustup',
  'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc',
];
const TARGETS = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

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
    for (const tool of ['sudo', 'rustup', 'python3', 'go', 'cargo']) stub(bin, tool, 'exit 0');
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

test('release workflow: tag trigger, scoped id-token, pinned actions, no secrets', () => {
  const text = readFileSync(join(root, '.github', 'workflows', 'release.yml'), 'utf8');
  assert.match(text, /^name: release$/m);
  assert.match(text, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n(?!\s{2,}\S)/m);
  assert.doesNotMatch(text, /pull_request|workflow_dispatch|schedule|branches/);
  assert.match(text, /^permissions:\n {2}contents: read$/m);
  assert.equal(text.match(/id-token: write/g).length, 1);
  const publish = text.split(/^ {2}publish-crate:$/m)[1];
  assert.ok(publish, 'job publish-crate');
  assert.match(publish, /id-token: write/);
  assert.match(publish, /^ {4}needs: check$/m);
  assert.match(publish, /^ {4}environment: crates-io$/m);
  const uses = text.match(/uses: .*/g);
  assert.ok(uses.length >= 5);
  for (const line of uses) assert.match(line, /^uses: [\w./-]+@[0-9a-f]{40} # v\d/, line);
  assert.doesNotMatch(text, /secrets\./);
});

// Regression tests of the retired macOS runner check (tools/check_runners.sh).
// The retired runner names are split in the literals so that this file does not name them.
const RETIRED = ['macos-1' + '3', 'macos-1' + '4'];
const runnersCheck = join(root, 'tools', 'check_runners.sh');

function runnersIn(text) {
  const dir = mkdtempSync(join(tmpdir(), 'runners-'));
  try {
    writeFileSync(join(dir, 'wheels.yml'), text);
    return spawnSync('bash', [runnersCheck, dir], { encoding: 'utf8' });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

for (const name of RETIRED) {
  test('runner check: a workflow naming a retired runner fails ' + name, () => {
    assert.notEqual(runnersIn('runs-on: ' + name + '\n').status, 0);
  });
}

test('runner check: macos-15 and macos-15-intel pass', () => {
  const r = runnersIn('runs-on: macos-15-intel\nruns-on: macos-15\n');
  assert.equal(r.status, 0, r.stdout + r.stderr);
});

test('runner check: the workflows of this repository pass', () => {
  const r = spawnSync('bash', [runnersCheck, join(root, '.github', 'workflows')], { encoding: 'utf8' });
  assert.equal(r.status, 0, r.stdout + r.stderr);
});
