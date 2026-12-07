# pyrmsampling

Reproducible random sampling for Python. The wheel holds the C library of
the Rust crate `ricemath-sampling` and calls it through standard-library `ctypes`.

```sh
pip install pyrmsampling
```

```python
import pyrmsampling
```

See `docs/python.md` in the repository for the API, the thread rules and an example.
