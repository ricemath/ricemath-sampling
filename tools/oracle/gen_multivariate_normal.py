"""Generate replay data of cholesky_lower and multivariate_normal: O mpmath, X numpy and scipy."""
from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys
from functools import partial
from itertools import chain
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from gen_fixtures import Gen
    from methods import Arith, Sampler, Typ
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
# Loaded by name: only the oracle environment has mpmath, numpy and scipy.
mpmath = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
stats = importlib.import_module("scipy.stats")
m = importlib.import_module("methods")
shared = importlib.import_module("gen_fixtures")
OUT = HERE.parent.parent / "tests" / "data"
HILBERT = [[1.0 / (i + j + 1) for j in range(5)] for i in range(5)]
COVS = {"n1": [[2.25]], "rho09": [[1.0, 0.9], [0.9, 1.0]],
        "rho999": [[1.0, -0.999], [-0.999, 1.0]],
        "n3": [[4.0, 2.0, 0.5], [2.0, 5.0, 1.5], [0.5, 1.5, 3.0]], "hilbert5": HILBERT}
MEANS = {"n1": [3.0], "rho09": [1.0, -2.0], "rho999": [0.5, 0.25],
         "n3": [1.0, 2.0, -3.0], "hilbert5": [0.0, 1.0, -1.0, 2.0, 10.0]}
BAD_COV = [("notspd", 2, [1.0, 2.0, 2.0, 1.0]), ("asym", 2, [1.0, 0.5, 0.25, 1.0]),
           ("nan", 2, [1.0, math.nan, math.nan, 1.0]), ("zero", 1, [0.0]),
           ("short", 2, [1.0, 0.0, 1.0]), ("n0", 0, []), ("badlower", 2, [1.0, 0.0, 0.0, 1.0])]
BAD_MVN = [("empty", [], [], "mean"), ("nanmean", [math.nan], [1.0], "mean"),
           ("short", [1.0, 2.0], [1.0, 0.0, 1.0], "lower"),
           ("zerodiag", [1.0], [0.0], "lower"), ("infl", [1.0], [math.inf], "lower"),
           ("badout", [1.0], [1.0], "out")]


def chol(a: list[list], arith: Arith) -> list[list]:
    """Return L of the stated method (row by row, sums from k = 0) in one arithmetic."""
    n = len(a)
    low = [[arith.c(0.0)] * n for _ in range(n)]
    for i in range(n):
        for j in range(i + 1):
            s = a[i][j]
            for k in range(j):
                s = s - low[i][k] * low[j][k]
            low[i][j] = arith.fn("sqrt", s) if i == j else s / low[j][j]
    return low


def cov_rows(gen: Gen, typ: Typ) -> None:
    """Add the cholesky_lower rows (variant <case>/s1/j<flat index>)."""
    for case, raw in COVS.items():
        n = len(raw)
        cov = [[typ.round(v) for v in r] for r in raw]
        flat = list(chain.from_iterable(cov))
        args = [float(n), *flat]
        with mpmath.workdps(shared.DPS):
            exact = chol([[mpmath.mpf(v) for v in r] for r in cov], m.Arith("mp"))
        scale = float(max(abs(v) for v in flat)) ** 0.5
        np_l = np.linalg.cholesky(np.array(cov))
        for i in range(n):
            for j in range(n):
                o = exact[i][j]
                assert abs(float(o) - np_l[i, j]) <= 1e-6 * scale, ("route X", case, i, j)
                row = shared.FRow("cholesky_lower", f"{case}/s1/j{i * n + j}", args, o=o,
                                  scale=scale if j <= i else 0.0, x=float(np_l[i, j]))
                gen.frows[typ.name].append(row)


def sample(s: Sampler, q: list, n: int, j: int) -> tuple:
    """Return (out[j], scale) of one call: z in index order, then the sum over k <= j."""
    mean, low = q[:n], q[n:]
    z = [s.standard_normal() for _ in range(n)]
    acc = s.a.c(0.0)
    size = s.a.c(0.0)
    for k in range(j + 1):
        acc = acc + low[j * n + k] * z[k][0]
        size = size + abs(low[j * n + k]) * z[k][1]
    return mean[j] + acc, abs(mean[j]) + 2 * size


def sample_rows(gen: Gen, typ: Typ) -> None:
    """Add the multivariate_normal rows: factors from the rounded covariance."""
    for case, raw in COVS.items():
        n = len(raw)
        cov = [[typ.round(v) for v in r] for r in raw]
        with mpmath.workdps(shared.DPS):
            low = chol([[mpmath.mpf(v) for v in r] for r in cov], m.Arith("mp"))
        params = [typ.round(v) for v in MEANS[case]] + [typ.round(float(v)) for r in low
                                                          for v in r]
        for j in range(n):
            for seed in shared.seeds(6):
                row = shared.run_float(gen, typ, "multivariate_normal",
                                       partial(sample, n=n, j=j), case, params, seed, 0)
                if row is not None:
                    row.variant = f"{case}/s{seed}/j{j}"
                    gen.frows[typ.name].append(row)


def moment_tests(gen: Gen) -> None:
    """Route X: the float64 mirror's sample moments against numpy and scipy (4 sigma)."""
    count = 4000
    for case, raw in COVS.items():
        n = len(raw)
        s = gen.sampler("f64", m.F64, 20261201)
        low = chol([[np.float64(v) for v in r] for r in raw], s.a)
        flat = list(chain.from_iterable(low))
        rows = np.array([[float(sample(s, MEANS[case] + flat, n, j)[0]) for j in range(n)]
                         for _ in range(count)])
        ref = stats.multivariate_normal(MEANS[case], raw)
        worst = 0.0
        for j in range(n):
            se = math.sqrt(ref.cov[j, j] / count)
            worst = max(worst, abs(rows[:, j].mean() - ref.mean[j]) / se)
        assert worst <= 4.5, ("route X", case, worst)
        gen.notes.append(f"mean {case} {worst:.2f} se")


def write(gen: Gen, typ: Typ, date: str) -> None:
    """Write one data file."""
    cov_rows(gen, typ)
    sample_rows(gen, typ)
    for case, n, cov in BAD_COV:
        args = [float(n), *[typ.round(v) for v in cov]]
        name = "covariance" if case != "n0" else "n"
        if case == "badlower":
            name = "lower"
        gen.frows[typ.name].append(shared.FRow("cholesky_lower", f"{case}/s1/j0", args,
                                               error=f"InvalidInput:{name}"))
    for case, mean, low, name in BAD_MVN:
        gen.frows[typ.name].append(shared.FRow(
            "multivariate_normal", f"{case}/s1/j0", [typ.round(v) for v in (*mean, *low)],
            error=f"InvalidInput:{name}"))
        gen.frows[typ.name][-1].scale = float(len(mean))  # the split point of mean and lower
    ks = shared.set_k(gen)
    found = gen.frows[typ.name]
    head = shared.header(typ, gen, len(found), date)
    head[0] = head[0].replace("gen_fixtures.py", "gen_multivariate_normal.py")
    head[2] = ("# cholesky_lower variant <case>/s1/j<index> selects lower[index] (row-major); args"
               " n;covariance. multivariate_normal variant <case>/s<seed>/j<index> selects"
               " out[index]; args mean;lower. Error rows: case short and badlower give a wrong"
               " length, badout an out of length n + 1")
    lines = ["function\tvariant\targs\terror\to\to_dec\tscale\tk\tx"]
    for r in found:
        if r.function == "cholesky_lower":
            args = f"{int(r.args[0])};" + ",".join(shared.text(p) for p in r.args[1:])
        else:
            # error rows keep len(mean) in scale; value rows have n + n * n arguments
            n = round((math.sqrt(4 * len(r.args) + 1) - 1) / 2)
            cut = int(r.scale) if r.error != "-" else n
            args = ",".join(shared.text(p) for p in r.args[:cut]) + ";" + ",".join(
                shared.text(p) for p in r.args[cut:])
        fields = [r.function, r.variant, args, r.error]
        if r.error != "-":
            lines.append("\t".join([*fields, *["-"] * 5]))
            continue
        assert r.o is not None
        x = shared.text(r.x) if r.x is not None and abs(r.x - float(r.o)) <= 1e-6 * r.scale else "-"
        lines.append("\t".join([*fields, shared.cell(r.o), mpmath.nstr(r.o, 30),
                                shared.text(r.scale), str(ks[typ.name, r.function]), x]))
    name = "multivariate_normal.tsv" if typ.name == "f64" else "multivariate_normal_f32.tsv"
    (OUT / name).write_text("\n".join(head + lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    day = ap.parse_args().date
    _r, _v, _xs, _fs, _worst = shared.tables.table()
    gen_all = shared.Gen(zig=([float(x) for x in _xs], [float(x) for x in _fs]))
    with mpmath.workdps(shared.DPS):
        moment_tests(gen_all)
        base_notes = gen_all.notes.copy()
        OUT.mkdir(exist_ok=True)
        for kind in (m.F64, m.F32):
            gen_all.notes = base_notes.copy()
            gen_all.dropped.clear()
            write(gen_all, kind, day)
