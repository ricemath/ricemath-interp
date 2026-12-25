Plan: port fd_weights + uncertain to Go first (translate Rust), then Ada, wasm, excel; commit after each. Tests replay tests/fd_weights_data and tests/uncertain_data.
Go done+tested (go/fdweights.go, go/uncertain.go). Next Ada, then wasm, excel, docs.
Ada Fd_Weights compiles; next Ada Uncertain + tests
