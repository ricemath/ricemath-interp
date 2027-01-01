Plan: replace tools/gen_number_forms.py with the full tool text from the packet (via scratch, expand -i -t 4), add gate step 'Number forms' in tools/gate.sh (or tools/gate.d/12-number-forms.sh if gate is joined), add AGENTS.md Number forms section, CHANGELOG entry, git rm -r scratch2 after checking for work only there.
Why: the present tool is a short partial file; the gate needs the full tool with --check.
- 06:28 copied tool from scratch2 (sha de600d25 matches), git rm -r scratch2 done; other scratch2 files are joined/generated artifacts of other rows, not moved
- 06:28 tool in place, parts --check ok, --check ok, ruff check ok. Finishing.
