// Config cases of tests/settings.rs under Node, and the fingerprint of the defaults.
// Usage: node wasm/tests/settings.mjs <module.wasm>
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { load, ConfigError } from "../js/cosmo.js";

const cosmo = await load(readFileSync(process.argv[2]));
const { Settings } = cosmo;
const kindOf = (fn) => { try { fn(); } catch (e) { assert.ok(e instanceof ConfigError, String(e)); return e; } assert.fail("no error"); };
const yamlErr = (t) => kindOf(() => Settings.fromYaml(t));

// The fingerprint of Settings::DEFAULT.fingerprint() in Rust (tests/settings.rs run).
const RUST_DEFAULT_FINGERPRINT = 16982217922858535653n;
const d = new Settings();
assert.equal(d.fingerprint(), RUST_DEFAULT_FINGERPRINT);

// accepted forms
const t = "---\n# c\ncosmo:   # x\n  parameters: planck2018_ttteee_lowe_lensing_bao\r\n  parameters.h0: 70\n  parameters.h0_sd: 1.2\n  include_radiation: 0\n  halo_reference: 'mean'\n  concentration_relation:\n    set: duffy2008_200c_full_z0_2\n    b: -0.1\nagn:\n  radiative_efficiency: 0.1\n\tx\n";
const s = Settings.fromYaml(t);
assert.equal(s.get("parameters.h0"), 70);
assert.equal(s.get("parameters.h0_sd"), 1.2);
assert.equal(s.get("parameters.om0"), 0.3111);
assert.equal(s.get("include_radiation"), 0);
assert.equal(s.get("concentration_relation.b"), -0.1);
assert.equal(s.get("concentration_relation.b_sd"), 0);
const o = Settings.fromYaml("cosmo:\n  parameters.h0_sd: 1.2\n  parameters.h0: 70\n  parameters: planck2018_ttteee_lowe_lensing_bao\n");
assert.equal(o.get("parameters.h0"), 70);
assert.equal(o.get("parameters.h0_sd"), 1.2);
assert.equal(Settings.fromYaml("a: 1\n").fingerprint(), RUST_DEFAULT_FINGERPRINT);
assert.equal(Settings.fromYaml("").fingerprint(), RUST_DEFAULT_FINGERPRINT);

// errors with line and byte range
const slice = (text, e) => new TextDecoder().decode(new TextEncoder().encode(text).subarray(e.start, e.end));
let text = "cosmo:\n  halo_overdensti: 5\n";
let e = yamlErr(text);
assert.deepEqual([e.kind, e.line, slice(text, e), e.message], ["unknown key", 2, "halo_overdensti", "line 2: unknown key"]);
text = "cosmo:\n  halo_overdensity: 1e\n";
e = yamlErr(text);
assert.deepEqual([e.kind, e.line, slice(text, e)], ["not a finite number", 2, "1e"]);
for (const v of ["inf", "nan", "infinity", "1e999"]) assert.equal(yamlErr(`cosmo:\n  w0: ${v}\n`).kind, "not a finite number");
text = "cosmo:\n  parameters.h0: 70\n  parameters.h0_sd: -1\n";
e = yamlErr(text);
assert.deepEqual([e.kind, e.line, slice(text, e)], ["negative standard deviation", 3, "-1"]);
text = "cosmo:\n  concentration_relation:\n    set: duffy2008_200c_full_z0_2\n    a:\n      x: 1\n";
e = yamlErr(text);
assert.deepEqual([e.kind, e.line, slice(text, e)], ["block deeper than two levels", 5, "x"]);

const cases = [
  ["cosmo:\n  parameters.om0: 1.5\n", "value outside its range"],
  ["cosmo:\n  parameters.h0: 0\n", "value outside its range"],
  ["cosmo:\n  include_radiation: 2\n", "value outside its range"],
  ["cosmo:\n  parameters: nope\n", "unknown set name"],
  ["cosmo:\n  w0: 1\n  w0: 2\n", "key occurs two times"],
  ["cosmo:\n  - a\n", "YAML outside the accepted subset"],
  ["cosmo:\n  w0: [1]\n", "YAML outside the accepted subset"],
  ["cosmo:\n  w0: &a 1\n", "YAML outside the accepted subset"],
  ["cosmo:\n  w0: {a: 1}\n", "YAML outside the accepted subset"],
  ["cosmo:\n\tw0: 1\n", "text outside the accepted syntax"],
  ["cosmo:\n  w0 1\n", "text outside the accepted syntax"],
  ["cosmo:\n  w0: 'a\n", "text outside the accepted syntax"],
  ["---\n---\ncosmo:\n", "text outside the accepted syntax"],
];
for (const [c, kind] of cases) assert.equal(yamlErr(c).kind, kind, JSON.stringify(c));

// round trip, fingerprint, set and setNamed
const r = new Settings().set("parameters.h0", 70).set("halo_overdensity", 500);
assert.equal(Settings.fromYaml(r.yaml()).fingerprint(), r.fingerprint());
assert.notEqual(r.fingerprint(), RUST_DEFAULT_FINGERPRINT);
const n = new Settings().setNamed("parameters", "planck2018_ttteee_lowe_lensing_bao");
assert.equal(n.get("parameters.om0"), 0.3111);
assert.equal(kindOf(() => new Settings().set("nope", 1)).line, 0);
assert.equal(kindOf(() => new Settings().setNamed("parameters", "nope")).kind, "unknown set name");

// env text
const env = Settings.fromEnvText("# c\nOTHER=1\nexport RICEMATH_COSMO_PARAMETERS__H0=\"70\"\n");
assert.equal(env.get("parameters.h0"), 70);
assert.equal(env.get("parameters.h0_sd"), 0);
text = "A=1\nRICEMATH_COSMO_NOPE=1\n";
e = kindOf(() => Settings.fromEnvText(text));
assert.deepEqual([e.kind, e.line, slice(text, e)], ["unknown key", 2, "NOPE"]);
assert.equal(kindOf(() => Settings.fromEnvText("RICEMATH_COSMO_W0=1\nRICEMATH_COSMO_W0=2\n")).kind, "key occurs two times");
assert.equal(kindOf(() => Settings.fromEnvText("RICEMATH_COSMO_PARAMETERS__H0=-1\n")).kind, "value outside its range");
assert.equal(kindOf(() => Settings.fromEnvText("RICEMATH_COSMO_W0\n")).kind, "text outside the accepted syntax");

// one function with a changed setting: same bits as the plain call, different from the default
const plain = new Settings().set("include_radiation", 0).set("parameters.h0", 70).set("parameters.om0", 0.3);
const want = cosmo.f64.comovingDistance({ h0: 70, om0: 0.3 }, 0.5);
assert.equal(plain.call("comovingDistance", 0.5), want);
assert.notEqual(d.call("comovingDistance", 0.5), want);
assert.throws(() => d.call("hubbleTime", 1));
console.log("settings ok");
