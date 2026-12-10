# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Get the module

```sh
go get ricemath.com/sampling@latest
```

To fix a version, use `@v0.1.1`.

## Import

```go
import "ricemath.com/sampling"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/sampling"
)

func main() {
	fmt.Println(sampling.Version)
}
```

## Direct proxy

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-sampling
cd ricemath-sampling/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The folder cgo holds an optional package over the C library. It needs cgo and the build tag `ricemath_capi`. See https://github.com/ricemath/ricemath-sampling/blob/HEAD/docs/go.md.
