# @ricemath/extreme

Extreme value statistics for JavaScript: GEV and GPD distribution functions, return levels,
L-moments, PWM and maximum likelihood fits, in f64 and f32. All values are computed by the
WebAssembly module built from the Rust crate `ricemath-extreme`; the JavaScript file only
moves numbers in and out of it.

## Install

```sh
npm install @ricemath/extreme
```

Node 22 or later. The package has no dependencies.

## Example (Node)

```js
import {load} from "@ricemath/extreme";

// With no argument, load() reads the ricemath_extreme.wasm file of the package.
const m = await load();
console.log(m.version);
console.log(m.f64.gevCdf(0.4, 0.2, 1.3, 0.1));
console.log(m.f64.gevReturnLevel(100, 10, 2, 0.1));
const fit = m.f64.gevFitPwm([3.1, 4.7, 2.2, 5.9, 3.8, 4.4, 6.1, 2.9]);
console.log(fit.loc, fit.scale, fit.shape);
```

`load(bytes)` still takes an `ArrayBuffer`, a typed array or a compiled `WebAssembly.Module`
(for example when a bundler serves the `.wasm` file from another URL). In a browser,
`load()` fetches `ricemath_extreme.wasm` from the URL next to `extreme.js`.

Full API, error codes and f32 rules: [docs/wasm.md](https://github.com/ricemath/ricemath-extreme-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).
