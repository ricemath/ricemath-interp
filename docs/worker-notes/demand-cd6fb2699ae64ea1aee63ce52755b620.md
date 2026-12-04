Read the repository plan and rules before changing the gate and workflow.
Add fail-fast prerequisite checks and focused Node regression tests.
Keep repository-file guards while removing missing-tool skip paths.
Pin workflow actions, provide CI setup, and validate with the full project gate.
Added Node regression tests first; 29 prerequisite cases fail against the original gate, as expected. Now adding fail-fast checks and removing tool skip branches.
All 32 focused cases pass. Added pinned CI actions and setup script; reviewing the transformed gate before its full run.
