"""Generate the PHP FFI declarations, the wrapper class and the function table of the page.

Run `python3 -I tools/gen_php.py` in the repository root to write the files, or add
`--check` to compare them with the files on disk (standard library only).
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from check_pages import root_functions

HEADER = "capi/include/ricemath_sampling.h"
DECLARATIONS = "php/src/declarations.h"
WRAPPER = "php/src/Sampling.php"
PAGE = "php/README.md"
FUNCTIONS_PAGE = "docs/pages/functions.md"
BEGIN = "<!-- php-functions:begin -->"
END = "<!-- php-functions:end -->"
PREFIX = "rm_sampling_"
FUNC = re.compile(
    r"^(?:RM_SAMPLING_DEPRECATED\(\"[^\"]*\"\) )?"
    r"(int32_t|const char \*) ?(rm_sampling_\w+)\((.*)\);$",
)
SCALARS = {
    "double": "float",
    "float": "float",
    "uint64_t": "int",
    "uint32_t": "int",
    "size_t": "int",
    "int32_t": "int",
}
METADATA = {"error_kind", "error_kind_name", "version"}
GENERATED = "// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_sampling.h."


@dataclass
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str
    pointer: bool
    const: bool


@dataclass
class Func:
    """One C function of the header."""

    cname: str
    params: list[Param]
    deprecated: bool = False
    php_params: list[str] = field(default_factory=list)
    body: list[str] = field(default_factory=list)
    copy_back: list[str] = field(default_factory=list)
    returns: str = "void"
    result: str = ""


def camel(snake: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *tail = snake.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in tail)


def php_name(cname: str) -> str:
    """Return the PHP method name of a C function."""
    base = cname[len(PREFIX) :]
    if base.endswith("_f32"):
        return camel(base[:-4]) + "F32"
    return camel(base)


def parse_param(text: str) -> Param:
    """Parse one C parameter."""
    const = text.startswith("const ")
    text = text.removeprefix("const ")
    pointer = "*" in text
    ctype, _, name = text.replace("*", " ").rpartition(" ")
    return Param(ctype.strip(), name.strip(), pointer, const)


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
        funcs.append(Func(m.group(2), params, "DEPRECATED" in line))
    return funcs


def declarations(text: str) -> str:
    """Return the C declarations for FFI::cdef: the types and the functions, each one time."""
    out = [
        "// DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_sampling.h.",
        "typedef uint64_t (*rm_sampling_next_u64)(void *ctx);",
    ]
    struct = re.search(
        r"typedef struct rm_sampling_error_detail \{.*?\} rm_sampling_error_detail;",
        text,
        re.DOTALL,
    )
    out.append(struct.group(0) if struct else "")
    for f in parse_header(text):
        line = next(x for x in text.splitlines() if f" {f.cname}(" in x or f" *{f.cname}(" in x)
        line = re.sub(r"^RM_SAMPLING_DEPRECATED\(\"[^\"]*\"\) ", "", line)
        out.append(line)
    return "\n".join(out) + "\n"


def array_param(f: Func, p: Param, n_name: str) -> None:
    """Add the code for an array argument that has a length argument."""
    var = camel(p.name)
    ctype = p.ctype
    ref = "" if p.const else "&"
    f.php_params.append(f"array {ref}${var}")
    f.body.extend(
        (
            f"$n{var[:1].upper()}{var[1:]} = count(${var});",
            f"$c{var[:1].upper()}{var[1:]} = Library::toC($ffi, '{ctype}', ${var});",
        )
    )
    if not p.const:
        f.copy_back.append(f"${var} = Library::fromC($c{var[:1].upper()}{var[1:]}, ${n_name});")


def scalar_pointer(f: Func, p: Param) -> str:
    """Add the code for a pointer to one value and return its C argument."""
    var = camel(p.name)
    cvar = f"$c{var[:1].upper()}{var[1:]}"
    f.body.append(f"{cvar} = $ffi->new('{p.ctype}');")
    if p.name == "out":
        f.returns = "bool" if p.ctype == "int32_t" else SCALARS[p.ctype]
        f.result = f"{cvar}->cdata" + (" !== 0" if p.ctype == "int32_t" else "")
    else:
        f.php_params.append(f"{SCALARS[p.ctype]} &${var}")
        f.body.append(f"{cvar}->cdata = ${var};")
        f.copy_back.append(f"${var} = {cvar}->cdata;")
    return f"FFI::addr({cvar})"


def build(f: Func) -> None:
    """Fill the PHP parts of a function from its C parameters."""
    args: list[str] = []
    ps = f.params
    i = 0
    while i < len(ps):
        p = ps[i]
        nxt = ps[i + 1] if i + 1 < len(ps) else None
        var = camel(p.name)
        cap = var[:1].upper() + var[1:]
        if p.ctype == "rm_sampling_next_u64":
            f.php_params.append("callable $source")
            f.body.append("$state = new SourceState($source);")
            args += ["$state->callback()", "null"]
            i += 2
            continue
        if p.name == "detail":
            args.append("FFI::addr($detail)")
        elif p.pointer and nxt is not None and nxt.name == p.name + "_len":
            array_param(f, p, "n" + cap)
            args += [f"$c{cap}", f"$n{cap}"]
            i += 1
        elif p.pointer:
            args.append(scalar_pointer(f, p))
        else:
            f.php_params.append(f"{SCALARS[p.ctype]} ${var}")
            args.append(f"${var}")
        i += 1
    f.body.insert(0, "$ffi = Library::ffi();")
    f.body.extend(
        (
            "$detail = $ffi->new('rm_sampling_error_detail');",
            f"$code = $ffi->{f.cname}({', '.join(args)});",
        )
    )


def render(f: Func) -> list[str]:
    """Return the PHP lines of one wrapper method."""
    build(f)
    uses_state = any("$state" in b for b in f.body)
    finish = (
        "Library::finish($code, $detail, $state);"
        if uses_state
        else ("Library::finish($code, $detail, null);")
    )
    lines = ["    /**"]
    lines.append(f"     * Call {f.cname}.")
    if f.deprecated:
        lines.extend(("     *", "     * @deprecated Use the centered form."))
    lines.append("     */")
    sig = f"    public static function {php_name(f.cname)}({', '.join(f.php_params)}): {f.returns}"
    lines += [sig, "    {"]
    lines += [f"        {b}" for b in f.body]
    lines += [f"        {c}" for c in f.copy_back]
    lines.append(f"        {finish}")
    if f.result:
        lines.append(f"        return {f.result};")
    lines += ["    }", ""]
    return lines


def wrapper(text: str) -> str:
    """Return the text of php/src/Sampling.php."""
    lines = [
        "<?php",
        GENERATED,
        "",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\Sampling;",
        "",
        "use FFI;",
        "",
        "/** The samplers of the C library. Each method of a `float` form ends with `F32`. */",
        "final class Sampling",
        "{",
        "    /** Return the version text of the C library. */",
        "    public static function version(): string",
        "    {",
        "        return Library::ffi()->rm_sampling_version();",
        "    }",
        "",
        "    /** Return the error kind number of an error code. */",
        "    public static function errorKind(int $code): int",
        "    {",
        "        return Library::ffi()->rm_sampling_error_kind($code);",
        "    }",
        "",
        "    /** Return the name of the error kind of an error code. */",
        "    public static function errorKindName(int $code): string",
        "    {",
        "        return Library::ffi()->rm_sampling_error_kind_name($code);",
        "    }",
        "",
    ]
    for f in parse_header(text):
        if f.cname[len(PREFIX) :] not in METADATA:
            lines += render(f)
    lines[-1:] = ["}", ""]
    return "\n".join(lines)


def sections(text: str) -> dict[str, dict[str, str]]:
    """Map each function of docs/pages/functions.md to its plain words, inputs and result."""
    out: dict[str, dict[str, str]] = {}
    for block in re.split(r"\n(?=### )", text):
        m = re.match(r"### `?(\w+)`?\n", block)
        if not m:
            continue
        plain = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\n|\Z)", block, re.DOTALL)
        inputs = re.search(r"\*\*Inputs:\*\*\n\n((?:- .*\n?)+)", block)
        result = re.search(r"\*\*Result:\*\*(.*?)(?:\n\n|\Z)", block, re.DOTALL)
        out[m.group(1)] = {
            "plain": " ".join(plain.group(1).split()) if plain else "",
            "inputs": inputs.group(1).rstrip() if inputs else "",
            "result": " ".join(result.group(1).split()) if result else "",
        }
    return out


def table_row(base: str, funcs: list[Func], doc: dict[str, dict[str, str]]) -> str:
    """Return one table line of the page for a function and its float form."""
    f = next(x for x in funcs if x.cname == PREFIX + base)
    names = [php_name(f.cname)]
    if any(x.cname == PREFIX + base + "_f32" for x in funcs):
        names.append(php_name(f.cname) + "F32")
    info = doc.get(base, {})
    inputs = re.findall(r"^- `(\w+)` \(([^)]*)\)", info.get("inputs", ""), re.MULTILINE)
    skip = ("rng", "detail", "ctx", "next_u64")
    ins = ", ".join(f"`{n}` ({u})" for n, u in inputs if n != "rng")
    if not ins:
        own = [p.name for p in f.params if p.name not in skip and not p.name.endswith("_len")]
        ins = ", ".join(f"`{n}` (a number or a list, no unit)" for n in own) or "none"
    result = info.get("result") or "a number, or a list that you give filled in place (no unit)"
    names_text = ", ".join(f"`{n}`" for n in names)
    return f"| {names_text} | {ins} | {result.replace('|', '/')} |"


def page_block(text: str, lib: str, fn_text: str) -> str:
    """Return the generated part of the page: the table and one section for each function."""
    funcs = parse_header(text)
    doc = sections(fn_text)
    bases = [
        f.cname[len(PREFIX) :]
        for f in funcs
        if not f.cname.endswith("_f32") and f.cname[len(PREFIX) :] not in METADATA
    ]
    out = [
        "| PHP method (the `float` form ends with `F32`) | Inputs, with units | Result |",
        "| --- | --- | --- |",
    ]
    out += [table_row(b, funcs, doc) for b in bases]
    out.append("")
    for base in bases:
        info = doc.get(base)
        if info and info["plain"]:
            title = f"### {php_name(PREFIX + base)}"
            out += [title, "", f"**In plain words:** {info['plain']}", ""]
            if info["inputs"]:
                out += ["**Inputs:**", "", info["inputs"], ""]
    have = set(bases)
    missing = [n for n in root_functions(lib) if n not in have]
    if missing:
        out += ["Not in this language: " + ", ".join(missing), ""]
    return "\n".join(out)


def page(old: str, block: str) -> str:
    """Return the page with the text between the markers replaced."""
    head, _, rest = old.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return f"{head}{BEGIN}\n\n{block}\n{END}{tail}"


def outputs(root: Path) -> dict[str, str]:
    """Return the text of each generated file by path."""
    text = (root / HEADER).read_text(encoding="utf-8")
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    fn_text = (root / FUNCTIONS_PAGE).read_text(encoding="utf-8")
    old = (root / PAGE).read_text(encoding="utf-8")
    return {
        DECLARATIONS: declarations(text),
        WRAPPER: wrapper(text),
        PAGE: page(old, page_block(text, lib, fn_text)) if BEGIN in old else old,
    }


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    root = Path.cwd()
    bad = 0
    for name, text in outputs(root).items():
        path = root / name
        if "--check" in argv:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                sys.stderr.write(f"gen_php: {name} is not up to date; run tools/gen_php.py\n")
                bad = 1
        else:
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
