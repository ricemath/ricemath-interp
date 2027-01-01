echo "== the import of the Python package keeps the state of the interpreter lock"
PYTHONPATH="$PWD/python${PYTHONPATH:+:$PYTHONPATH}" python3 -m pytest -q -p no:cacheprovider python/tests/test_gil_probe.py
