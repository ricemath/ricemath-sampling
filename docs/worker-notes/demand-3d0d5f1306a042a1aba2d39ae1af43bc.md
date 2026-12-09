# Notes demand-3d0d5f1306a042a1aba2d39ae1af43bc

- Plan: point repository/homepage/bugs fields to ricemath/ricemath-sampling in root and member Cargo.toml and wasm/js/package.json.
- Add checks to wasm/tests/package.mjs for repository.url, homepage, bugs.url, version, and no ricemath-sampling-rust in tarball.
- Run node --test wasm/tests/package.mjs, then tools/gate.sh.
- Gate green. Tarball test needs wasm/build-npm.sh output (not built here). Final: metadata checks pass.
