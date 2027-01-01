# Exact numbers in the Rust source

An exact number has no measurement in it: an integer, a fraction of two integers in a formula, a number that a standard defines, or a mathematical constant. It is rounded to the float type one time only.

## The rule

- a. A fraction is two integers and one division in the float type (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with the one constant.
- e. A mathematical constant comes from `core::f64::consts` (or `f32`), or it is one constant with 17 significant digits and its exact formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is not exact: it is written as the source prints it, with the mark `cited`.

## The marks

A mark is a `//` comment that starts with the mark and has text after the colon.

- `// cited: <source>` on the line, or `// cited-begin: <source>` ... `// cited-end`: rule g.
- `// exact-ok: <reason>`: only a tolerance or a limit of an algorithm.
- `// exact-ok-begin: <reason>` ... `// exact-ok-end`: only a table of constants of rule e.

## The check

`python3 -I tools/check_exact_numbers.py` reads the files of `tools/exact_scope.txt` (up to a line `#[cfg(test)]`). `--self-test` runs the cases in memory. The gate step is `tools/gate.d/15-exact-numbers.sh`.

## Scope

The scope has 18 files. Files that are not in the scope:

- `src/directional.rs`: 1 refused literal (for a later task).
- `src/tables.rs`: made file, 0 refused literals.
- the files in `src/generated/`: made files.
