"""Generate the MEX gateway table and the MATLAB wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list | --list-skipped]
Without a flag the files of matlab/generated/ are written. Standard library only.
"""

import difflib
import re
import sys
from pathlib import Path
from typing import TypedDict

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_sampling.h"
OUT = ROOT / "matlab" / "generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
PROTO = re.compile(r"^int32_t rm_sampling_(\w+)\((.*)\);$")
SCALAR = {"double": "r", "float": "r", "uint64_t": "u", "size_t": "u", "uint32_t": "u"}
OUT_KIND = {"double": "r", "float": "r", "int32_t": "i", "uint64_t": "u"}
CAST = {
    "double": "",
    "float": "(float)",
    "uint64_t": "(uint64_t)",
    "size_t": "(size_t)",
    "uint32_t": "(uint32_t)",
}


# Inputs name:type (T is the selected float); outputs name:length expression.
SLICES = {
    "shuffle_u64": ("items:u", "items", {}),
    "alias_build": (
        "weights:u",
        "threshold alias out",
        {"threshold": "weights", "alias": "weights", "work": "weights"},
    ),
    "alias_sample": ("threshold:u alias:j total:u", "out", {}),
    "alias_weights_from_float": ("weights:T", "scaled out", {"scaled": "weights"}),
    "alias_build_float": (
        "weights:T",
        "scaled threshold alias out",
        {"scaled": "weights", "threshold": "weights", "alias": "weights", "work": "weights"},
    ),
    "cholesky_lower": ("covariance:T n:z", "lower", {"lower": "covariance"}),
    "multivariate_normal": ("mean:T lower:T", "out", {"out": "mean"}),
    "unit_sphere": ("count:z", "out", {"out": "count"}),
    "unit_ball": ("count:z", "out", {"out": "count"}),
    "dirichlet": ("alpha:T", "out", {"out": "alpha"}),
    "multinomial": ("n:u weights:T", "out", {"out": "weights"}),
    "stratified": ("count:z", "out", {"out": "count"}),
    "latin_hypercube": ("n:z d:z", "out", {"out": "rmx_product(n, d)", "perm": "n"}),
    "latin_hypercube_centred": ("n:z d:z", "out", {"out": "rmx_product(n, d)", "perm": "n"}),
    "jittered_grid": ("k:j d:z", "out", {"out": "rmx_grid(k, d)"}),
    "choose_sorted": ("n:u count:z", "out", {"out": "count"}),
    "reservoir_offer": ("items:u seen:u item:u", "items seen", {}),
    "weighted_reservoir_offer": ("items:u keys:T len:z item:u weight:T", "items keys len", {}),
    "reservoir_skip_next": ("k:u w:T", "out slot w", {}),
}
TYPES = {
    "double": "mxDOUBLE_CLASS",
    "float": "mxSINGLE_CLASS",
    "uint64_t": "mxUINT64_CLASS",
    "uint32_t": "mxUINT32_CLASS",
    "size_t": "RMX_SIZE_CLASS",
}


def slice_arguments(
    params: list[str], parsed: list, buffers: list[str], lines: list[str]
) -> list[str]:
    """Render C arguments, allocating scalar pointer outputs as needed."""
    call = []
    for p, m in zip(params, parsed, strict=True):
        typ, name = m[1], m[2]
        if name == "next_u64":
            call.append("rmx_next")
        elif name == "ctx":
            call.append("src")
        elif name == "detail":
            call.append("dt")
        elif name.endswith("_len"):
            call.append(f"mxGetNumberOfElements(v_{name[:-4]})")
        elif "*" in p:
            if name not in buffers:
                lines.append(f"    mxArray *v_{name} = rmx_buffer(1, {TYPES[typ]});")
                buffers.append(name)
            call.append(f"({typ} *)mxGetData(v_{name})")
        else:
            call.append(name)
    return call


def slice_files() -> dict[Path, str]:
    """Generate vector adapters from the pointer and length pairs in the header."""
    lines, rows, files = [], [], {}
    for line in HEADER.read_text().splitlines():
        match = PROTO.match(line)
        if not match or match[1].removesuffix("_f32") not in SLICES:
            continue
        cname, base = match[1], match[1].removesuffix("_f32")
        inputs, outputs, lengths = SLICES[base]
        ins, outs = [v.split(":")[0] for v in inputs.split()], outputs.split()
        params = [p.strip() for p in match[2].split(",")]
        parsed = [re.fullmatch(r"(?:const )?(\w+)\s+\*?\s*(\w+)", p) for p in params]
        types = {m[2]: m[1] for m in parsed if m}
        pointers = {m[2] for p, m in zip(params, parsed, strict=True) if m and "*" in p}
        fn = "rmx_slice_" + cname
        lines += [
            (
                f"static int32_t {fn}(const mxArray **a, mxArray **b, "
                "rmx_words *src, rm_sampling_error_detail *dt)"
            ),
            "{",
            "    (void)src;",
        ]
        call, buffers = [], []
        for i, name in enumerate(ins):
            typ = types.get(name, "size_t")
            vector = name + "_len" in types
            lines.append(
                f"    mxArray *v_{name} = rmx_copy(a[{i}], {TYPES[typ]}, {0 if vector else 1});"
            )
            buffers.append(name)
            if name not in pointers:
                lines.append(f"    const {typ} {name} = *({typ} *)mxGetData(v_{name});")
        for name, expr in lengths.items():
            size = f"mxGetNumberOfElements(v_{expr})" if expr in pointers else expr
            typ = types[name]
            lines.append(f"    mxArray *v_{name} = rmx_buffer({size}, {TYPES[typ]});")
            buffers.append(name)
        call = slice_arguments(params, parsed, buffers, lines)
        lines.append(f"    const int32_t status = rm_sampling_{cname}({', '.join(call)});")
        for i, name in enumerate(outs):
            lines.append(f"    b[{i}] = v_{name};")
        lines += [f"    mxDestroyArray(v_{name});" for name in buffers if name not in outs]
        lines += ["    return status;", "}"]
        rows.append(f'    {{"{cname}", {fn}, {len(ins)}, {len(outs)}}}')
        if cname != base:
            continue
        public = "shuffle" if base == "shuffle_u64" else base
        words = "next_u64" in types
        args = ins + (["words"] if words else [])
        call_args = ", ".join([f"'{base}'", "words" if words else "zeros(0, 1, 'uint64')", *ins])
        files[OUT / "+ricemath" / "+sampling" / (public + ".m")] = "\n".join(
            [
                f"function [{', '.join(outs)}] = {public}({', '.join(args)})",
                f"% {public.upper()}  C slice operation; vectors use zero-based C order.",
                f"%   Inputs: {inputs}; T real single/double, u uint64, j uint32, z size.",
                "%   words: uint64 random words in draw order; units: pure numbers.",
                f"%   Outputs: {outputs}; buffers are column vectors; T follows input precision.",
                "%   Buffer lengths: " + str(lengths),
                "%   Errors: ricemath:sampling:<C kind>; words when the source ends.",
                "%   " + COPYRIGHT,
                f"  [{', '.join(outs)}] = ricemath_sampling_call({call_args});",
                "end",
                "",
            ]
        )
    lines += ["static const rmx_slice_entry rmx_slices[] = {", ",\n".join(rows), "};", ""]
    files[OUT / "ricemath_sampling_mex_slices.h"] = "\n".join(lines)
    return files


class Entry(TypedDict):
    """One scalar C signature and its invocation order."""

    c: str
    params: list[tuple[str, str]]
    out: tuple[str, str] | None
    words: bool
    order: list[str]


def parse() -> tuple[dict[str, dict[str, Entry]], list[str]]:
    """Return (bound, skipped): bound maps a Rust name to its f64 and f32 exports."""
    bound: dict[str, dict[str, Entry]] = {}
    skipped: list[str] = []
    for line in HEADER.read_text().splitlines():
        m = PROTO.match(line)
        if not m or m.group(1) == "error_kind":
            continue
        name, params = m.group(1), [p.strip() for p in m.group(2).split(",")]
        entry: Entry = {"c": name, "params": [], "out": None, "words": False, "order": []}
        ok = True
        for p in params:
            pm = re.match(r"^(?:const )?([\w ]+?) ?(\*?) ?(\w+)$", p.replace("*", " * "))
            typ, star, pname = pm.group(1).strip(), pm.group(2), pm.group(3)
            if p.startswith("rm_sampling_next_u64"):
                entry["words"] = True
                entry["order"].append("nx, ctx")
            elif pname in ("ctx", "detail"):
                continue
            elif star and pname == "out" and typ in OUT_KIND and entry["out"] is None:
                entry["out"] = (typ, OUT_KIND[typ])
                entry["order"].append(f"({typ} *)out")
            elif not star and typ in SCALAR and not pname.endswith("_len"):
                entry["order"].append(CAST[typ] + f"a[{len(entry['params'])}]")
                entry["params"].append((typ, pname))
            else:
                ok = False
        base = name.removesuffix("_f32")
        if not ok or entry["out"] is None:
            skipped.append(base)
            continue
        slot = bound.setdefault(base, {})
        slot["f32" if name.endswith("_f32") else "f64"] = entry
    skipped = sorted(set(skipped) - set(bound))
    return {k: v for k, v in sorted(bound.items()) if "f64" in v}, skipped


def c_call(entry: Entry) -> str:
    """Render the C call with its error detail argument."""
    return "rm_sampling_{}({})".format(entry["c"], ", ".join(entry["order"] + ["dt"]))


def table(bound: dict[str, dict[str, Entry]]) -> str:
    """Render the dispatch adapters and table."""
    lines = ["/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */"]
    rows = []
    for name, slot in bound.items():
        names = {}
        for prec, entry in sorted(slot.items()):
            fn = "rmx_" + entry["c"]
            names[prec] = fn
            lines += [
                f"static int32_t {fn}(const double *a, rm_sampling_next_u64 nx, void *ctx,",
                "    void *out, rm_sampling_error_detail *dt)",
                "{",
                "    (void)a;",
                "    (void)nx;",
                "    (void)ctx;",
                f"    return {c_call(entry)};",
                "}",
            ]
        f64 = slot["f64"]
        kinds = "".join(SCALAR[t] for t, _ in f64["params"])
        rows.append(
            f'    {{"{name}", "{kinds}", {names["f64"]}, {names.get("f32", "NULL")}, '
            f"{len(kinds)}, '{f64['out'][1]}'}}"
        )
    lines += [
        "static const rmx_entry rmx_table[] = {",
        ",\n".join(rows),
        "};",
        f"#define RMX_COUNT {len(rows)}",
        "",
    ]
    return "\n".join(lines)


def wrapper(name: str, slot: dict[str, Entry]) -> str:
    """Render one namespace wrapper and its help."""
    e = slot["f64"]
    names = [p for _, p in e["params"]] + (["words"] if e["words"] else [])
    help_lines = [
        f"% {name.upper()}  Sample or evaluate {name} through the C library.",
        "%   OUT = ricemath.sampling.{}({})".format(name, ", ".join(names)),
        "%%   Inputs (real arrays, scalar or one common size; units: none, pure numbers):",
    ]
    help_lines += [
        f"%     {p}  numeric, double or single; the C argument of that name" for _, p in e["params"]
    ]
    if e["words"]:
        help_lines.append("%     words  uint64 vector, the words of the random source, in order")
    help_lines += [
        "%   Output: array of the input size; single when an input is single.",
        "%   Errors: ricemath:sampling:<kind name> with the detail text of the C library;",
        "%     ricemath:sampling:words when the words end before the call is done.",
        "%   " + COPYRIGHT,
    ]
    call = ", ".join(
        [f"'{name}'", "words" if e["words"] else "zeros(0, 1, 'uint64')"]
        + [p for _, p in e["params"]]
    )
    return "\n".join(
        [
            "function out = {}({})".format(name, ", ".join(names)),
            *help_lines,
            f"  out = ricemath_sampling_call({call});",
            "end",
            "",
        ]
    )


VERSION = "\n".join(
    [
        "function text = version()",
        "% VERSION  Version text of the C library.",
        "%   TEXT = ricemath.sampling.version()",
        "%   Output: char row vector.",
        "%   Errors: none.",
        "%   " + COPYRIGHT,
        "  text = ricemath_sampling_mex('version');",
        "end",
        "",
    ]
)


def render() -> dict[Path, str]:
    """Return the complete generated file contents."""
    bound, _ = parse()
    files = {
        OUT / "ricemath_sampling_mex_table.h": table(bound),
        OUT / "miss_hit.cfg": "enable: false\n",
        OUT / "+ricemath" / "+sampling" / "version.m": VERSION,
    }
    for name, slot in bound.items():
        files[OUT / "+ricemath" / "+sampling" / (name + ".m")] = wrapper(name, slot)
    files.update(slice_files())
    return files


def check(files: dict[Path, str]) -> int:
    """Compare expected files and report changed or stale output."""
    bad = False
    for path, text in files.items():
        have = path.read_text() if path.exists() else ""
        if have != text:
            bad = True
            sys.stdout.writelines(
                difflib.unified_diff(
                    have.splitlines(keepends=True),
                    text.splitlines(keepends=True),
                    str(path),
                    "generated",
                )
            )
    for path in OUT.rglob("*"):
        if path.is_file() and path not in files:
            bad = True
            print(f"stale file: {path}")
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """List, validate or generate the bindings."""
    bound, skipped = parse()
    if "--list" in argv:
        print(
            "\n".join(sorted(set(bound) | {"shuffle" if n == "shuffle_u64" else n for n in SLICES}))
        )
    elif "--list-skipped" in argv:
        sys.stdout.write("".join(n + "\n" for n in skipped if n not in SLICES))
    elif "--check" in argv:
        return check(render())
    else:
        files = render()
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        for path in OUT.rglob("*.m"):  # a wrapper of a function that is no longer bound
            if path not in files:
                path.unlink()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
