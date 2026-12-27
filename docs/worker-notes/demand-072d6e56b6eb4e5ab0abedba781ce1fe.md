I will inspect the packaging and licence check paths named by the retained review.
I will fix the focused wheel and Go failures within packet scope, then run checks for changed paths.
I will record outcomes here as work proceeds because launcher requires durable run notes.
- 2026-12-27T06:20:03Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-072d6e56b6eb4e5ab0abedba781ce1fe.md.
Baseline: generator and npm/C copy checks pass; Go licence test was not yet run from its module. Direct sdist build without ignored Python licence copies succeeds; inspect archive install behavior next.
Review confirms gate wheel build creates ignored python/ licence copies before later sdist build; that sequence causes duplicate archive entries. Workflow sdist job also copies them. Next remove sdist copies and sync Go NOTICE.
- 2026-12-27T06:22:35Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-072d6e56b6eb4e5ab0abedba781ce1fe.md, go/NOTICE, tools/gate.sh.
- 2026-12-27T06:23:36Z launcher: no commit for 60 s; 304 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-072d6e56b6eb4e5ab0abedba781ce1fe.md, go/NOTICE, tools/gate.sh.
Focused reproduction confirmed source archive duplicates licences when wheel copies remain. Gate now validates and removes only root-equal generated copies before sdist; workflow sdist no longer copies them. Wheel licence ZIP check and sdist install/replay pass. Added missing copy for macOS/Windows wheel job; validating workflow and Go now.
Final focused checks passed: third_party_notices --check, check_licence_copies, npm package tests (6/6), Go tests (125/125), wheel licence equality, sdist install/replay (5/5), workflow pin check, and diff whitespace check. Full gate not run per session budget; factory runs it.
