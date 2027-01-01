"""Generate JavaScript number forms from the shared inventory and binding descriptors."""

import csv
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BEGIN = "// BEGIN GENERATED NUMBER FORMS"
END = "// END GENERATED NUMBER FORMS"


def replace(text: str, content: str) -> str:
    """Replace the generated region, leaving the original binding intact."""
    if text.count(BEGIN) != 1 or text.count(END) != 1:
        message = "expected exactly one generated number-form region"
        raise ValueError(message)
    return re.sub(
        re.escape(BEGIN) + r".*?" + re.escape(END),
        lambda _: BEGIN + "\n" + content + "\n" + END,
        text,
        flags=re.DOTALL,
    )


def generate() -> dict[Path, str]:
    """Render runtime metadata and declarations for existing binding names."""
    js_path = ROOT / "wasm/js/sampling.js"
    ts_path = ROOT / "wasm/js/sampling.d.ts"
    js = js_path.read_text(encoding="utf-8")
    ts = ts_path.read_text(encoding="utf-8")
    with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as stream:
        inventory = {r["function"]: r for r in csv.DictReader(stream, delimiter="\t")}
    metadata, declarations = [], []
    for member, name, args, _ in re.findall(r"\['(\w+)', '(\w+)', '([^']+)', '([^']+)'\]", js):
        row = inventory.get(name)
        if row is None:
            continue
        signature = re.search(rf"^  {member}\(([^\n]*)\): ([^\n]+);", ts, re.MULTILINE)
        if signature is None:
            message = f"no declaration for {member}"
            raise ValueError(message)
        params, result = signature.groups()
        # ABI count and dimension slots are numbers but are not real parameters.
        real = [
            i
            for i, slot in enumerate(args.split())
            if slot != "R"
            and ":U" not in slot
            and slot.strip("[]") not in {"n", "count", "k", "d", "len", "alias"}
        ]
        for column, suffix in (("f32", "F32"), ("ratio", "Ratio"), ("integer", "I64")):
            if row[column] == "-":
                continue
            if column != "f32" and row["ratio"] != "rounded":
                message = f"exact result requires an exact binding: {name}"
                raise ValueError(message)
            metadata.append(f"  ['{member + suffix}', '{name}', '{column}', {real}],")
            typed = params
            if column != "f32":
                parts = params.split(", ")
                for i in real:
                    parts[i] = parts[i].replace(
                        "number", "ExactInput" if column == "ratio" else "bigint"
                    )
                typed = ", ".join(parts)
            declarations.append(f"  {member + suffix}({typed}): {result};")
    # The deprecated spelling keeps its matching native precision form.
    if inventory["latin_hypercube_centred"]["f32"] != "-":
        metadata.append("  ['latinHypercubeCentredF32', 'latin_hypercube_centered', 'f32', []],")
        declarations.append(
            "  latinHypercubeCentredF32(n: number, count: number, words: Words): readonly number[];"
        )
    runtime = (
        "/** @type {ReadonlyArray<readonly [string, string, string, readonly number[]]>} */\n"
        "const NUMBER_FORMS = [\n" + "\n".join(metadata) + "\n];"
    )
    return {js_path: replace(js, runtime), ts_path: replace(ts, "\n".join(declarations))}


def main() -> None:
    """Write generated regions or reject stale generated code."""
    if sys.argv[1:] not in (["--write"], ["--check"]):
        message = "usage: gen_wasm_number_forms.py --write | --check"
        raise SystemExit(message)
    for path, text in generate().items():
        if sys.argv[1] == "--write":
            path.write_text(text, encoding="utf-8")
        elif path.read_text(encoding="utf-8") != text:
            message = f"stale number forms: {path.relative_to(ROOT)}"
            raise SystemExit(message)
    print("JavaScript number forms: current")


if __name__ == "__main__":
    main()
