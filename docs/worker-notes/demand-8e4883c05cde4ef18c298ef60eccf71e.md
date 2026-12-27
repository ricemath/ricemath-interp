Plan: add tools/python/stage_licences.sh and check_wheel_licences.py, wire them into wheels.yml/platform-wheels.yml, add a test reading workflows.
- focused test run: 5 tests, fixed one assertion; next: check python checker on a made wheel, commit
- checker verified on a CRLF wheel (pass) and a bad wheel (refused); committing
- last line: work committed; focused test 5/5 passed; full gate not run (time limit)
