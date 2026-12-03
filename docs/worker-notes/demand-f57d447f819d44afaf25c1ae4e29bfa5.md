# Worker notes: EXTREME-WASM-1

- Plan: add workspace member `wasm/` (plain C ABI, thread_local state), `call::<T>` for 25 functions, docs/wasm.md.
- Numbering (owner answer): C export order 0 to 30, then 20 appended core functions in module declaration order (31 to 50).
- Argument rule: leading scalars in Rust parameter order; a data slice is the rest of the list (data is last).
- Result lists: Params as loc, scale, shape; matrices in row order.
