step "language functions: each language folder against the C header and the C library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
cargo build --offline --locked ${J:-} --release --manifest-path capi/Cargo.toml
python3 -I tools/check_language_functions.py --exports target/release/libricemath_extreme_capi.so
