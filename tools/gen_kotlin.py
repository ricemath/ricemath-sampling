"""Write the Kotlin wrapper files and the function table of kotlin/README.md.

Standard library only. Run `python3 -I tools/gen_kotlin.py` to write the files, or add
`--check` to fail when a written file differs from what this tool makes.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

sys.path.insert(0, str(Path(__file__).resolve().parent))

from check_pages import root_functions

PKG = "com.ricemath.sampling.kotlin"
KDIR = "kotlin/src/main/kotlin/com/ricemath/sampling/kotlin"
JAVA = "java/src/main/java/com/ricemath/sampling/Sampling.java"
HEADER = "capi/include/ricemath_sampling.h"
PAGE = "kotlin/README.md"
TSV = "kotlin/not-in-this-package.tsv"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = (
    "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
    "// Run python3 -I tools/gen_kotlin.py to write it again.\n"
)
TYPES = {
    "double": "Double", "float": "Float", "long": "Long", "int": "Int",
    "boolean": "Boolean", "void": "Unit", "String": "String",
    "double[]": "DoubleArray", "float[]": "FloatArray", "long[]": "LongArray",
    "int[]": "IntArray", "RandomSource": "RandomSource", "ReservoirSkip": "ReservoirSkip",
}
KEYWORDS = {
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in",
    "interface", "is", "null", "object", "package", "return", "super", "this", "throw",
    "true", "try", "typealias", "typeof", "val", "var", "when", "while",
}
DEFAULTS = {
    "mean": "0.0", "location": "0.0", "scale": "1.0",
    "standardDeviation": "1.0", "stdDev": "1.0",
}
REASONS = {
    "error_kind": "Kotlin gives the error kind as ErrorKind and never gives a status code.",
    "error_kind_name": "Kotlin gives the name of the error kind with ErrorKind.name.",
    "latin_hypercube_centred": "This is a deprecated spelling of latinHypercubeCentered.",
}
INTRO = (
    "All functions are in `com.ricemath.sampling.kotlin.Sampling`. The `Float` form and "
    "the `Double` form of a function share a line. Each function also takes the "
    "random source `source`, the last argument, and throws `SamplingException` "
    "when the library rejects the input."
)
DEFAULT_REASON = "The Java package has no method for this function."
SIG = re.compile(
    r"/\*\*((?:(?!\*/).)*)\*/\s*public static (\S+) (\w+)\(([^)]*)\)", re.DOTALL
)


class Param(NamedTuple):
    """One parameter of a Kotlin function."""

    name: str
    jtype: str
    doc: str


class Method(NamedTuple):
    """One public static method of the Java class."""

    name: str
    ret: str
    params: tuple[Param, ...]
    cname: str
    ret_doc: str


class Section(NamedTuple):
    """The text of one function in docs/pages/functions.md."""

    snake: str
    plain: str
    inputs: str
    result: str


def camel(snake: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *rest = snake.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in rest)


def norm(name: str) -> str:
    """Fold case and drop underscores."""
    return name.lower().replace("_", "")


def ws(text: str) -> str:
    """Collapse white space."""
    return " ".join(text.split())


def parse_params(args: str, doc: str) -> tuple[Param, ...]:
    """Read the parameter list of a method with the text of its @param tags."""
    docs = dict(re.findall(r"@param (\w+) ([^@]*?)(?=\n\s*\*\s*@|\n\s*\*\s*$|$)", doc))
    pairs = [a.strip().rsplit(" ", 1) for a in args.split(",") if a.strip()]
    return tuple(Param(n, t, ws(re.sub(r"\n\s*\*", " ", docs.get(n, "")))) for t, n in pairs)


def parse_java(text: str) -> list[Method]:
    """Return the public static methods of the Java class, in file order."""
    out = []
    for m in SIG.finditer(text):
        doc, ret, name, args = m.groups()
        cname = re.search(r"\{@code (rm_sampling_\w+)\}", doc)
        rdoc = re.search(r"@return ([^\n]*)", doc)
        out.append(
            Method(
                name, ret, parse_params(args, doc),
                cname.group(1) if cname else "",
                rdoc.group(1).strip() if rdoc else "",
            )
        )
    return out


def default_for(param: Param) -> str:
    """Return the default value text of a double parameter, or an empty text."""
    return DEFAULTS.get(param.name, "") if param.jtype == "double" else ""


def ident(name: str) -> str:
    """Return a name that Kotlin accepts as an identifier."""
    return f"`{name}`" if name in KEYWORDS else name


def signature(method: Method) -> str:
    """Return the Kotlin declaration of a method, without a body."""
    parts = []
    for p in method.params:
        default = default_for(p)
        tail = f" = {default}" if default else ""
        parts.append(f"{ident(p.name)}: {TYPES[p.jtype]}{tail}")
    ret = TYPES[method.ret]
    suffix = "" if ret == "Unit" else f": {ret}"
    return f"fun {method.name}({', '.join(parts)}){suffix}"


def clean_md(text: str) -> str:
    """Remove the links of a Markdown text."""
    return re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text).replace("`", "")


def parse_functions(text: str) -> dict[str, Section]:
    """Map each normalised ### name of docs/pages/functions.md to its text."""
    out: dict[str, Section] = {}
    for block in re.split(r"\n(?=#{1,6} )", text):
        head = block.partition("\n")[0]
        if not head.startswith("### "):
            continue
        snake = re.sub(r"[`()]", "", head[4:]).split()[0]
        plain = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\n|\Z)", block, re.DOTALL)
        res = re.search(r"\*\*Result:\*\* ([^\n]*)", block)
        ins = re.search(r"\*\*Inputs:\*\*\n\n(.*?)(?:\n\n|\Z)", block, re.DOTALL)
        out[norm(snake)] = Section(
            snake,
            ws(plain.group(1)) if plain else "",
            input_cells(ins.group(1)) if ins else "",
            first_sentence(res.group(1)) if res else "",
        )
    return out


def first_sentence(text: str) -> str:
    """Return the first sentence of a text."""
    return clean_md(text.split(". ", maxsplit=1)[0].rstrip(".")) + "."


def input_cells(bullets: str) -> str:
    """Return the inputs of a section as text with units, without the random source."""
    cells = []
    for line in bullets.splitlines():
        m = re.match(r"- `(\w+)`(?: \(([^)]*)\))?", line)
        if m and m.group(1) != "rng":
            unit = f" ({m.group(2)})" if m.group(2) else ""
            cells.append(f"`{camel(m.group(1))}`{unit}")
    return "; ".join(cells)


def section_key(name: str, sections: dict[str, Section]) -> str:
    """Return the key of the section of a Kotlin function, or its folded name."""
    base = norm(name)
    for cut in ("", "f32", "u64"):
        key = base[: len(base) - len(cut)] if cut and base.endswith(cut) else base
        if key in sections:
            return key
    return base.removesuffix("f32")


def kdoc(method: Method, summary: str, indent: str) -> str:
    """Return the KDoc comment of a wrapper."""
    lines = [summary or "Calls the C function of the library.", ""]
    if method.cname:
        lines += [f"The C function is `{method.cname}`.", ""]
    lines += [f"@param {p.name} {p.doc}" for p in method.params]
    if method.ret != "void":
        lines.append(f"@return {method.ret_doc or 'the result'}")
    lines.append("@throws SamplingException when the library rejects the input")
    body = "\n".join(f"{indent} * {x}".rstrip() for x in lines)
    return f"{indent}/**\n{body}\n{indent} */"


def call_args(method: Method) -> str:
    """Return the argument list of the call to the Java method."""
    return ", ".join(ident(p.name) for p in method.params)


def wrapper(method: Method, sections: dict[str, Section]) -> str:
    """Return the Kotlin text of one wrapper function."""
    sec = sections.get(section_key(method.name, sections))
    summary = clean_md(sec.plain) if sec else ""
    call = f"JavaSampling.{method.name}({call_args(method)})"
    if method.ret == "ReservoirSkip":
        call += ".let { ReservoirSkip(it.out(), it.slot()) }"
    return f"{kdoc(method, summary, '    ')}\n    {signature(method)} = {call}\n"


def render_sampling(methods: list[Method], sections: dict[str, Section]) -> str:
    """Return the text of Sampling.kt."""
    head = (
        f"{BANNER}\npackage {PKG}\n\n"
        "import com.ricemath.sampling.Sampling as JavaSampling\n\n"
        "/** Random samplers: the Kotlin form of the Java class `Sampling`. */\n"
        '@Suppress("TooManyFunctions")\nobject Sampling {\n'
    )
    body = "\n".join(wrapper(m, sections) for m in methods)
    return f"{head}{body}}}\n"


def render_types() -> str:
    """Return the text of Types.kt."""
    return (
        f"{BANNER}\npackage {PKG}\n\n"
        "/** A source of 64 random bits. Write one as `RandomSource { ... }`. */\n"
        "typealias RandomSource = com.ricemath.sampling.RandomSource\n\n"
        "/** The error that a function throws when the library rejects the input. */\n"
        "typealias SamplingException = com.ricemath.sampling.SamplingException\n\n"
        "/** The kind of an error: `INVALID_INPUT`, `NO_VALUE` and others. */\n"
        "typealias ErrorKind = com.ricemath.sampling.ErrorKind\n\n"
        "/**\n * The result of `Sampling.reservoirSkipNext`.\n *\n"
        " * @property out the number of items to skip\n"
        " * @property slot the slot that the next kept item replaces\n */\n"
        "data class ReservoirSkip(val out: Long, val slot: Long)\n"
    )


def header_functions(header: str) -> list[str]:
    """Return the C function names of the header, once each, in order."""
    seen: list[str] = []
    for m in re.finditer(r"\b(rm_sampling_\w+)\(", header):
        name = m.group(1)
        if name not in seen and name != "rm_sampling_next_u64":
            seen.append(name)
    return seen


def java_name(cname: str) -> str:
    """Return the Java method name that the Java package uses for a C function."""
    base = cname.removeprefix("rm_sampling_").removesuffix("_f32")
    return camel(base)


def render_tsv(header: str, methods: list[Method]) -> str:
    """Return the text of not-in-this-package.tsv."""
    have = {m.name for m in methods}
    rows = ["function\treason"]
    for cname in header_functions(header):
        if java_name(cname) not in have:
            short = cname.removeprefix("rm_sampling_").removesuffix("_f32")
            # The number forms of this language come with their own task.
            base = re.sub(r"_(ratio|i64)$", "", cname)
            reason = ("the forms of this language come with its own task"
                      if base != cname and base in header_functions(header)
                      else REASONS.get(short, DEFAULT_REASON))
            rows.append(f"{cname}\t{reason}")
    return "\n".join(rows) + "\n"


def groups(methods: list[Method], sections: dict[str, Section]) -> dict[str, list[Method]]:
    """Group the methods that share a line of the table."""
    out: dict[str, list[Method]] = {}
    for m in methods:
        out.setdefault(section_key(m.name, sections), []).append(m)
    return out


def table_row(key: str, items: list[Method], sections: dict[str, Section]) -> str:
    """Return one line of the function table."""
    sec = sections.get(key)
    names = ", ".join(f"`{n}`" for n in dict.fromkeys(m.name for m in items))
    if sec:
        ins, res = sec.inputs or "none", sec.result
    else:
        first = items[0]
        ins = "; ".join(f"`{p.name}`" for p in first.params if p.jtype != "RandomSource")
        res, ins = "See the KDoc of the function.", ins or "none"
    return f"| {names} | {ins.replace('|', '/')} | {res.replace('|', '/')} |"


def section_text(items: list[Method], sec: Section) -> str:
    """Return the page section of one function."""
    sigs = "\n".join(dict.fromkeys(signature(m) for m in items))
    return (
        f"### {camel(sec.snake)}\n\n**In plain words:** {sec.plain}\n\n"
        f"**In Kotlin:**\n\n```kotlin\n{sigs}\n```\n"
    )


def render_page_block(methods: list[Method], sections: dict[str, Section], lib: str) -> str:
    """Return the generated block of the page, between the two markers."""
    grouped = groups(methods, sections)
    rows = [table_row(k, v, sections) for k, v in grouped.items()]
    table = "| Function | Inputs, with units | Result, with unit |\n|---|---|---|\n"
    parts = [
        BEGIN, "## Functions", "",
        INTRO,
        "", table + "\n".join(rows), "",
    ]
    parts += [section_text(v, sections[k]) for k, v in grouped.items() if k in sections]
    missing = [n for n in root_functions(lib) if norm(n) not in grouped]
    if missing:
        parts += [f"Not in this language: {', '.join(missing)}", ""]
    parts.append(END)
    return "\n".join(parts)


def update_page(page: str, block: str) -> str:
    """Put the block between the markers of the page, or before Release notes."""
    if BEGIN in page and END in page:
        head, _, rest = page.partition(BEGIN)
        _, _, tail = rest.partition(END)
        return head + block + tail
    head, sep, tail = page.partition("## Release notes")
    return f"{head}{block}\n\n{sep}{tail}"


def outputs(root: Path) -> dict[str, str]:
    """Return the text of each file that this tool writes, by path."""
    methods = parse_java((root / JAVA).read_text(encoding="utf-8"))
    sections = parse_functions((root / "docs/pages/functions.md").read_text(encoding="utf-8"))
    header = (root / HEADER).read_text(encoding="utf-8")
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    page = (root / PAGE).read_text(encoding="utf-8")
    block = render_page_block(methods, sections, lib)
    return {
        f"{KDIR}/Sampling.kt": render_sampling(methods, sections),
        f"{KDIR}/Types.kt": render_types(),
        TSV: render_tsv(header, methods),
        PAGE: update_page(page, block),
    }


def current(path: Path) -> str:
    """Return the text of a file, or an empty text when it is absent."""
    return path.read_text(encoding="utf-8") if path.exists() else ""


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them; return the exit code."""
    root = Path.cwd()
    wanted = outputs(root)
    bad = [p for p, t in wanted.items() if current(root / p) != t]
    if "--check" in argv:
        sys.stdout.write("".join(f"gen_kotlin: {p} differs\n" for p in bad) or "gen_kotlin: ok\n")
        return 1 if bad else 0
    for p in bad:
        (root / p).parent.mkdir(parents=True, exist_ok=True)
        (root / p).write_text(wanted[p], encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
