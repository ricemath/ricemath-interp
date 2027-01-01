echo "== assistant descriptions: coverage, example results, question search and package resource"
export PYTHONPATH="$PWD/python${PYTHONPATH:+:$PYTHONPATH}"
export RICEMATH_INTERP_LIB="$PWD/target/release/libricemath_interp_capi.so"
python3 tools/check_assistant.py pyrmathinterp --self-test
python3 tools/check_assistant.py pyrmathinterp
node --test tests/assistant.mjs
