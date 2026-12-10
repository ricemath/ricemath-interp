# Install

## Requirements

- Go 1.24 or later (the `go` line of [go.mod](go.mod)).
- No C compiler.

## Install

```text
go get ricemath.com/interp@latest
```

For a fixed version, use `go get ricemath.com/interp@v0.1.1`.
Import the package:

```go
import "ricemath.com/interp"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/interp"
)

func main() {
	fmt.Println(interp.CheckGrid("x", []float64{0, 1, 3}, 2))
}
```

The program prints `<nil>`.

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later.
The ricemath.com go-import page names the go/ folder of the repository, which Go reads from 1.25.

## Offline build

Run `go mod vendor` while online. Then build with `-mod=vendor`.

## Work from a clone

```text
git clone https://github.com/ricemath/ricemath-interp
cd ricemath-interp/go
go test ./...
```

The repository-only tests run only in a clone.

## For maintainers

The folder cgo holds an optional package that calls the Rust C library.
It builds with the tag `ricemath_capi`.
