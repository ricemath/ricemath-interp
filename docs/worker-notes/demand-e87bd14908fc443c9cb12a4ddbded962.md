# Worker notes demand-e87bd14908fc443c9cb12a4ddbded962

Plan: make wasm/js an installable npm package @ricemath/interp: package.json fields, load() with no argument,
wasm/build-npm.sh, README, .github/workflows/npm.yml (OIDC trusted publish), wasm/tests/package.mjs test.
Why: owner order 2026-12-07. No publish, no src/ change.
- wrote interp.js load(), README, npm.yml, package.mjs; next run test + tsc + workflow check
- package.mjs passes 4/4 in 24 s; running tsc, workflow check, replay
- check-types.mjs asserted private:true; changed to assert no private key; next full gate
- updated docs/wasm.md package lines; running tools/gate.sh
- 2026-12-07T23:09:36Z launcher: no commit for 61 s; 244 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-e87bd14908fc443c9cb12a4ddbded962.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/interp.d.ts, wasm/js/interp.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:10:45Z launcher: no commit for 64 s; 314 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-e87bd14908fc443c9cb12a4ddbded962.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/interp.d.ts, wasm/js/interp.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:11:47Z launcher: no commit for 60 s; 376 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-e87bd14908fc443c9cb12a4ddbded962.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/interp.d.ts, wasm/js/interp.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:12:48Z launcher: no commit for 60 s; 437 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-e87bd14908fc443c9cb12a4ddbded962.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/interp.d.ts, wasm/js/interp.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:13:49Z launcher: no commit for 60 s; 498 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-e87bd14908fc443c9cb12a4ddbded962.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/interp.d.ts, wasm/js/interp.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:14:50Z launcher: no commit for 60 s; 558 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-e87bd14908fc443c9cb12a4ddbded962.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/interp.d.ts, wasm/js/interp.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:15:51Z launcher: no commit for 60 s; 619 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-e87bd14908fc443c9cb12a4ddbded962.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/interp.d.ts, wasm/js/interp.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
