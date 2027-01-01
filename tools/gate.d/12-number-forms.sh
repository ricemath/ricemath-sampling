step "exact input numbers: boundary, ratio rounding, arithmetic limits and list conversion"
cargo test --offline --locked --lib number::tests
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
