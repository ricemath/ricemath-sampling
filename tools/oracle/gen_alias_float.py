"""Generate exact float-weight alias fixtures without using the Rust implementation."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import methods

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
OUT = ROOT / "tests" / "data" / "alias_float.tsv"
VERSION = "1.0"


def scaled(values: list[float]) -> tuple[list[int], int]:
    """Scale binary floats by exact integer significand/exponent arithmetic."""
    parts = []
    exponents = []
    for value in values:
        num, den = value.as_integer_ratio()
        denominator_power = den.bit_length() - 1
        trailing = (abs(num) & -abs(num)).bit_length() - 1 if num else 0
        parts.append((num >> trailing, den))
        exponents.append(trailing - denominator_power)
    shift = -2200
    while True:
        current = [
            num << (shift + exp) if shift + exp >= 0 else num >> -(shift + exp)
            for (num, _), exp in zip(parts, exponents, strict=True)
        ]
        if sum(current) >= 1 << 64:
            shift -= 1
            break
        shift += 1
    out = []
    lost = 0
    for (num, _), exp in zip(parts, exponents, strict=True):
        power = shift + exp
        if power >= 0:
            out.append(num << power)
        else:
            out.append(num >> -power)
            lost += int((num & ((1 << -power) - 1)) != 0)
    return out, lost


def build(weights: list[int]) -> tuple[list[int], list[int], int]:
    """Build table with exact integer mass transfer."""
    n = len(weights)
    total = sum(weights)
    threshold = [0] * n
    alias = [0] * n
    work = [0] * n
    ns = nl = 0
    for i, weight in enumerate(weights):
        if weight * n < total:
            work[ns] = i
            threshold[i] = weight * n
            ns += 1
        else:
            work[n - 1 - nl] = i
            nl += 1
    current = None
    while ns and nl:
        ns -= 1
        low = work[ns]
        high = work[n - nl]
        if current is None:
            current = weights[high] * n
        alias[low] = high
        current -= total - threshold[low]
        if current < total:
            threshold[high] = current
            nl -= 1
            work[ns] = high
            ns += 1
            current = None
    for i in range(nl):
        high = work[n - 1 - i]
        threshold[high] = total
        alias[high] = high
    for i in range(ns):
        high = work[i]
        threshold[high] = total
        alias[high] = high
    return threshold, alias, total


def main() -> None:
    """Write fixture rows for f32 and f64 cases."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    cases = [
        [1.0], [0.5, 0.25, 0.25], [0.1, 0.2, 0.7], [1e-300, 1.0], [1e300] * 3,
        [0.0, 3.5, 0.0], [1.0 / k for k in range(1, 1001)], [math.ulp(0.0), 1.0],
        [1.0, 2.0**-53, 3.0], [-1.0], [math.inf], [0.0, 0.0], [],
    ]
    header = (
        f"# generator: tools/oracle/gen_alias_float.py {VERSION}; "
        f"python {platform.python_version()}; date {args.date}"
    )
    rows = [header,
            "# exact rule: largest integer shift s for which sum floor(sig_i * 2^(exp_i+s)) < 2^64",
            "# function\ttype\tweights\terror\to", "function\ttype\tweights\terror\to"]
    for typ in ("f64", "f32"):
        for source_values in cases:
            values = source_values
            if typ == "f32":
                struct = __import__("struct")
                values = [
                    float(struct.unpack("!f", struct.pack("!f", value))[0])
                    if abs(value) <= 3.4028234663852886e38
                    else math.inf
                    for value in source_values
                ]
            error = "-"
            if not values or any(not math.isfinite(x) or x < 0 for x in values) or not any(values):
                error = "InvalidInput:weights"
                weights_out = "-"
                build_out = "-"
            else:
                ints, lost = scaled(values)
                total, threshold, alias = methods.alias_build(ints.copy())
                methods.alias_sample(threshold, alias, total, methods.SplitMix64(17))
                weights_out = ",".join(map(str, [lost, *ints]))
                build_out = ",".join(map(str, [total, *threshold, *alias]))
            weights = ",".join(map(repr, values)) or "-"
            rows.extend((
                f"alias_weights_from_float\t{typ}\t{weights}\t{error}\t{weights_out}",
                f"alias_build_float\t{typ}\t{weights}\t{error}\t{build_out}",
            ))
    OUT.write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
