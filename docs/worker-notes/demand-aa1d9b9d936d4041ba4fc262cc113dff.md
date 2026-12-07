# demand-aa1d9b9d notes
Task: clear go::gocritic findings in go/periodic_test.go and go/spline.go.
Plan: run golangci-lint on go/, fix any gocritic site with behaviour unchanged, lower baseline if listed.
First look: baseline.txt has no go entries and neither file has a nolint; checking the linter.
Fixed periodicCase unnamedResult (named results x, y) and CubicSplineSlopes paramTypeCombine; baseline.txt has no go entries so nothing to lower. Running go lint/tests then gate.
go lint clean, pure go tests pass; cgo needs target/release lib which gate builds. Running tools/gate.sh.
