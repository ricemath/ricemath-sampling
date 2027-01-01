"""Generate the Swift wrappers and the function table of the Swift page.

Run `python3 -I tools/gen_swift.py` in the repository root to write the files, or add
`--check` to compare them with the files on disk (standard library only).
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from check_pages import root_functions
from gen_kotlin import camel
from gen_php import Param, parse_param, sections

HEADER = "capi/include/ricemath_sampling.h"
WRAPPER = "swift/Sources/RiceMathSampling/Sampling.swift"
PAGE = "swift/README.md"
NOT_HERE = "swift/not-in-this-package.tsv"
FUNCTIONS_PAGE = "docs/pages/functions.md"
BEGIN = "<!-- swift-functions:begin -->"
END = "<!-- swift-functions:end -->"
PREFIX = "rm_sampling_"
FUNC = re.compile(
    r"^(?:RM_SAMPLING_DEPRECATED\(\"[^\"]*\"\) )?"
    r"(int32_t|const char \*) ?(rm_sampling_\w+)\((.*)\);$",
)
SWIFT_TYPES = {
    "double": "Double",
    "float": "Float",
    "uint64_t": "UInt64",
    "uint32_t": "UInt32",
    "size_t": "Int",
    "int32_t": "Int32",
}
METADATA = {"error_kind", "error_kind_name", "version"}
DOC_NAMES = {"shuffle_u64": "shuffle"}
GENERATED = "// DO NOT EDIT: made by tools/gen_swift.py from capi/include/ricemath_sampling.h."
SKIP_INPUTS = ("rng", "detail", "ctx", "next_u64")


@dataclass
class Func:
    """One C function of the header."""

    cname: str
    params: list[Param]


@dataclass
class Plan:
    """The Swift parts of one wrapper function."""

    sig: list[str] = field(default_factory=list)
    pre: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    post: list[str] = field(default_factory=list)
    returns: str = ""
    result: str = ""
    has_source: bool = False
    float_input: bool = False


def upper_first(text: str) -> str:
    """Return the text with a capital first letter."""
    return text[:1].upper() + text[1:]


def parse_header(text: str) -> list[Func]:
    """Return the functions of the header in order, each one once."""
    funcs: list[Func] = []
    seen: set[str] = set()
    for line in text.splitlines():
        m = FUNC.match(line)
        if not m or m.group(2) in seen:
            continue
        # The number forms of this language come with their own task.
        base = re.sub(r"_(ratio|i64)$", "", m.group(2))
        if (base != m.group(2) and re.search(rf"\b{base}\(", text)
                and ("rm_ratio" in m.group(3) or "int64_t" in m.group(3))):
            continue
        seen.add(m.group(2))
        args = m.group(3)
        params = [] if args == "void" else [parse_param(a.strip()) for a in args.split(",")]
        funcs.append(Func(m.group(2), params))
    return funcs


def base_name(func: Func) -> str:
    """Return the C name without the prefix."""
    return func.cname[len(PREFIX) :]


def not_here(root: Path) -> set[str]:
    """Return the base names that the package lists as not in this package."""
    out: set[str] = set()
    for line in (root / NOT_HERE).read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            out.add(line.split("\t")[0])
    return out


def add_array(plan: Plan, p: Param) -> None:
    """Add the code for a pointer that has a length argument."""
    var = camel(p.name)
    cap = upper_first(var)
    elem = SWIFT_TYPES[p.ctype]
    plan.float_input = plan.float_input or elem == "Float"
    plan.sig.append(f"{var}: [{elem}]" if p.const else f"{var}: inout [{elem}]")
    plan.pre += [
        f"let p{cap} = UnsafeMutablePointer<{elem}>.allocate(capacity: max({var}.count, 1))",
        f"p{cap}.initialize(from: {var}, count: {var}.count)",
        f"defer {{ p{cap}.deallocate() }}",
    ]
    plan.args += [f"p{cap}", f"{var}.count"]
    if not p.const:
        plan.post.append(f"{var} = Array(UnsafeBufferPointer(start: p{cap}, count: {var}.count))")


def add_pointer(plan: Plan, p: Param) -> None:
    """Add the code for a pointer to one value."""
    var = camel(p.name)
    elem = SWIFT_TYPES[p.ctype]
    plan.args.append(f"&{var}")
    if p.name != "out":
        plan.float_input = plan.float_input or elem == "Float"
        plan.sig.append(f"{var}: inout {elem}")
        return
    plan.pre.append(f"var out: {elem} = 0")
    if p.ctype == "int32_t":
        plan.returns, plan.result = "Bool", "out != 0"
    else:
        plan.returns, plan.result = elem, "out"


def add_value(plan: Plan, p: Param) -> None:
    """Add the code for an argument that is passed by value."""
    var = camel(p.name)
    elem = SWIFT_TYPES[p.ctype]
    plan.float_input = plan.float_input or elem == "Float"
    plan.sig.append(f"{var}: {elem}")
    plan.args.append(var)


def build_plan(func: Func) -> Plan:
    """Fill the Swift parts of a function from its C parameters."""
    plan = Plan()
    ps = func.params
    i = 0
    while i < len(ps):
        p = ps[i]
        nxt = ps[i + 1] if i + 1 < len(ps) else None
        step = 1
        if p.ctype == "rm_sampling_next_u64":
            plan.has_source = True
            plan.sig.append("source: RandomSource")
            plan.args += ["next", "context"]
            step = 2
        elif p.name == "detail":
            plan.args.append("detail")
        elif p.pointer and nxt is not None and nxt.name == p.name + "_len":
            add_array(plan, p)
            step = 2
        elif p.pointer:
            add_pointer(plan, p)
        else:
            add_value(plan, p)
        i += step
    return plan


def swift_name(func: Func, plan: Plan) -> str:
    """Return the Swift name: a float form with a float input shares the name."""
    base = base_name(func)
    if base.endswith("_f32"):
        base = base[:-4]
        return camel(base) if plan.float_input else camel(base) + "F32"
    return camel(base)


def render(func: Func) -> list[str]:
    """Return the Swift lines of one wrapper function."""
    plan = build_plan(func)
    name = swift_name(func, plan)
    ret = f" -> {plan.returns}" if plan.returns else ""
    lines = [
        f"    /// Calls `{func.cname}`.",
        f"    public static func {name}({', '.join(plan.sig)}) throws{ret} {{",
    ]
    lines += [f"        {x}" for x in plan.pre]
    call = f"{func.cname}({', '.join(plan.args)})"
    if plan.has_source:
        lines.append("        let failure = run(source: source) { next, context, detail in")
    else:
        lines.append("        let failure = run { detail in")
    lines += [f"            {call}", "        }"]
    lines += [f"        {x}" for x in plan.post]
    lines.append("        if let failure { throw failure }")
    if plan.result:
        lines.append(f"        return {plan.result}")
    lines += ["    }", ""]
    return lines


def wrapped(text: str, skip: set[str]) -> list[Func]:
    """Return the functions that the wrapper calls."""
    return [f for f in parse_header(text) if base_name(f) not in METADATA | skip]


def wrapper(text: str, skip: set[str]) -> str:
    """Return the text of the generated Swift file."""
    lines = [
        GENERATED,
        "",
        "import CRiceMathSampling",
        "",
        "/// The samplers of the C library. A function that has a `Float` input has a `Float` form",
        "/// with the same name; the other `Float` forms end with `F32`.",
        "public enum Sampling {",
    ]
    for f in wrapped(text, skip):
        lines += render(f)
    lines[-1:] = ["}", ""]
    return "\n".join(lines)


def input_names(func: Func) -> list[str]:
    """Return the names of the inputs of a function: no source, length or returned value."""
    names: list[str] = []
    ps = func.params
    for i, p in enumerate(ps):
        nxt = ps[i + 1].name if i + 1 < len(ps) else ""
        returned = p.pointer and p.name == "out" and nxt != "out_len"
        if p.name not in SKIP_INPUTS and not p.name.endswith("_len") and not returned:
            names.append(p.name)
    return names


def table_row(group: list[Func], doc: dict[str, dict[str, str]]) -> str:
    """Return one table line for a function and its float form."""
    names: list[str] = []
    for f in group:
        name = "Sampling." + swift_name(f, build_plan(f))
        if name not in names:
            names.append(name)
    base = base_name(group[0]).removesuffix("_f32")
    info = doc.get(DOC_NAMES.get(base, base), {})
    inputs = re.findall(r"^- `(\w+)` \(([^)]*)\)", info.get("inputs", ""), re.MULTILINE)
    ins = ", ".join(f"`{camel(n)}` ({u})" for n, u in inputs if n not in SKIP_INPUTS)
    if not ins:
        own = input_names(group[0])
        ins = ", ".join(f"`{camel(n)}` (no unit)" for n in own) or "none"
    result = info.get("result") or "a number, or a list that you give and the call fills (no unit)"
    names_text = ", ".join(f"`{n}`" for n in names)
    return f"| {names_text} | {ins} | {result.replace('|', '/')} |"


def groups(funcs: list[Func]) -> list[list[Func]]:
    """Return the functions with their float forms, one list for each table line."""
    by_name = {f.cname: f for f in funcs}
    out: list[list[Func]] = []
    for f in funcs:
        if f.cname.endswith("_f32"):
            continue
        group = [f]
        if f.cname + "_f32" in by_name:
            group.append(by_name[f.cname + "_f32"])
        out.append(group)
    return out


def page_block(text: str, lib: str, root: Path) -> str:
    """Return the generated part of the page: the table and one section for each function."""
    skip = not_here(root)
    doc = sections((root / FUNCTIONS_PAGE).read_text(encoding="utf-8"))
    table = groups(wrapped(text, skip))
    out = [
        "| Swift function (the `Float` form shares the line) | Inputs, with units | Result |",
        "| --- | --- | --- |",
    ]
    out += [table_row(g, doc) for g in table]
    out.append("")
    have: set[str] = set()
    for group in table:
        base = base_name(group[0])
        key = DOC_NAMES.get(base, base)
        have.add(key)
        info = doc.get(key)
        if info and info["plain"]:
            out += [f"### {camel(key)}", "", f"**In plain words:** {info['plain']}", ""]
            if info["inputs"]:
                out += ["**Inputs:**", "", info["inputs"], ""]
    missing = [n for n in root_functions(lib) if n not in have]
    if missing:
        out += ["Not in this language: " + ", ".join(missing), ""]
    return "\n".join(out)


def page(old: str, block: str) -> str:
    """Return the page with the text between the markers replaced."""
    start = old.index(BEGIN) + len(BEGIN)
    stop = old.index(END, start)
    return old[:start] + "\n\n" + block + "\n" + old[stop:]


def outputs(root: Path) -> dict[str, str]:
    """Return the text of each generated file by path."""
    text = (root / HEADER).read_text(encoding="utf-8")
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    old = (root / PAGE).read_text(encoding="utf-8")
    return {
        WRAPPER: wrapper(text, not_here(root)),
        PAGE: page(old, page_block(text, lib, root)) if BEGIN in old else old,
    }


def stale(root: Path, name: str, text: str) -> bool:
    """Return True when the file on disk differs from the generated text."""
    path = root / name
    return not path.exists() or path.read_text(encoding="utf-8") != text


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    root = Path.cwd()
    files = outputs(root)
    if "--check" not in argv:
        for name, text in files.items():
            (root / name).write_text(text, encoding="utf-8")
        return 0
    old = [n for n, t in files.items() if stale(root, n, t)]
    for name in old:
        sys.stderr.write(f"gen_swift: {name} is not up to date; run tools/gen_swift.py\n")
    return 1 if old else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
