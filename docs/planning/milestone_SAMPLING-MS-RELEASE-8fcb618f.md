# Milestone SAMPLING-MS-RELEASE-8fcb618f: Release: the next version

- SAMPLING-MUTANTS-3-BERNOULLI-ALIAS-GAMMA-NORMAL-UNIFORM | Sampling tests: kill the 16 mutants that the tests do not catch in src/bernoulli.rs, src/alias.rs, src/gamma.rs, src/normal.rs, src/uniform.rs and src/float.rs. | cc803d35a97b3ea935080971d15fd105b590c447
  - SAMPLING-REFACTORY-4-FIXTURE-REPLAY-TEST-SAMPLING-TEST | Refactory 4: clear 7 lint standard v1 findings in 7 files (fixture, replay-test, sampling-test, stratified-test) with behaviour unchanged | ee87af5b8f95473071ef5f127ebbf404d2cc679e
    - SAMPLING-REFACTORY-3-SAMPLINGCGO-DOCS-REPLAY | Refactory 3: clear 45 lint standard v1 findings in 10 files (samplingcgo, docs, replay, samplingcgo-test) with behaviour unchanged | f66511c85e63c42c851b021aedba5667eb6da0a5
      - SAMPLING-REFACTORY-2-SAMPLING | Refactory 2: clear 41 lint standard v1 findings in `wasm/js/sampling.js` with behaviour unchanged | e3bad55bd6a7ab8b085df589b2c4ba514822a2a8
- SAMPLING-RENAME-LATIN-HYPERCUBE-CENTRED-TO-LATIN-HYPERCUBE | Rename latin_hypercube_centred to latin_hypercube_centered in every binding and keep the old names as deprecated aliases | none (closed without a recorded merge)
  - SAMPLING-RENAME-LATIN-HYPERCUBE-CENTRED-TO-LATIN-HYPERCUBE-1 | Rename the Rust and C ABI Latin hypercube samplers | 0744de80232bdbc114440dba70d6df4ce548f947
  - SAMPLING-RENAME-LATIN-HYPERCUBE-CENTRED-TO-LATIN-HYPERCUBE-2 | Expose centered sampler names in Excel, Go, MATLAB, and Perl | c532cbb709efdf004bd65fb0df0766cdc97eca20
  - SAMPLING-RENAME-LATIN-HYPERCUBE-CENTRED-TO-LATIN-HYPERCUBE-3 | Rename the sampler in Python, WASM, and remaining bindings and verify the repository gate | d8c3674bad13892bd489f42b9528e08888a9b5f4
