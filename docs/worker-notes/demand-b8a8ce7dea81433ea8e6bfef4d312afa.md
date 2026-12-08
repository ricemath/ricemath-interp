# Worker notes: INTERP-PYPI-NAME-PYRMATH

- Plan: list tracked paths containing the old prefix, git mv them to pyrmath, then rewrite contents with perl (literal file lists, no xargs, per project permission rules).
- Add gate step `Python: package name prefix is pyrmath` to tools/gate.sh before the first Python step.
- Run tools/gate.sh and check for GATE GREEN.
