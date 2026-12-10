//go:build cgo && ricemath_capi

package samplingcgo

/*
#include <stdint.h>
*/
import "C"

import "runtime/cgo"

//export rmGoNext
func rmGoNext(handle C.uintptr_t) (word C.uint64_t) {
	state, ok := cgo.Handle(handle).Value().(*callState)
	if !ok {
		panic("samplingcgo: callback handle does not hold a call state")
	}
	if state.failed {
		return 0
	}
	defer func() {
		if value := recover(); value != nil {
			state.failed = true
			state.value = value
		}
	}()
	return C.uint64_t(state.rng.NextU64())
}
