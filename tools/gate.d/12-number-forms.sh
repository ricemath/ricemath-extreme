step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_forms.py --check
python3 -I tools/gen_python_forms.py --check
python3 -I tools/gen_wasm_forms.py --check
step "JavaScript number forms: table examples and bounds"
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-extreme-wasm --target wasm32-unknown-unknown
node wasm/tests/number_forms.mjs target/wasm32-unknown-unknown/release/ricemath_extreme_wasm.wasm
