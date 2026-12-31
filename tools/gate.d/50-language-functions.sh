step "language functions: regression tests, missing-function detection and C shared exports"
node --test tests/language_functions.mjs
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_interp_capi.so
