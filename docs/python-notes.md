# pyrmathsampling: notes for Python users

## You supply the random words

The package has no random generator. A random source `rng` is a callable or an iterator.
It gives unsigned 64-bit integers. A word outside 0 to 2**64-1 raises `OverflowError`.
An exception in your callable is raised again after the C call returns.

```python
import pyrmathsampling as sampling

words = iter([0x9E3779B97F4A7C15, 0xBF58476D1CE4E5B9, 0x94D049BB133111EB] * 4)
print(sampling.normal(10.0, 2.0, words))
```

## Number types

Float inputs are Python `float` values. Integer inputs must fit their C types.
Each function has an `_f32` twin. It rounds float inputs to single precision.
It returns the single-precision result as a Python `float`.
Rounding the inputs can change the draw count.

```python
import pyrmathsampling as sampling

print(sampling.uniform_open(1 << 63), sampling.uniform_open_f32(1 << 63))
```

## Sequences and buffers

Output and work buffers are mutable sequences. Make them the right length before the call.
The ctypes layer copies a buffer into a private C array and copies the result back.
If a call fails, the list that you passed keeps its old values.
The pyo3 module also accepts `bytes`, `bytearray`, `array.array` and `memoryview` as inputs.
The tests show no NumPy input. Convert an array with `list()` before the call.

```python
import pyrmathsampling as sampling

items = [0, 1, 2, 3, 4]
words = iter([0x9E3779B97F4A7C15, 0xBF58476D1CE4E5B9, 0x94D049BB133111EB] * 8)
sampling.shuffle(items, words)
print(sorted(items))
```

Some functions update a one-element list, for example `seen`, `len` and `w`.
A list of the wrong length raises `ValueError`. A wrong call signature raises `TypeError`.

## NaN and infinity

The checks of the Rust core reject NaN. A NaN input raises `InvalidInputError`.
The `name` attribute names the argument. A sampled value that is not finite raises `NoValueError`.

```python
import pyrmathsampling as sampling

try:
    sampling.exponential(float("nan"), iter([1, 2, 3]))
except sampling.InvalidInputError as error:
    print(error.name)
```

## Exceptions

All errors derive from `SamplingError`. Each class matches one Rust error kind and one C status code.

| Class | Kind | C status (low byte) | Also a |
|---|---|---|---|
| `InvalidInputError` | `INVALID_INPUT` | 1 | `ValueError` |
| `NoValueError` | `NO_VALUE` | 2 | `ArithmeticError` |
| `NoConvergenceError` | `NO_CONVERGENCE` | 3 | `ArithmeticError` |
| `NullPointerError` | `NULL_POINTER` | 4 | `ValueError` |
| `PanicError` | `PANIC` | 5 | `ArithmeticError` |
| `UnknownError` | `UNKNOWN_ERROR` | 6 | `ArithmeticError` |

`LibraryNotFoundError` is an `OSError`. It has no C status. It means the C library did not load.
An error has the fields `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
The pyo3 module gives the same classes as the ctypes layer.

## Argument names

Every function takes its arguments by position or by keyword. The names are in the stubs
(`__init__.pyi`). No argument has a default value.
The random source is the last argument, with the name `rng`.

```python
import pyrmathsampling as sampling

words = iter([0x9E3779B97F4A7C15, 0xBF58476D1CE4E5B9, 0x94D049BB133111EB] * 4)
print(sampling.normal(mean=10.0, standard_deviation=2.0, rng=words))
```

## Threads and the GIL

The C library keeps no state between calls. Each call has its own buffers and error detail.
`ctypes` releases the GIL during a C call. Your Python callable gets it again.
In the pyo3 module, `uniform_open` and `uniform_open_f32` release the GIL.
Use a separate random source and separate buffers in each thread.
A shared source changes the draw order.

## Which backend is in use

`pyrmathsampling.BACKEND` is `"pyo3"` or `"ctypes"`.
The package uses the compiled module when it imports and has every public name and error class.
Otherwise it uses the ctypes layer. Both layers give the same results.

```python
import pyrmathsampling

print(pyrmathsampling.BACKEND)
```

## Differences from the Rust API

- A function takes the random source as one `rng` argument. A call returns the value, or raises an exception.
- A function that fills a buffer returns `None` and updates your list.
- `reservoir_skip_next` returns a tuple `(skip, slot)` and updates `w`.
- `shuffle` calls the C function `shuffle_u64`.
- `latin_hypercube_centred` is a deprecated alias of `latin_hypercube_centered`.
  It raises `DeprecationWarning`.

See [the Python guide](python.md) for every function and argument.

## Source package and free-threaded Python

The source package holds the Rust sources and no built C library; the pyo3 module keeps every C function (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), and the ctypes layer loads them from the module file as its last step.
The free-threaded wheel for Python 3.14t builds with `--no-default-features --features free-threaded`, because abi3 wheels cannot serve the free-threaded build.
The workflow names these artifacts `extra-...`, so the `publish` job never uploads them.
