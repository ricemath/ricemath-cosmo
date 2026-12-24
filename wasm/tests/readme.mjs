// The npm page wasm/js/README.md: each example of the page runs on the built package and prints the text
// that the page shows, each function of the type declarations has a section, the sections are in order,
// every link is absolute or inside the page, and no line names the old repository.
// Usage: node --test wasm/tests/readme.mjs
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const lines = readFileSync(join(jsDir, 'README.md'), 'utf8').split('\n');
let work;
after(() => { if (work) rmSync(work, { recursive: true, force: true }); });

function section(title) {
  const start = lines.indexOf(title);
  assert(start >= 0, `README has the section "${title}"`);
  let end = lines.findIndex((l, i) => i > start && /^## /.test(l));
  if (end < 0) end = lines.length;
  return lines.slice(start + 1, end);
}

// Returns the lines of every fenced block that has the given info string, with the block that follows it.
function blocks(part, info) {
  const found = [];
  for (let i = 0; i < part.length; i++) {
    if (part[i] !== '```' + info) continue;
    const end = part.indexOf('```', i + 1);
    found.push({ code: part.slice(i + 1, end), after: i, end });
    i = end;
  }
  return found;
}

function runner() {
  execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { stdio: 'ignore' });
  work = mkdtempSync(join(tmpdir(), 'ricemath-cosmo-readme-'));
  mkdirSync(join(work, 'node_modules', '@ricemath'), { recursive: true });
  symlinkSync(jsDir, join(work, 'node_modules', '@ricemath', 'cosmo'), 'dir');
  writeFileSync(join(work, 'package.json'), '{"name":"readme-test","private":true,"type":"module"}\n');
  return (source) => {
    writeFileSync(join(work, 'example.mjs'), source);
    return execFileSync('node', ['example.mjs'], { cwd: work, encoding: 'utf8' }).trimEnd().split('\n');
  };
}

// Given the Quick start, when each program with "// output: " comments runs, then it prints those comments.
test('Quick start programs run on the built package and print the output of their comments', () => {
  const run = runner();
  const programs = blocks(section('## Quick start'), 'js').filter(b => b.code.some(l => l.startsWith('// output: ')));
  assert(programs.length >= 2, 'a program with a result and a program with an error');
  for (const { code } of programs) {
    const prefix = '// output: ';
    const expected = code.filter(l => l.startsWith(prefix)).map(l => l.slice(prefix.length));
    assert.deepEqual(run(code.join('\n') + '\n'), expected);
  }
});

// Scenario: JavaScript usage pages. Given the page, when the sections are read, then the plain
// introduction omits uncertainty, and the later section pairs both calls and shows the gradient check.
test('the uncertainty section comes after the plain sections and its programs print their comments', () => {
  const intro = [...section('## Install'), ...section('## Quick start')].join('\n');
  assert(!/uncertain|stdDev/i.test(intro), 'the plain introduction omits uncertainty');
  const part = section('## Measured inputs and uncertainty');
  const text = part.join('\n');
  assert(text.includes('does not change') && text.includes('independent') && text.includes('correlation'));
  assert(text.includes('gradient'), 'the gradient is shown');
  const run = runner();
  const programs = blocks(part, 'js');
  assert(programs.length >= 2);
  for (const { code } of programs) {
    const expected = code.filter(l => l.startsWith('// output: ')).map(l => l.slice('// output: '.length));
    assert.deepEqual(run(code.join('\n') + '\n'), expected);
  }
});

// Given the Functions section, when the example of each function runs, then it prints the text after it.
test('function examples print the text that the page shows', () => {
  const run = runner();
  const part = section('## Functions');
  const examples = [];
  for (let i = 0; i < part.length; i++) {
    if (part[i] !== '**Example:**') continue;
    const js = blocks(part.slice(i), 'js')[0];
    const text = blocks(part.slice(i), 'text')[0];
    assert(js && text && text.after > js.end, `example after line ${i} has a js block and a text block`);
    examples.push({ code: js.code.join('\n'), expected: text.code });
  }
  assert(examples.length >= 36, `the page has an example for each function (found ${examples.length})`);
  const pre = [
    "import { load } from '@ricemath/cosmo';",
    'const cosmo = await load();',
    'const params = { h0: 70, om0: 0.3, tCmb0: 2.725, nEff: 3.046 };',
    'const gparams = { h0: 70, om0: 0.3 };',
  ];
  const source = pre.join('\n') + '\n' + examples.map(e => `{\n${e.code}\n}`).join('\n') + '\n';
  assert.deepEqual(run(source), examples.flatMap(e => e.expected));
});

// Given cosmo.d.ts, when its functions are listed, then each has its own section with the labels of the row.
test('each function of the type declarations has a section with all labels', () => {
  const dts = readFileSync(join(jsDir, 'cosmo.d.ts'), 'utf8');
  const body = dts.split('export interface Functions {')[1].split('\n}\n')[0];
  const names = [...body.matchAll(/^ {2}(\w+)\(/gm)].map(m => m[1]);
  assert(names.length >= 38, 'the declarations list the functions');
  const part = section('## Functions').join('\n');
  for (const name of names) {
    const at = part.indexOf(`\n### \`${name}\`\n`);
    assert(at >= 0, `section for ${name}`);
    const text = part.slice(at + 1).split('\n### ')[0];
    for (const label of ['**In plain words:**', '**Call:**', '**Inputs:**', '**Result:**', '**Errors:**', '**Example:**', '**Method:**']) {
      assert(text.includes(label), `${name} has ${label}`);
    }
  }
});

test('sections are in the order of the row', () => {
  const wanted = ['# @ricemath/cosmo, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
    '## Measured inputs and uncertainty', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
  let inFence = false;
  const found = [];
  for (const line of lines) {
    if (line.startsWith('```')) inFence = !inFence;
    else if (!inFence && /^#{1,2} /.test(line)) found.push(line);
  }
  assert.deepEqual(found, wanted);
});

test('every link starts with https:// or is a link inside the page, and no line names ricemath-cosmo-rust', () => {
  lines.forEach((line, i) => {
    assert(!line.includes('ricemath-cosmo-rust'), `README.md line ${i + 1} names ricemath-cosmo-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert(m[1].startsWith('https://') || m[1].startsWith('#'), `README.md line ${i + 1}: link ${m[1]} is not absolute`);
    }
  });
});
