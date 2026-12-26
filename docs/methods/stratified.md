# Methods of src/stratified.rs

`U` below is `uniform_open(word)`: a number in (0, 1), one word per draw.

## stratified

Calculates `out[i] = (i + U_i) / n` with `n = out.len()` (`1 <= n < 2^32`, else `InvalidInput` named `out`).

**Derivation.** `U_i` is uniform on (0, 1), so `(i + U_i)/n` is uniform on the `i`-th of `n` equal parts
`(i/n, (i+1)/n)`. Each part holds exactly one number. McKay, Beckman and Conover (1979) is named in the spec; not
read (`see-also`, `read: none`).

## latin_hypercube

Fills `out` (point-major, `d = out.len() / n` coordinates, `n` points) so that each coordinate has one number in
each of the `n` parts.

Steps: check `1 <= n < 2^32` (`n`), `out.len() >= n` and a multiple of `n` (`out`), `perm.len() == n` (`perm`). For
each coordinate `j`: set `perm = 0..n`, `shuffle(perm)`, then for each point `i` draw `U` and write
`(perm[i] + U) / n` at index `i d + j`.

**Derivation.** A shuffled `0..n` is a permutation, so every part `perm[i]` is used once per coordinate, and
within the part the number is uniform as for `stratified`. The coordinates use separate shuffles, so they are
independent. This is the construction of the Latin hypercube; the paper of McKay, Beckman and Conover (1979)
is named in the spec and was not read.

## latin_hypercube_centered

Same as `latin_hypercube`, but the point is the middle of its part: `(2 perm[i] + 1) / (2 n)`, and no `U` is drawn.

**Derivation.** The middle of part `s` of `n` equal parts is `(s + 1/2)/n = (2 s + 1)/(2 n)`. The input checks and
the shuffles are those of `latin_hypercube`.

## jittered_grid

Fills `out` with `k^d` points of dimension `d` (`k >= 1`, `d >= 1`, `k^d < 2^32`, `out.len() = k^d d`), one in each
cell of the grid of `k` parts per axis.

Steps: for each cell `p = 0..k^d` and axis `j = 0..d`: `digit = (p / k^(d-1-j)) mod k` and
`out[p d + j] = (digit + U) / k`.

**Derivation.** The base-`k` digits of `p` name the cell, and `(digit + U)/k` is uniform inside the `digit`-th
part of the axis, as for `stratified`. The draws go in cell order, axis by axis.
