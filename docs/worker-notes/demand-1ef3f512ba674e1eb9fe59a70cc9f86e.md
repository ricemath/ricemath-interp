# Worker notes demand-1ef3f512ba674e1eb9fe59a70cc9f86e
- Plan: rewrite .github/workflows/ci.yml gate job to use the shared image digest, fetch-depth 0, safe.directory; trim gate-setup.sh to cargo fetch only; update gate-prerequisites.mjs cases.
- Keep tools/gate.sh untouched. Run node --test on gate-prerequisites.mjs.
- 13:42 Verified: ci.yml and gate-setup.sh already match the proven files; node --test gate-prerequisites.mjs 73/73 pass; tools/gate.sh unchanged vs base. Not running full gate (budget).
