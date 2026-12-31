step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete

step "Generated uncertainty forms are current"
python3 -I tools/gen_uncertain_rest.py --check
