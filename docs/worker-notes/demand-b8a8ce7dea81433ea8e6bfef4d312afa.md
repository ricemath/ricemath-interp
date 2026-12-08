# Worker notes: INTERP-PYPI-NAME-PYRMATH

- Plan: list tracked paths containing the old prefix, git mv them to pyrmath, then rewrite contents with perl (literal file lists, no xargs, per project permission rules).
- Add gate step `Python: package name prefix is pyrmath` to tools/gate.sh before the first Python step.
- Run tools/gate.sh and check for GATE GREEN.
- Done: folder renamed, 17 files rewritten, gate step added, old-prefix grep prints nothing.
- Gate run was refused by the permission system (needs approval), so GATE GREEN is not confirmed here.
