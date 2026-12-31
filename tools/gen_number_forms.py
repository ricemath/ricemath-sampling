"""Write the number forms of each public function: `name_f32` and `name_ratio`, and their list.

usage, always with `python3 -I tools/gen_number_forms.py`:
  --write MODULE...     write the files of these modules (`sizes` is src/sizes.rs)
  --check [--complete]  compare the files with the code (complete: each module has a list)
  --join                write docs/number-forms.tsv from the lists of the modules

A person edits only docs/number-forms/MODULE.tsv, and there only these columns:
  formula  the exact formula, when the function has only + - * / and whole powers and no cases
  example  arguments of the plain function that give a result
  reason   why a form is missing
A line `# expect: clippy::similar_names` below the first line puts this lint exception in the file.
A cell with `?` needs a person. The tool writes src/generated/MODULE.rs and the other columns.
"""

from __future__ import annotations

import ast
import re
import sys
from fractions import Fraction
from functools import cache
from operator import add, mul, sub, truediv
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = [
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
]
HEAD = "\t".join(COLUMNS) + "\n"
FORM = re.compile(r"_(u|propagate|budget|f32|ratio)$")
FUNCTION = re.compile(
    r"^pub (?:const )?fn (\w+)(<(?:[^(]|\([^()]*\))*?>)?\(", re.MULTILINE
)
WHOLE = {
    "u8",
    "u16",
    "u32",
    "u64",
    "u128",
    "usize",
    "i8",
    "i16",
    "i32",
    "i64",
    "i128",
    "isize",
}
EXACT = {ast.Add: add, ast.Sub: sub, ast.Mult: mul, ast.Div: truediv}


class Param(NamedTuple):
    """One parameter: its name, type and kind."""

    name: str
    type: str
    kind: str


class Function(NamedTuple):
    """One public function of a module."""

    name: str
    params: list[Param]
    result: str
    generic: bool
    docs: str

    def reals(self) -> list[Param]:
        """Return the parameters that take a real number."""
        return [p for p in self.params if p.kind in ("real", "list")]


def split_top(text: str) -> list[str]:
    """Split at commas outside all brackets."""
    parts, depth = [""], 0
    for ch in text.replace("->", "\0"):
        depth += (ch in "<[({") - (ch in ">])}")
        if ch == "," and depth == 0:
            parts.append("")
        else:
            parts[-1] += ch
    return [p.strip().replace("\0", "->") for p in parts if p.strip()]


def closing(text: str, start: int) -> int:
    """Return the place after the closing bracket."""
    depth = 1
    while depth and start < len(text):
        depth += (text[start] in "([{") - (text[start] in ")]}")
        start += 1
    return start


def kind_of(type_: str) -> str:
    """Return how a form handles a parameter type."""
    if type_ == "f64":
        return "real"
    if type_ == "&[f64]":
        return "list"
    if type_ == "&mut [f64]":
        return "out"
    if type_ in WHOLE:
        return "whole"
    return "other" if re.search(r"\bf64\b|\bFn", type_) else "same"


@cache
def names_of(root: Path) -> set[str]:
    """Return words and function names from Rust source files."""
    files = [p for p in root.rglob("*.rs") if p.parent.name != "generated"]
    code = "\n".join(
        re.sub(r"//[^\n]*", "", p.read_text(encoding="utf-8")) for p in files
    )
    return set(re.findall(r"\w+", code)) | set(re.findall(r"\bfn \w+", code))


def read_module(module: str) -> list[Function]:
    """Return public functions of a module, excluding generated forms."""
    names = names_of(ROOT / "src")
    text = (
        (ROOT / f"src/{module}.rs").read_text(encoding="utf-8").split("#[cfg(test)]")[0]
    )
    found = []
    for m in FUNCTION.finditer(text):
        if FORM.search(m[1]) and "fn " + FORM.sub("", m[1]) in names:
            continue
        end = closing(text, m.end())
        result = re.match(
            r"\s*(?:->\s*(.*?))?\s*(?:where\b.*?)?\{", text[end:], re.DOTALL
        )
        number = re.search(
            r"\b([A-Z]\w*)\s*:\s*[\w:]*(?:Float|Real|Scalar)\b", m[2] or ""
        )
        params = []
        for part in split_top(text[m.end() : end - 1]):
            name, type_ = (" ".join(x.split()) for x in part.split(":", 1))
            type_ = re.sub(rf"\b{number[1]}\b", "f64", type_) if number else type_
            params.append(Param(name.removeprefix("mut "), type_, kind_of(type_)))
        out = " ".join((result[1] or "()").split()) if result else "()"
        out = re.sub(rf"\b{number[1]}\b", "f64", out) if number else out
        found.append(
            Function(
                m[1], params, out, bool(number), text[: m.start()].rsplit("\n\n", 1)[-1]
            )
        )
    return found


def number(text: str) -> Fraction | None:
    """Return the exact value of a decimal or decimal calculation."""

    def value(node: ast.expr) -> Fraction:
        if isinstance(node, ast.BinOp) and type(node.op) in EXACT:
            return EXACT[type(node.op)](value(node.left), value(node.right))
        return Fraction(ast.get_source_segment(plain, node) or "")

    plain = re.sub(r"_|f64", "", text).strip()
    try:
        return value(ast.parse(plain, mode="eval").body)
    except (SyntaxError, ValueError):
        return None


def items_of(text: str) -> list[str]:
    """Return the numbers in a list expression."""
    inner = text.strip("&[] ")
    if ";" in inner:
        item, count = inner.split(";")
        return [item] * int(count)
    return split_top(inner)


def example_of(f: Function, text: str) -> list[str] | None:
    """Return example arguments when they fit the function parameters."""
    args = [] if text == "()" else split_top(text)
    if len(args) != len(f.params) or not text:
        return None
    for p, arg in zip(f.params, args, strict=True):
        items = items_of(arg) if p.kind == "list" else [arg]
        if p.kind in ("real", "list") and any(number(x) is None for x in items):
            return None
        if p.kind == "out" and not re.fullmatch(r"&mut \[0\.0; \d+\]", arg):
            return None
        if (
            p.kind in ("same", "whole", "other")
            and re.fullmatch(r"&?[a-z]\w*", arg)
            and arg not in ("true", "false")
        ):
            return None
    return args


def example_from_docs(f: Function) -> str:
    """Return the first documented call example, or a question mark."""
    if not f.params:
        return "()"
    docs = re.sub(r"^\s*///", "", f.docs, flags=re.MULTILINE)
    for m in re.finditer(rf"\b{f.name}\(", docs):
        text = " ".join(docs[m.end() : closing(docs, m.end()) - 1].split())
        text = re.sub(r"\bricemath_\w+::", "crate::", text)
        if example_of(f, text):
            return ", ".join(split_top(text))
    return "?"


def reason_of(f: Function, *, real: bool, blocked: bool) -> str:
    """Return the reason a number form is missing."""
    if not real:
        return "no real number"
    if blocked:
        return "?"
    if not f.reals():
        return "no real parameter"
    inner = re.sub(r"^Result<(.*), Error>$", r"\1", f.result)
    return (
        "uncertain: the result is not a real number"
        if inner in {*WHOLE, "bool"}
        else "?"
    )


def row_of(f: Function, old: dict[str, str]) -> dict[str, str]:
    """Return a function row, preserving edited columns from the old row."""
    old = {k: v for k, v in old.items() if v != "?"}
    row = {c: old.get(c, "") for c in COLUMNS} | {"function": f.name}
    other = any(p.kind == "other" for p in f.params)
    odd = any(re.search(r"Measured|\bFn|Option<&\[", p.type) for p in f.params)
    blocked = (
        odd
        or (other and not f.reals())
        or (f.result.startswith("Result") and not f.result.endswith(", Error>"))
    )
    real = bool(f.reals() or other or re.search(r"\bf64\b", f.result))
    f32 = "native" if f.generic else "-" if blocked or not real else "rounded"
    ratio = "-" if f32 == "-" or not (f.reals() or row["formula"]) else "rounded"
    ratio = "exact" if row["formula"] else ratio
    off = [c for c in ("f32", "ratio") if row["reason"] and old.get(c) == "-"]
    row |= {"f64": "yes" if real else "-", "f32": f32, "ratio": ratio} | dict.fromkeys(
        off, "-"
    )
    row["uncertain"] = "yes" if f"{f.name}_u" in names_of(ROOT / "src") else "-"
    row["integer"] = "-" if row["ratio"] == "-" else "yes"
    if "-" in (row["f32"], row["ratio"], row["uncertain"]):
        row["reason"] = row["reason"] or reason_of(f, real=real, blocked=blocked)
    if row["ratio"] != "-" or row["f32"] == "rounded":
        row["example"] = row["example"] or example_from_docs(f)
    return row


def files_of(module: str) -> dict[Path, str]:
    """Return the generated list, source forms and module link."""
    functions = read_module(module)
    notes, old = read_list(module)
    rows = [row_of(f, old.get(f.name, {})) for f in functions]
    text = HEAD + "".join(f"{x}\n" for x in notes)
    text += "".join("\t".join(r[c] for c in COLUMNS) + "\n" for r in rows)
    source = ROOT / f"src/{module}.rs"
    link = f'#[rustfmt::skip]\n#[path = "generated/{source.name}"]\nmod forms;\npub use forms::*;\n'
    current = source.read_text(encoding="utf-8")
    if link not in current:
        before, mark, after = current.partition("#[cfg(test)]")
        current = before.rstrip() + "\n\n" + link + (f"\n{mark}{after}" if mark else "")
    forms = render(module, functions, rows, notes)
    if forms and link not in current:
        before, mark, after = current.partition("#[cfg(test)]")
        current = before.rstrip() + "\n\n" + link + (f"\n{mark}{after}" if mark else "")
    return {
        LISTS / f"{module}.tsv": text,
        source.parent / "generated" / source.name: forms,
        source: current,
    }


def read_list(module: str) -> tuple[list[str], dict[str, dict[str, str]]]:
    """Read lint notes and edited cells from a module list."""
    path = LISTS / f"{module}.tsv"
    lines = path.read_text(encoding="utf-8").splitlines()[1:] if path.is_file() else []
    cells = [line.split("\t") for line in lines if not line.startswith("#")]
    notes = [line for line in lines if line.startswith("#")]
    return notes, {c[0]: dict(zip(COLUMNS, c, strict=True)) for c in cells}


def modules() -> list[str]:
    """Return modules that have at least one public function."""
    found = [
        p.relative_to(ROOT / "src").with_suffix("").as_posix()
        for p in sorted((ROOT / "src").rglob("*.rs"))
    ]
    return [
        m
        for m in found
        if m not in {"lib", "number"} and "generated/" not in m and read_module(m)
    ]


def joined(listed: list[str]) -> str:
    """Return the joined number-forms table."""
    out = "module\t" + HEAD
    for m in listed:
        lines = (LISTS / f"{m}.tsv").read_text(encoding="utf-8").splitlines()[1:]
        out += "".join(f"{m}\t{line}\n" for line in lines if not line.startswith("#"))
    return out


def check(*, complete: bool) -> None:
    """Compare generated files and lists with the source code."""
    listed = (
        sorted(
            p.relative_to(LISTS).with_suffix("").as_posix()
            for p in LISTS.rglob("*.tsv")
        )
        if LISTS.exists()
        else []
    )
    missing = [m for m in modules() if m not in listed]
    bad = [
        f"{m}: no docs/number-forms/{m}.tsv; run --write {m}"
        for m in missing
        if complete
    ]
    for m in listed:
        for path, text in files_of(m).items():
            name = path.relative_to(ROOT).as_posix()
            current = path.read_text(encoding="utf-8") if path.is_file() else ""
            if current != text:
                bad.append(f"{name}: is old; run tools/gen_number_forms.py --write {m}")
            if path.suffix == ".tsv":
                cells = [
                    line.split("\t")
                    for line in text.splitlines()
                    if "?" in line.split("\t")
                ]
                bad += [f"{name}: {c[0]}: replace the `?`" for c in cells]
    lines = JOINED.read_text(encoding="utf-8").splitlines() if JOINED.is_file() else []
    names = {line.split("\t")[0] for line in lines[1:]}
    if (complete or lines) and lines != joined(
        [m for m in listed if complete or m in names]
    ).splitlines():
        bad.append(
            "docs/number-forms.tsv: is old; run tools/gen_number_forms.py --join"
        )
    if bad:
        sys.exit("\n".join(bad))
    print(
        f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}"
    )


def main() -> None:
    """Run the command line tool."""
    args = sys.argv[1:]
    if args[:1] == ["--write"] and args[1:]:
        for m in args[1:]:
            for path, text in files_of(m).items():
                if text:
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_text(text, encoding="utf-8")
                elif path.is_file():
                    path.unlink()
    elif args == ["--join"]:
        JOINED.write_text(
            joined([m for m in modules() if (LISTS / f"{m}.tsv").is_file()]),
            encoding="utf-8",
        )
    elif args and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    else:
        sys.exit(__doc__)


# The rendering helpers below keep the generated module next to its source.
BIG = "9_007_199_254_740_993_i64"
LIMIT = 2**63
WIDTH = 100
METHODS = {ast.Add: "add", ast.Sub: "sub", ast.Mult: "mul", ast.Div: "div"}
KNOWN = {"Result", "Option", "Error", "Some", "None", "Self"}


class Formula:
    """Turn an exact formula into checked integer-ratio operations."""

    def __init__(self, f: Function) -> None:
        """Keep each parameter's kind for formula conversion."""
        self.kinds = {p.name: p.kind for p in f.params}
        self.lines: list[str] = []

    def step(self, text: str) -> str:
        """Append a checked operation and return its temporary name."""
        self.lines.append(f"        let t{len(self.lines)} = {text}?;")
        return f"t{len(self.lines) - 1}"

    def value(self, node: ast.expr) -> str:
        """Return the Rust expression for a supported formula node."""
        if isinstance(node, ast.Constant) and isinstance(node.value, int):
            return self.step(f"number::whole({node.value:_}_i64)")
        if isinstance(node, ast.Name) and self.kinds.get(node.id) == "whole":
            return self.step(f"number::whole({node.id})")
        if isinstance(node, ast.Name) and self.kinds.get(node.id) == "real":
            return node.id
        if isinstance(node, ast.BinOp) and type(node.op) in METHODS:
            left, right = self.value(node.left), self.value(node.right)
            return self.step(f"{left}.checked_{METHODS[type(node.op)]}({right})")
        if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Pow):
            base, power = self.value(node.left), ast.literal_eval(node.right)
            out = base
            for _ in range(power - 1):
                out = self.step(f"{out}.checked_mul({base})")
            return out
        message = f"gen_number_forms: unsupported formula: {ast.unparse(node)}"
        raise SystemExit(message)

    def text(self, formula: str) -> list[str]:
        """Return the checked calculation for the formula."""
        last = self.value(ast.parse(formula, mode="eval").body)
        return ["    let value = || {", *self.lines, f"        Some({last})", "    };"]


def signature(f: Function, form: str, params: list[str], result: str) -> str:
    """Return a wrapped Rust function signature."""
    head = "" if result.startswith("Result") else "#[must_use]\n"
    line = f"pub fn {f.name}_{form}({', '.join(params)}) -> {result} {{"
    return head + (
        line
        if len(line) <= WIDTH
        else f"pub fn {f.name}_{form}(\n"
        + "".join(f"    {p},\n" for p in params)
        + f") -> {result} {{"
    )


def literal(value: Fraction) -> str:
    """Return the nearest f64 literal for an exact value."""
    text, _, power = repr(float(value)).partition("e")
    head, _, tail = text.partition(".")
    sign, head = ("-", head[1:]) if head.startswith("-") else ("", head)
    tail = "_".join(re.findall(r"\d{1,3}", tail or "0"))
    return f"{sign}{int(head):_}.{tail}" + (f"e{int(power)}" if power else "")


def exact_literal(value: Fraction, *, pair: bool = False) -> str:
    """Return a Rust integer or ratio literal."""
    if max(abs(value.numerator), value.denominator) >= LIMIT:
        message = f"gen_number_forms: example is too large: {value}"
        raise SystemExit(message)
    if value.denominator == 1 and not pair:
        return f"{value.numerator:_}_i64"
    return f"({value.numerator:_}, {value.denominator:_})"


def body_of(f: Function, form: str) -> tuple[list[str], list[str], list[str]]:
    """Return form parameters, conversion statements, and plain arguments."""
    params, lines, args = [], [], []
    single = form == "f32"
    lists = [p for p in f.params if p.kind == "list" or (p.kind == "out" and single)]
    work = "work_f64" if any(p.name == "work" for p in f.params) else "work"
    for p in f.params:
        if p in lists:
            last = f"_{work}" if p is lists[-1] else work
            call = (
                f"widen({p.name}, {work})"
                if single
                else f'fill({p.name}, {work}, "{p.name}")'
            )
            lines.append(f"    let ({p.name}_f64, {last}) = number::{call}?;")
            slot = "&mut " if p.kind == "out" else "&"
            number = "f32" if single else "impl ExactNumber"
            params.append(f"{p.name}: {slot}[{number}]")
            args.append(f"{p.name}_f64")
        elif p.kind == "real":
            params.append(f"{p.name}: {'f32' if single else 'impl ExactNumber'}")
            args.append(
                f"f64::from({p.name})"
                if single
                else f'number::real({p.name}, "{p.name}")?'
            )
        else:
            params.append(f"{p.name}: {p.type}")
            args.append(p.name)
    if lists:
        params.append(f"{work}: &mut [f64]")
    return params, lines, args


def single_result(f: Function, *, fallible: bool) -> tuple[str, str]:
    """Return the f32 result type and conversion expression."""
    inner = re.sub(r"^Result<(.*), Error>$", r"\1", f.result)
    checked = fallible or inner != f.result
    if inner == "f64":
        return (
            ("Result<f32, Error>", "number::single(value)")
            if checked
            else ("f32", "number::rounded(value)")
        )
    if inner == "Option<f64>":
        end = "value.map(number::rounded)"
        return (
            ("Result<Option<f32>, Error>", f"Ok({end})")
            if checked
            else ("Option<f32>", end)
        )
    if parts := re.fullmatch(r"\((f64(?:, f64)+)\)", inner):
        n = len(split_top(parts[1]))
        cast = "single" if checked else "rounded"
        end = (
            "("
            + ", ".join(f"number::{cast}(value.{i}){'?' * checked}" for i in range(n))
            + ")"
        )
        kind = f"({', '.join(['f32'] * n)})"
        return (f"Result<{kind}, Error>", f"Ok({end})") if checked else (kind, end)
    return (f"Result<{inner}, Error>", "Ok(value)") if checked else (inner, "value")


def f32_form(f: Function) -> str:
    """Return the generated f32 wrapper for a function."""
    params, lines, args = body_of(f, "f32")
    lists = bool(lines)
    result, end = single_result(f, fallible=lists)
    mark = "?" if f.result.startswith("Result") else ""
    call = f"super::{f.name}({', '.join(args)}){mark}"
    lines.append(f"    let value = {call};")
    lines += [
        f"    number::narrow({p.name}_f64, {p.name})?;"
        for p in f.params
        if p.kind == "out"
    ]
    lines.append(f"    {end}")
    docs = [
        (
            f"/// [`{f.name}`](super::{f.name}) with `f32` numbers. "
            "It calculates in `f64` and rounds once."
        )
    ]
    if result.startswith("Result"):
        docs += [
            "///",
            "/// # Errors",
            "/// As the plain form, and `NoResult` when the result is outside the range of `f32`.",
        ]
    return "\n".join([*docs, signature(f, "f32", params, result), *lines, "}\n"])


def ratio_form(f: Function, formula: str) -> str:
    """Return the generated exact-number wrapper for a function."""
    params, lines, args = body_of(f, "ratio")
    inner = re.sub(r"^Result<(.*), Error>$", r"\1", f.result)
    mark = "?" if inner != f.result else ""
    if formula:
        reals = [p.name for p in f.params if p.kind == "real"]
        lines = [f'    let {n} = number::ratio({n}, "{n}")?;' for n in reals]
        args = [
            f"number::nearest({p.name})" if p.kind == "real" else p.name
            for p in f.params
        ]
        lines += [
            "    // The plain form checks the range of the inputs.",
            f"    super::{f.name}({', '.join(args)}){mark};",
            *Formula(f).text(formula),
            "    number::exact(value())",
        ]
        inner = "Fraction"
        text = "gives the exact ratio. No number is rounded"
    else:
        lines.append(f"    super::{f.name}({', '.join(args)}){mark}")
        inner = f.result if f.result.startswith("Result") else f"Result<{inner}, Error>"
        text = (
            "rounds each ratio one time to `f64` and gives the result of the plain form"
        )
    return "\n".join(
        [
            (
                f"/// [`{f.name}`](super::{f.name}) with exact numbers: integers and ratios. "
                f"It {text}."
            ),
            "///",
            "/// # Errors",
            "/// As the plain form, and `Invalid` for a ratio with denominator 0.",
            signature(f, "ratio", params, inner),
            *lines,
            "}\n",
        ]
    )


def call_args(f: Function, args: list[str], form: str, big: str) -> str:
    """Return arguments for a generated form test."""
    out = []
    for p, arg in zip(f.params, args, strict=True):
        values = (
            [number(x) or Fraction(0) for x in items_of(arg)]
            if p.kind in ("real", "list")
            else []
        )
        pair = p.kind == "list" and any(v.denominator > 1 for v in values)
        texts = {
            "f64": [literal(v) for v in values],
            "wide": [f"f64::from(number::rounded({literal(v)}))" for v in values],
            "f32": [f"number::rounded({literal(v)})" for v in values],
            "ratio": [exact_literal(v, pair=pair) for v in values],
        }[form]
        if big == p.name and texts:
            texts[0] = texts[0] if pair else BIG
        if p.kind == "out":
            out.append(f"&mut {p.name}_{'f32' if form == 'f32' else 'f64'}")
        elif p.kind == "list":
            out.append(f"&[{', '.join(texts)}]")
        else:
            whole = p.kind == "whole" and arg.isdecimal()
            out.append(texts[0] if texts else f"{int(arg):_}" if whole else arg)
    if any(
        p.kind == "list" or (p.kind == "out" and form == "f32") for p in f.params
    ) and form in ("f32", "ratio"):
        out.append("&mut [0.0; 64]")
    return ", ".join(out)


def f32_test(f: Function, args: list[str]) -> list[str]:
    """Return generated assertions for an f32 form."""
    plain = f"super::super::{f.name}({call_args(f, args, 'wide', '')})"
    lines = [f"        let single = {f.name}_f32({call_args(f, args, 'f32', '')});"]
    result, _ = single_result(
        f, fallible=any(p.kind in ("list", "out") for p in f.params)
    )
    if "f32" not in result:
        wrap = (
            plain
            if f.result.startswith("Result") or not result.startswith("Result")
            else f"Ok({plain})"
        )
        lines.append(f"        assert_eq!(single, {wrap});")
    elif result == "Option<f32>":
        lines.append(f"        assert_eq!(single, {plain}.map(number::rounded));")
    elif "(" in result or "Option" in result:
        lines.append(
            "        assert!(single.is_ok());"
            if result.startswith("Result")
            else "        let _ = single;"
        )
    else:
        plain = f"{plain}.unwrap()" if f.result.startswith("Result") else plain
        single = "single.unwrap()" if result.startswith("Result") else "single"
        lines.append(
            f"        assert_eq!({single}.to_bits(), number::rounded({plain}).to_bits());"
        )
    outs = [p.name for p in f.params if p.kind == "out"]
    return lines + [
        f"        assert_eq!({p}_f32, {p}_f64.map(number::rounded));" for p in outs
    ]


def ratio_test(f: Function, args: list[str], formula: str) -> list[str]:
    """Return generated assertions for a ratio form."""
    call = f"{f.name}_ratio({call_args(f, args, 'ratio', '')})"
    plain = f"super::super::{f.name}({call_args(f, args, 'f64', '')})"
    checked = f.result.startswith("Result")
    if formula:
        plain += ".unwrap()" * checked
        return [f"        number::agrees({call}, {plain});"]
    first = f.reals()[0].name
    lines = [f"        assert_eq!({call}, {plain if checked else f'Ok({plain})'});"]
    big = call_args(f, args, "ratio", first)
    if BIG not in big:
        return lines
    return [
        *lines,
        f"        let big = {f.name}_ratio({big});",
        f'        assert_eq!(big.err(), Some(number::refused("{first}")));',
    ]


def tests_of(f: Function, row: dict[str, str]) -> str:
    """Return the generated tests for a function's forms."""
    args = example_of(f, row["example"])
    if args is None:
        message = f"gen_number_forms: {f.name}: invalid example: {row['example']}"
        raise SystemExit(message)
    lines = []
    for p, arg in zip(f.params, args, strict=True):
        if p.kind == "out":
            size = arg.rsplit(";", 1)[-1].strip(" ]")
            line = (
                f"        let (mut {p.name}_f64, mut {p.name}_f32) = "
                f"([0.0; {size}], [0.0; {size}]);"
            )
            lines.append(line)
    if row["f32"] == "rounded":
        lines += f32_test(f, args)
    if row["ratio"] != "-":
        lines += ratio_test(f, args, row["formula"])
    return "\n".join(["    #[test]", f"    fn {f.name}_forms() {{", *lines, "    }\n"])


def render(
    module: str, functions: list[Function], rows: list[dict[str, str]], notes: list[str]
) -> str:
    """Render the generated Rust module for a list of functions."""
    forms, tests = [], []
    for f, row in zip(functions, rows, strict=True):
        if row["f32"] == "rounded":
            forms.append(f32_form(f))
        if row["ratio"] != "-":
            forms.append(ratio_form(f, row["formula"]))
        if (row["f32"] == "rounded" or row["ratio"] != "-") and row["example"] != "?":
            tests.append(tests_of(f, row))
    if not forms:
        return ""
    code = "\n".join(forms)
    names = {
        n
        for n in ("Error", "ExactNumber", "Fraction", "number")
        if re.search(rf"\b{n}\b", code)
    }
    head = (
        "// @generated by tools/gen_number_forms.py. Do not edit. "
        f"Change docs/number-forms/{module}.tsv.\n"
        f"//! The `_f32` and `_ratio` forms of module `{module}`.\n\n"
    )
    for note in notes:
        if "expect:" in note:
            head += (
                f"#![expect({note.partition('expect:')[2].strip()}, "
                'reason = "the names are those of the plain forms")]\n'
            )
    types = " ".join(p.type for f in functions for p in f.params) + " ".join(
        f.result for f in functions
    )
    here = {
        name
        for name in re.findall(r"\b[A-Z]\w+", types)
        if name not in KNOWN and re.search(rf"\b{name}\b", code)
    }
    if here:
        head += f"use super::{{{', '.join(sorted(here))}}};\n"
    if names:
        ordered = sorted(names, key=lambda name: (name == "number", name))
        head += f"use crate::{{{', '.join(ordered)}}};\n\n"
    test = (
        "\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n" + "\n".join(tests) + "}\n"
    )
    return head + code + test


if __name__ == "__main__":
    main()
