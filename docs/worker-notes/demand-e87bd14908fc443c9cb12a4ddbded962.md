# Worker notes demand-e87bd14908fc443c9cb12a4ddbded962

Plan: make wasm/js an installable npm package @ricemath/interp: package.json fields, load() with no argument,
wasm/build-npm.sh, README, .github/workflows/npm.yml (OIDC trusted publish), wasm/tests/package.mjs test.
Why: owner order 2026-12-07. No publish, no src/ change.
- wrote interp.js load(), README, npm.yml, package.mjs; next run test + tsc + workflow check
- package.mjs passes 4/4 in 24 s; running tsc, workflow check, replay
- check-types.mjs asserted private:true; changed to assert no private key; next full gate
- updated docs/wasm.md package lines; running tools/gate.sh
