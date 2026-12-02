"""Generate sphere and ball replay data: mpmath route O and scipy route X."""
from __future__ import annotations

import argparse
import importlib
import pathlib
import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from gen_fixtures import Gen
    from methods import Num, Sampler, Typ

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
m = importlib.import_module("methods")
shared = importlib.import_module("gen_fixtures")
mp = shared.mpmath
stats = shared.stats
DIMS = (1, 2, 3, 4, 10, 64)


def sample(s: Sampler, d: int, *, ball: bool) -> list[Num]:
    """Normalize normals with a compensated squared norm, then optionally scale."""
    a = s.a
    for _ in range(m.ROUND_LIMIT):
        z = [s.standard_normal()[0] for _ in range(d)]
        total = correction = a.c(0.0)
        for v in z:
            y = v * v - correction
            t = total + y
            correction = (t - total) - y
            total = t
        r = a.fn("sqrt", total)
        if r > 0:
            out = [v / r for v in z]
            if ball:
                radius = a.fn("exp", a.fn("ln", s.open()) / a.c(float(d)))
                out = [v * radius for v in out]
            return out
    raise m.RejectedError


def distribution(gen: Gen) -> None:
    """Check 4000 float64 mirror samples per dimension and sampler with scipy."""
    for d in DIMS:
        for ball in (False, True):
            s = gen.sampler("f64", m.F64, 123)
            values = [sample(s, d, ball=ball) for _ in range(4000)]
            if ball:
                data = [sum(v * v for v in z) ** (d / 2) for z in values]
                p = stats.kstest(data, "uniform").pvalue
            elif d >= 2:
                p = stats.kstest([(z[0] + 1) / 2 for z in values],
                                 stats.beta((d - 1) / 2, (d - 1) / 2).cdf).pvalue
            else:
                continue
            assert p > 0.001, (d, ball, p)
            gen.notes.append(f"route X {'ball' if ball else 'sphere'} d={d} KS p={p:.8g}")


def write(gen: Gen, typ: Typ, date: str) -> None:
    """Write every component, with a bound measured from the independent float mirror."""
    rows = []
    for ball, fn in ((False, "unit_sphere"), (True, "unit_ball")):
        for d in DIMS:
            for seed in (1, 2, 3, 5, 8, 13):
                exact = gen.sampler("mp", typ, seed)
                mirror = gen.sampler(typ.name, typ, seed)
                o, f = sample(exact, d, ball=ball), sample(mirror, d, ball=ball)
                assert exact.rng.count == mirror.rng.count
                assert [v for v, _ in exact.decisions] == [v for v, _ in mirror.decisions]
                assert all(margin >= shared.MARGIN[typ.name] for _, margin in exact.decisions)
                for j, (value, approx) in enumerate(zip(o, f, strict=True)):
                    error = float(abs(mp.mpf(float(approx)) - value)) / typ.eps
                    k = shared.pow2_at_least(4 * error)
                    rows.append("\t".join([fn, f"d{d}/s{seed}/j{j}", str(d), "-",
                                           shared.cell(value), mp.nstr(value, 30), "1", str(k),
                                           repr(float(approx))]))
        rows.append("\t".join([fn, "empty/s1/j0", "0", "InvalidInput:out", *["-"] * 5]))
    rows.append("\t".join(["unit_sphere", "zero/s1/j0", "2", "NoConvergence", *["-"] * 5]))
    head = shared.header(typ, gen, len(rows), date)
    head[0] = head[0].replace("gen_fixtures.py", "gen_sphere.py")
    head.extend(["# sphere scale = 1; bound k eps per component; /j selects component of one call",
                 "# x is the float mirror; scipy KS checks above validate its distribution",
                 "function\tvariant\targs\terror\to\to_dec\tscale\tk\tx"])
    suffix = "_f32" if typ.name == "f32" else ""
    (HERE.parents[1] / "tests" / "data" / f"sphere{suffix}.tsv").write_text(
        "\n".join(head + rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    day = parser.parse_args().date
    with mp.workdps(60):
        _, _, xs, fs, _ = shared.tables.table()
        gen = shared.Gen(zig=([float(x) for x in xs], [float(x) for x in fs]))
        distribution(gen)
        for typ in (m.F64, m.F32):
            write(gen, typ, day)
