# Install the Go package cosmo

## Requirements

- Go 1.24 or newer. This is the `go` line of `go.mod`.
- No C compiler. The package is pure Go and uses the standard library only.

## Install

Run this command in your module:

```text
go get ricemath.com/cosmo@latest
```

To use a fixed version, run this command:

```text
go get ricemath.com/cosmo@v0.1.2
```

Import the package:

```go
import "ricemath.com/cosmo"
```

## Check the install

Put this program in `main.go`. Run `go run .`.

```go
package main

import (
	"fmt"

	"ricemath.com/cosmo"
)

func main() {
	fmt.Println(cosmo.Version)
}
```

The output is the version of the package.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com `go-import` page names the `go/` folder of the repository. Go reads that from version 1.25.

## Offline builds

Run `go mod vendor` once, with the network. Then build with `go build -mod=vendor ./...`.

## Work from a clone

```text
git clone https://github.com/ricemath/ricemath-cosmo
cd ricemath-cosmo/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The folder `cgo/` holds an optional package over the C library. It needs a C compiler and the library built with `cargo build --release -p ricemath-cosmo-capi`. The tag `ricemath_capi` selects the C build.
