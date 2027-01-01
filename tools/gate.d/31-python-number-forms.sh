step "Python: number-type dispatch and registry coverage"
PYTHONPATH="$PWD/python${PYTHONPATH:+:$PYTHONPATH}" \
  RICEMATH_INTERP_LIB="$PWD/target/release/libricemath_interp_capi.so" \
  python3 -m pytest -q -p no:cacheprovider python/tests/test_number_forms.py
