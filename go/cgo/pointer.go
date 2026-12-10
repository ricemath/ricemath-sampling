//go:build cgo && ricemath_capi

package samplingcgo

import "unsafe"

// rawPointer names unsafe.Pointer in a file without import "C", so the cgo files need no unsafe import
// of their own (gocritic dupImport sees the cgo alias of unsafe and a second import of it).
type rawPointer = unsafe.Pointer
