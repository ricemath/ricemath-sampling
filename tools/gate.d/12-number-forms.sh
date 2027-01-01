step "exact input numbers: boundary, ratio rounding, arithmetic limits and list conversion"
cargo test --offline --locked --lib number::tests
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
step "C number forms: generated exports and indexed coverage"
python3 -I tools/gen_c_number_forms.py --check
cargo test --offline --locked $J -p ricemath-sampling-capi --test number_forms
step "Python number forms: generated type dispatch"
python3 -I tools/gen_python_number_forms.py --check
step "JavaScript number forms: generated bindings and coverage"
python3 -I tools/gen_wasm_number_forms.py --check
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-sampling-wasm
node wasm/tests/number-forms.mjs target/wasm32-unknown-unknown/release/ricemath_sampling_wasm.wasm
