step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check
<<<<<<< HEAD
python3 -I tools/gen_wasm_number_forms.py --check
=======

python3 -I tools/gen_python_number_forms.py --check
>>>>>>> c5c137dacbf56e7a45880cf3179164a6cd8677c0
