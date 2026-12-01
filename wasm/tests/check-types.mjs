// Check the handwritten declarations against the loaded public API, without npm.
import assert from node:assert/strict;
import { readFileSync } from node:fs;
import * as wrapper from ../js/cosmo.js;

try {
  const source = readFileSync(new URL(../js/cosmo.js, import.meta.url), utf8);
  const types = readFileSync(new URL(../js/cosmo.d.ts, import.meta.url), utf8);
  assert(!/^export\s+(?:\{|default\b)/m.test(source), unsupported
