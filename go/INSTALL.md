# Install

## Requirements

- Go 1.24 or later (the `go` line of `go.mod`).
- No C compiler. The package uses the standard library only.

## Install

```sh
go get ricemath.com/extreme@latest
```

To fix a version, use `go get ricemath.com/extreme@v0.1.1`.

Import the package:

```go
import "ricemath.com/extreme"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/extreme"
)

func main() {
	p, err := extreme.GevPdf(-3.0, 0.0, 1.0, -2.0)
	fmt.Println(p, err)
}
```

The output is `0.02681734537... <nil>`.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The go-import page of ricemath.com names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your module. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-extreme
cd ricemath-extreme/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The folder `cgo` holds an optional package that calls the Rust C library. It needs a C compiler and the build tag `ricemath_capi`. See https://github.com/ricemath/ricemath-extreme/blob/HEAD/docs/go.md.
