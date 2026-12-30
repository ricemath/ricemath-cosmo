step "languages: each function of the C header, and the exports of the C library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_cosmo_capi.so
