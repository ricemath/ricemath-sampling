"""Check and write the source register of every public function (standard library only).

Registers (see docs/bibliography/README.md): docs/bibliography/works.toml,
docs/bibliography/functions.toml, docs/methods/<module>.md, docs/missing-citations.txt and
docs/bibliography/first-gaps.txt.

Run: python3 -I tools/bibliography.py --check [--root DIR]   fail with the name and what to write
     python3 -I tools/bibliography.py --write [--root DIR]   write works.bib, the bibliography page,
                                                              the rustdoc References, the Sources
                                                              lines and the README line
"""

import argparse
import re
import sys
import tomllib
from pathlib import Path

URL = "https://github.com/ricemath/ricemath-sampling/blob/main/"
FN_RE = re.compile(r"^pub (?:const )?fn (\w+)", re.MULTILINE)
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
BIB = {"paper": "article", "book": "book", "report": "techreport", "standard": "techreport"}
START, END = "<!-- bibliography:start -->", "<!-- bibliography:end -->"
PROOF = ("**Derivation.**", "**Definition.**")
GAP_FILE = "docs/missing-citations.txt"


def read(path: Path) -> str:
    """Return the text of a file, or an empty string when it does not exist."""
    return path.read_text(encoding="utf-8") if path.exists() else ""


def toml_of(path: Path) -> dict:
    """Return the tables of a TOML file, or an empty dict when it does not exist."""
    return tomllib.loads(read(path)) if path.exists() else {}


def pairs(path: Path) -> dict[str, str]:
    """Read `name<TAB>reason` lines."""
    out = {}
    for line in read(path).splitlines():
        if line.strip() and not line.startswith("#"):
            name, _, reason = line.partition("\t")
            out[name.strip()] = reason.strip()
    return out


def slug(heading: str) -> str:
    """Return the anchor of a heading."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def sections(text: str) -> dict[str, str]:
    """Map the slug of each `## heading` to the text of its section."""
    found: dict[str, str] = {}
    parts = re.split(r"^## (.+)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts) - 1, 2):
        found[slug(parts[i])] = parts[i + 1]
    return found


class Register:
    """The registers of one repository root."""

    def __init__(self, root: Path) -> None:
        """Load the registers and the names of the public functions of src/."""
        self.root = root
        self.works = toml_of(root / "docs/bibliography/works.toml")
        self.funcs = toml_of(root / "docs/bibliography/functions.toml")
        self.gaps = pairs(root / GAP_FILE)
        self.first = set(pairs(root / "docs/bibliography/first-gaps.txt"))
        self.public: dict[str, str] = {}
        for p in sorted((root / "src").glob("*.rs")):
            for name in FN_RE.findall(read(p)):
                self.public[name] = p.stem

    def section(self, name: str) -> str | None:
        """Return the method section of a function, or None."""
        method = self.funcs.get(name, {}).get("method", "")
        path, _, anchor = method.partition("#")
        text = sections(read(self.root / path)) if path else {}
        return text.get(anchor)

    def complete(self, name: str, seen: tuple = ()) -> bool:
        """Return True when the function is complete by the rules of the README."""
        entry = self.funcs.get(name)
        if entry is None or name in seen:
            return False
        kind = entry.get("kind")
        if kind == "same-as":
            return self.complete(entry.get("of", ""), (*seen, name))
        if kind in ("definition", "derived"):
            body = self.section(name)
            return body is not None and any(m in body for m in PROOF)
        return any(
            r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
            for r in entry.get("refs", [])
        )

    def work_read(self, key: str) -> str:
        """Return the strongest read state of a work in the register."""
        best = "none"
        for entry in self.funcs.values():
            for r in entry.get("refs", []):
                if r.get("work") == key and RANK.get(r.get("read"), 0) > RANK[best]:
                    best = r["read"]
        return best


def check_method(reg: Register, name: str, entry: dict) -> list[str]:
    """Check the method pointer of one entry."""
    path, _, anchor = entry.get("method", "").partition("#")
    errs = []
    if not path or reg.section(name) is None:
        where = path or "docs/methods/<module>.md"
        errs.append(
            f"{name}: method heading missing; write `## {name}` in {where} and set "
            f'method = "docs/methods/<module>.md#{slug(name)}"'
        )
    if anchor == "" and path:
        errs.append(f"{name}: method has no #heading")
    return errs


def check_ref(reg: Register, name: str, ref: dict) -> list[str]:
    """Check one ref of one entry."""
    errs = []
    work = ref.get("work")
    if work not in reg.works:
        errs.append(f"{name}: ref names work {work!r}, which is not in works.toml")
    if ref.get("read") not in RANK:
        errs.append(f"{name}: ref read must be direct, via or none")
    if ref.get("role") not in ROLES:
        errs.append(f"{name}: ref role must be one of {sorted(ROLES)}")
    if ref.get("read") == "via" and ref.get("via") not in reg.works:
        errs.append(f"{name}: read = via needs `via` = the key of the work that was read")
    if ref.get("read") in ("direct", "via") and ref.get("locator") in (None, "", "missing"):
        errs.append(f"{name}: a direct or via ref needs a locator (what was read)")
    return errs


def check_entry(reg: Register, name: str, entry: dict, src_text: str) -> list[str]:
    """Check one entry of functions.toml against src/, the works and the gap list."""
    errs = []
    base = name.rpartition("::")[2]
    if base != "*" and name not in reg.public and f"fn {base}" not in src_text:
        errs.append(f"{name}: no such function in src/; remove the entry")
    kind = entry.get("kind")
    if kind not in KINDS:
        errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as":
        if entry.get("of") not in reg.funcs:
            errs.append(f"{name}: same-as needs `of` = the name of an entry")
    else:
        errs.extend(check_method(reg, name, entry))
    for ref in entry.get("refs", []):
        errs.extend(check_ref(reg, name, ref))
    done = reg.complete(name)
    if done and name in reg.gaps:
        errs.append(f"{name}: complete, so remove it from {GAP_FILE}")
    if not done and name not in reg.gaps:
        errs.append(f"{name}: not complete; add `name<TAB>reason` to {GAP_FILE}")
    return errs


def check_gaps(reg: Register) -> list[str]:
    """Check the gap list and first-gaps.txt."""
    errs = []
    for name, reason in sorted(reg.gaps.items()):
        if name not in reg.public and name not in reg.funcs:
            errs.append(f"{name}: gap name does not exist in src/")
        if name not in reg.first:
            errs.append(f"{name}: gap name is not in first-gaps.txt (the list only gets shorter)")
        if not reason:
            errs.append(f"{name}: a gap line needs a reason after the tab")
    errs.extend(
        f"{n}: name in first-gaps.txt does not exist in src/"
        for n in sorted(reg.first - set(reg.public))
    )
    return errs


def check(reg: Register) -> list[str]:
    """Return the list of problems; empty when the register is right."""
    src_text = "".join(read(p) for p in (reg.root / "src").glob("*.rs"))
    errs = [
        f"{name}: public function has no entry; add it to docs/bibliography/functions.toml "
        f"or add `name<TAB>reason` to {GAP_FILE} and docs/bibliography/first-gaps.txt"
        for name in sorted(reg.public)
        if name not in reg.funcs and name not in reg.gaps
    ]
    for name, entry in sorted(reg.funcs.items()):
        errs.extend(check_entry(reg, name, entry, src_text))
    errs.extend(check_gaps(reg))
    errs.extend(check_specs(reg))
    errs.extend(
        f"{path}: differs from the output of --write; "
        "run `python3 -I tools/bibliography.py --write`"
        for path, text in sorted(render(reg).items())
        if read(reg.root / path) != text
    )
    return errs


def check_block(reg: Register, spec: str, block: dict) -> list[str]:
    """Check one citation block of a spec."""
    work = block.get("work")
    if work is None:
        return []
    if work not in reg.works:
        return [f"{spec}: citation work {work!r} is not in works.toml"]
    if RANK.get(block.get("read", "none"), 0) > RANK[reg.work_read(work)]:
        return [f"{spec}: read of {work} says more than the register"]
    return []


def check_specs(reg: Register) -> list[str]:
    """Check the `work:` keys of the spec citations."""
    errs = []
    for p in sorted((reg.root / "spec").glob("*.yaml")):
        block: dict[str, str] = {}
        for line in (*read(p).splitlines(), "  - end:"):
            if re.match(r"\s*- \w+:", line):
                errs.extend(check_block(reg, f"spec/{p.name}", block))
                block = {}
            m = re.match(r"\s*(?:- )?(work|read):\s*(\S+)", line)
            if m:
                block[m.group(1)] = m.group(2).strip('"')
    return errs


def short(work: dict) -> str:
    """Return `Author (year)` for a work."""
    authors = [a.split(",")[0] for a in work.get("authors", [])]
    who = f"{authors[0]} et al." if len(authors) > 2 else " and ".join(authors)
    return f"{who} ({work.get('year')})"


def full(work: dict) -> str:
    """Return the full reference of a work."""
    names = ", ".join(work.get("authors", []))
    parts = [f"{names} ({work.get('year')}), {work.get('title')}"]
    parts.extend(str(work[k]) for k in ("container", "publisher", "edition") if work.get(k))
    vol = work.get("volume")
    if vol:
        parts.append(f"{vol}({work['issue']})" if work.get("issue") else str(vol))
    if work.get("pages"):
        parts.append(f"pages {work['pages']}")
    if work.get("doi"):
        parts.append(f"doi:{work['doi']}")
    return ", ".join(parts)


def state(ref: dict, reg: Register) -> str:
    """Return the read state of a ref in plain words."""
    if ref.get("read") == "direct":
        return "read directly"
    if ref.get("read") == "via":
        return f"read through {short(reg.works.get(ref.get('via'), {}))}"
    return "not read; only the publication data were checked"


def sources_line(reg: Register, name: str) -> str:
    """Return the text of the Sources line of a function."""
    entry = reg.funcs.get(name)
    if entry is None:
        return f"not yet recorded ({reg.gaps.get(name, 'no entry')})"
    if entry.get("kind") == "same-as":
        status = "complete" if reg.complete(name) else "open gap"
        return f"same method as `{entry['of']}`; {status}"
    parts = [f"[method note]({URL}{entry['method']})"]
    parts.extend(
        f"{short(reg.works.get(r.get('work'), {}))}, {r['role']}, {state(r, reg)}"
        for r in entry.get("refs", [])
    )
    gap = reg.gaps.get(name, f"see {GAP_FILE}")
    parts.append("complete" if reg.complete(name) else f"open gap: {gap}")
    return "; ".join(parts)


def bib(reg: Register) -> str:
    """Return works.bib."""
    out = ["% Written by tools/bibliography.py from works.toml. Do not edit by hand.\n"]
    for key, w in reg.works.items():
        container = "journal" if w.get("kind") == "paper" else "howpublished"
        fields = [
            ("author", " and ".join(w.get("authors", []))),
            ("title", w.get("title")),
            ("year", w.get("year")),
            (container, w.get("container")),
            ("volume", w.get("volume")),
            ("number", w.get("issue")),
            ("pages", w.get("pages", "")),
            ("publisher", w.get("publisher")),
            ("edition", w.get("edition")),
            ("doi", w.get("doi")),
            ("url", w.get("url")),
            ("note", f"checked: {w.get('checked', 'no')}"),
        ]
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields if v not in (None, ""))
        out.append(f"@{BIB.get(w.get('kind'), 'misc')}{{{key},\n{body}\n}}\n")
    return "\n".join(out)


def page(reg: Register) -> str:
    """Return docs/pages/bibliography.md."""
    out = [
        "# Sources and methods\n",
        (
            "Written by `tools/bibliography.py`. Each work, the functions that use it, "
            "and whether anybody read it.\n"
        ),
    ]
    for key, w in reg.works.items():
        out.append(
            f"## {key}\n\n{full(w)}\n\nPublication data checked: {w.get('checked', 'no')}.\n"
        )
        used = [
            f"- `{name}`: {r['role']}, locator {r.get('locator')}, {state(r, reg)}"
            for name, e in sorted(reg.funcs.items())
            for r in e.get("refs", [])
            if r.get("work") == key
        ]
        out.extend(("\n".join(used) if used else "No function uses this work yet.", ""))
    return "\n".join(out) + "\n"


def quote_camel(text: str) -> str:
    """Put a name such as McKay in backticks, as the doc lint wants for a CamelCase word."""
    return re.sub(r"\b([A-Z][a-z]+[A-Z]\w*)\b", r"`\1`", text)


def doc_block(reg: Register, name: str) -> list[str]:
    """Return the `# References` lines of a function."""
    entry = reg.funcs[name]
    lines = ["/// # References", "///"]
    if entry.get("kind") == "same-as":
        lines.append(f"/// - Same method as [`{entry['of']}`].")
    else:
        lines.append(f"/// - Method note: <{URL}{entry['method']}>")
        for r in entry.get("refs", []):
            ref = quote_camel(full(reg.works.get(r.get("work"), {})))
            lines.append(f"/// - {ref} ({r['role']}; {state(r, reg)}).")
    gap = reg.gaps.get(name, f"see {GAP_FILE}")
    status = "complete" if reg.complete(name) else f"open gap, {gap}"
    lines.append(f"/// - Status: {status}.")
    return lines


def put_docs(reg: Register, text: str) -> str:
    """Return the source text with the References section of each entry."""
    lines = text.split("\n")
    i = 0
    while i < len(lines):
        m = re.match(r"^pub (?:const )?fn (\w+)", lines[i])
        if not (m and m.group(1) in reg.funcs):
            i += 1
            continue
        j = i - 1
        while j >= 0 and lines[j].lstrip().startswith("#["):
            j -= 1
        last = j
        k = last
        while k >= 0 and lines[k].startswith("///"):
            k -= 1
        start = next((x for x in range(k + 1, last + 1) if lines[x] == "/// # References"), None)
        if start is not None:
            del lines[start : last + 1]
            i -= last + 1 - start
            last = start - 1
        block = doc_block(reg, m.group(1))
        if lines[last].strip() != "///":
            block = ["///", *block]
        lines[last + 1 : last + 1] = block
        i += len(block) + 1
    return "\n".join(lines)


def put_sources(reg: Register, text: str) -> str:
    """Return functions.md with a Sources line in each function section."""
    parts = re.split(r"(?m)^(### `(\w+)`\n)", text)
    out = [parts[0]]
    for i in range(1, len(parts), 3):
        head, name, body = parts[i], parts[i + 1], parts[i + 2]
        body = re.sub(r"(?m)^\*\*Sources:\*\*.*\n\n?", "", body)
        first, _, rest = body.partition("\n\n")
        if name in reg.public and first.strip():
            body = f"{first}\n\n**Sources:** {sources_line(reg, name)}\n\n{rest}"
        out += [head, body]
    return "".join(out)


def readme(reg: Register, text: str) -> str:
    """Return README.md with the line of true counts."""
    total = len(reg.public)
    done = sum(1 for n in reg.public if reg.complete(n))
    line = (
        f"Sources and methods: {done} of {total} public functions have a complete source "
        f"or derivation; {total - done} are open gaps, listed in "
        f"[docs/missing-citations.txt](https://github.com/ricemath/ricemath-sampling/blob/main/docs/missing-citations.txt). Each work and what it "
        f"supports: [docs/pages/bibliography.md](https://github.com/ricemath/ricemath-sampling/blob/main/docs/pages/bibliography.md)."
    )
    block = f"{START}\n{line}\n{END}"
    if START in text:
        pattern = re.escape(START) + r".*?" + re.escape(END)
        return re.sub(pattern, lambda _: block, text, flags=re.DOTALL)
    return re.sub(r"(?m)^(## Sources\n)", lambda m: f"{m.group(1)}\n{block}\n", text, count=1)


def render(reg: Register) -> dict[str, str]:
    """Return every written file: path to text."""
    out = {"docs/bibliography/works.bib": bib(reg), "docs/pages/bibliography.md": page(reg)}
    for p in sorted((reg.root / "src").glob("*.rs")):
        out[f"src/{p.name}"] = put_docs(reg, read(p))
    fp = reg.root / "docs/pages/functions.md"
    if fp.exists():
        out["docs/pages/functions.md"] = put_sources(reg, read(fp))
    rp = reg.root / "README.md"
    if rp.exists():
        out["README.md"] = readme(reg, read(rp))
    return out


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser(description=(__doc__ or "bibliography").splitlines()[0])
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    args = ap.parse_args(argv)
    reg = Register(Path(args.root))
    if args.write:
        for path, text in render(reg).items():
            target = reg.root / path
            if read(target) != text:
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text, encoding="utf-8")
        return 0
    if args.check:
        errs = check(reg)
        for e in errs:
            print(f"bibliography: {e}")
        if not errs:
            print("bibliography: ok")
        return 1 if errs else 0
    ap.error("use --check or --write")
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
