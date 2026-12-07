# @ricemath/cosmo

JavaScript wrapper of the ricemath-cosmo WebAssembly module. The package holds the module
(`cosmo.wasm`); the wrapper computes nothing itself. Node 22 or later, or a browser.

```sh
npm install @ricemath/cosmo
```

```js
import { load } from '@ricemath/cosmo';

// No argument: load the cosmo.wasm file of the package.
const cosmo = await load();
console.log(cosmo.version);
console.log(cosmo.functionNames.length, 'functions');
// load(bytes) also accepts module bytes or a compiled WebAssembly.Module.
const age = cosmo.f64.age;
console.log(typeof age);
```

See [docs/wasm.md](https://github.com/ricemath/ricemath-cosmo-rust/blob/main/docs/wasm.md) for the
function list, the model inputs, the errors and the f32 calls.

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
