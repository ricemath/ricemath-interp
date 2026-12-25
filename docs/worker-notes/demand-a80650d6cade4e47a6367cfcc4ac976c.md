Plan: port src/aaa.rs to Go first, then Ada, wasm, excel; replay tests/aaa_data/aaa.tsv; docs+changelog; commit per language.
Go port done+committed (go/aaa.go). Next Ada.
Ada written; building (gprbuild)
wasm done. Next excel, then docs/changelog, then gate.
excel done. Next docs/changelog/gate.
docs done; running tools/gate.sh in background
