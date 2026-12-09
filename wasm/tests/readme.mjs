// The npm page wasm/js/README.md: the Node example runs on the built package and prints its comments,
// the sections are in order, every link is absolute, and no line names the old repository.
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

test('Node example runs on the built package and prints the output of its comments', () => {
  const heading = lines.indexOf('## Example (Node)');
  assert(heading >= 0, 'README has the section "## Example (Node)"');
  const start = lines.indexOf('```js', heading);
  const end = lines.indexOf('```', start + 1);
  assert(start > heading && end > start, 'section has a js code block');
  const code = lines.slice(start + 1, end);
  const prefix = '// output: ';
  const expected = code.filter(l => l.startsWith(prefix)).map(l => l.slice(prefix.length));
  assert(expected.length >= 2, 'example gives expected output in "// output: " comments');
  execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { stdio: 'ignore' });
  work = mkdtempSync(join(tmpdir(), 'ricemath-cosmo-readme-'));
  mkdirSync(join(work, 'node_modules', '@ricemath'), { recursive: true });
  symlinkSync(jsDir, join(work, 'node_modules', '@ricemath', 'cosmo'), 'dir');
  writeFileSync(join(work, 'package.json'), '{"name":"readme-test","private":true,"type":"module"}\n');
  writeFileSync(join(work, 'example.mjs'), code.join('\n') + '\n');
  const out = execFileSync('node', ['example.mjs'], { cwd: work, encoding: 'utf8' });
  assert.deepEqual(out.trimEnd().split('\n'), expected);
});

test('sections are in the order of the row', () => {
  const wanted = ['# @ricemath/cosmo', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
    '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];
  let inFence = false;
  const found = [];
  for (const line of lines) {
    if (line.startsWith('```')) inFence = !inFence;
    else if (!inFence && /^#{1,2} /.test(line)) found.push(line);
  }
  assert.deepEqual(found, wanted);
});

test('every link starts with https:// and no line names ricemath-cosmo-rust', () => {
  lines.forEach((line, i) => {
    assert(!line.includes('ricemath-cosmo-rust'), `README.md line ${i + 1} names ricemath-cosmo-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert(m[1].startsWith('https://'), `README.md line ${i + 1}: link ${m[1]} does not start with https://`);
    }
  });
});
