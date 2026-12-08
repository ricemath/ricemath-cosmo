# @ricemath/cosmo

JavaScript wrapper of the ricemath-cosmo WebAssembly module. The package holds the module
(`cosmo.wasm`); the wrapper computes nothing itself. Node 22 or later, or a browser.

```sh
npm install @ricemath/cosmo
```

```js
import { load } from '@ricemath/cosmo';

// No argument: load the cosmo.wasm file of the package.
// load(bytes) also accepts module bytes or a compiled WebAssembly.Module.
const cosmo = await load();
const params = { h0: 70, om0: 0.3, tCmb0: 2.725, nEff: 3.046 };
const d = cosmo.f64.luminosityDistance(params, 1);
console.log(`module ${cosmo.version}`);
console.log(`luminosity distance at z 1: ${d.toPrecision(15)} Mpc`);
```

See [docs/wasm.md](https://github.com/ricemath/ricemath-cosmo-rust/blob/HEAD/docs/wasm.md) for the
function list, the model inputs, the errors and the f32 calls.

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
