"""Generate Algorithm L replays and verify uniform inclusion with scipy."""
from __future__ import annotations

import argparse
import importlib
import pathlib
import struct
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
m = importlib.import_module("methods")
mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")
stats = importlib.import_module("scipy.stats")


def bits(value: float) -> int:
    """Encode a float as binary64 bits."""
    return struct.unpack("!Q", struct.pack("!d", value))[0]


def replay(k: int, seed: int, kind: str) -> list[tuple[int, int, float, int]]:
    """Replay eight updates with high precision or the specified float mirror."""
    typ = m.F32 if kind in ("f32", "mp32") else m.F64
    source = m.SplitMix64(seed)
    sampler = m.Sampler(m.Arith("mp" if kind == "mp32" else kind), typ, source)
    a = sampler.a
    w = a.fn("exp", a.fn("ln", sampler.fine()) / a.c(k))
    rows = [(0, 0, float(w), source.count)]
    for _ in range(8):
        skip = int(mp.floor(a.fn("ln", sampler.fine()) / a.fn("ln_1p", -w)))
        slot = m.below(k, source)
        w = w * a.fn("exp", a.fn("ln", sampler.fine()) / a.c(k))
        rows.append((skip, slot, float(w), source.count))
    return rows


def check_law() -> float:
    """Route X: 20000 streams, N=50, k=5; compare inclusion counts."""
    counts = np.zeros(50, dtype=int)
    sampler = m.Sampler(m.Arith("f64"), m.F64, m.SplitMix64(89))
    for _ in range(20000):
        items = list(range(5))
        w = np.exp(np.log(sampler.fine()) / 5)
        index = 5
        while True:
            index += int(np.floor(np.log(sampler.fine()) / np.log1p(-w)))
            slot = m.below(5, sampler.rng)
            w *= np.exp(np.log(sampler.fine()) / 5)
            if index >= 50:
                break
            items[slot] = index
            index += 1
        counts[items] += 1
    p = float(stats.chisquare(counts, np.full(50, 2000)).pvalue)
    assert p > 0.001, p
    return p


def main() -> None:
    """Write generated rows only after floor agreement and the law check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rows = []
    for kind in ("f64", "f32"):
        for k in (1, 2, 5, 100):
            seed, accepted = 0, 0
            while accepted < 6:
                seed += 1
                oracle = replay(k, seed, "mp" if kind == "f64" else "mp32")
                mirror = replay(k, seed, kind)
                if any(o[:2] != x[:2] or o[3] != x[3] for o, x in zip(oracle, mirror, strict=True)):
                    continue
                accepted += 1
                for step, (skip, slot, w, count) in enumerate(oracle):
                    source = m.SplitMix64(seed)
                    for _ in range(count):
                        source.next()
                    fn = "reservoir_skip_next" if step else "reservoir_skip_start"
                    rows.append(f"{fn}\t{kind}/s{seed}/i{step}\t{k}\t-\t{skip}\t{slot}"
                                f"\t{bits(w)}\t32\t{source.next()}")
    for fn, k, w, error in (("start", 0, "0.5", "k"), ("next", 0, "NaN", "k"),
                            ("next", 1, "0", "w"), ("next", 1, "1", "w"),
                            ("next", 1, "NaN", "w"), ("next", 1, "inf", "w")):
        rows.append(f"reservoir_skip_{fn}\terror/s1/i0\t{k},{w}\t{error}\t0\t0\t0\t0\t0")
    header = [f"# gen_reservoir_skip.py v1; date {date}; Python {sys.version.split()[0]}",
              f"# mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}",
              "# O: 60 digits; drop differing float floors; bound = row k * eps * abs(W).",
              f"# X p={check_law()}; scipy chisquare, N=50, k=5, 20000 streams; p > 0.001.",
              "# function\tvariant\targs\terror\tskip\tslot\tW_f64_bits\tk\tnext_word"]
    (HERE.parent.parent / "tests/data/reservoir_skip.tsv").write_text(
        "\n".join(header + rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
