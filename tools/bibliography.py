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


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8") if path.exists() else ""


def toml_of(path: Path) -> dict:
    return tomllib.loads(read(path)) if path.exists() else {}


def pairs(path: Path) -> dict[str, str]:
    out = {}
    for line in read(path).splitlines():
        if line.strip() and not line.startswith("#"):
            name, _, reason = line.partition("\t")
            out[name.strip()] = reason.strip()
    return out


def slug(heading: str) -> str:
    text = re.sub(r"[^\w\- ]", "", heading.strip().lower())
    return text.replace(" ", "-")


def sections(text: str) -> dict[str, str]:
    """Map the slug of each `## heading` to the text of its section."""
    found: dict[str, str] = {}
    parts = re.split(r"^## (.+)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts) - 1, 2):
        found[slug(parts[i])] = parts[i + 1]
    return found


class Register:
    def __init__(self, root: Path):
        self.root = root
        self.works = toml_of(root / "docs/bibliography/works.toml")
        self.funcs = toml_of(root / "docs/bibliography/functions.toml")
        self.gaps = pairs(root / "docs/missing-citations.txt")
        self.first = set(pairs(root / "docs/bibliography/first-gaps.txt"))
        self.public: dict[str, str] = {}
        for p in sorted((root / "src").glob("*.rs")):
            for name in FN_RE.findall(read(p)):
                self.public[name] = p.stem

    def section(self, name: str) -> str | None:
        method = self.funcs.get(name, {}).get("method", "")
        path, _, anchor = method.partition("#")
        text = sections(read(self.root / path)) if path else {}
        return text.get(anchor)

    def complete(self, name: str, seen: tuple = ()) -> bool:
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
        best = "none"
        for entry in self.funcs.values():
            for r in entry.get("refs", []):
                if r.get("work") == key and RANK.get(r.get("read"), 0) > RANK[best]:
                    best = r["read"]
        return best


def check(reg: Register) -> list[str]:
    errs = []
    names = set(reg.public)
    src_text = "".join(read(p) for p in (reg.root / "src").glob("*.rs"))
    for name in sorted(names):
        if name not in reg.funcs and name not in reg.gaps:
            errs.append(
                f"{name}: public function has no entry; add it to docs/bibliography/functions.toml "
                "or add `name<TAB>reason` to docs/missing-citations.txt and docs/bibliography/first-gaps.txt"
            )
    for name, entry in sorted(reg.funcs.items()):
        base = name.split("::")[-1]
        if base != "*" and name not in names and f"fn {base}" not in src_text:
            errs.append(f"{name}: no such function in src/; remove the entry")
        kind = entry.get("kind")
        if kind not in KINDS:
            errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if entry.get("of") not in reg.funcs:
                errs.append(f"{name}: same-as needs `of` = the name of an entry")
        else:
            method = entry.get("method", "")
            path, _, anchor = method.partition("#")
            if not path or reg.section(name) is None:
                errs.append(
                    f'{name}: method heading missing; write `## {name}` in {path or "docs/methods/<module>.md"} and set method = "docs/methods/<module>.md#{slug(name)}"'
                )
            if anchor == "" and path:
                errs.append(f"{name}: method has no #heading")
        for ref in entry.get("refs", []):
            work = ref.get("work")
            if work not in reg.works:
                errs.append(
                    f"{name}: ref names work {work!r}, which is not in docs/bibliography/works.toml"
                )
            if ref.get("read") not in RANK:
                errs.append(f"{name}: ref read must be direct, via or none")
            if ref.get("role") not in ROLES:
                errs.append(f"{name}: ref role must be one of {sorted(ROLES)}")
            if ref.get("read") == "via" and ref.get("via") not in reg.works:
                errs.append(f"{name}: read = via needs `via` = the key of the work that was read")
            if ref.get("read") in ("direct", "via") and ref.get("locator") in (None, "", "missing"):
                errs.append(
                    f"{name}: a direct or via ref needs a locator (page, section or equation that was read)"
                )
        done = reg.complete(name)
        if done and name in reg.gaps:
            errs.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
        if not done and name not in reg.gaps:
            errs.append(
                f"{name}: not complete; add `name<TAB>reason` to docs/missing-citations.txt"
            )
    for name, reason in sorted(reg.gaps.items()):
        if name not in names and name not in reg.funcs:
            errs.append(f"{name}: gap name does not exist in src/")
        if name not in reg.first:
            errs.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt (the list only gets shorter)"
            )
        if not reason:
            errs.append(f"{name}: a gap line needs a reason after the tab")
    for name in sorted(reg.first - names):
        errs.append(f"{name}: name in first-gaps.txt does not exist in src/")
    errs += check_specs(reg)
    for path, text in sorted(render(reg).items()):
        if read(reg.root / path) != text:
            errs.append(
                f"{path}: differs from the output of --write; run `python3 -I tools/bibliography.py --write`"
            )
    return errs


def check_specs(reg: Register) -> list[str]:
    errs = []
    for p in sorted((reg.root / "spec").glob("*.yaml")):
        block = {}
        for line in read(p).splitlines() + ["  - end:"]:
            if re.match(r"\s*- \w+:", line):
                work = block.get("work")
                if work is not None:
                    if work not in reg.works:
                        errs.append(f"spec/{p.name}: citation work {work!r} is not in works.toml")
                    elif RANK.get(block.get("read", "none"), 0) > RANK[reg.work_read(work)]:
                        errs.append(f"spec/{p.name}: read of {work} says more than the register")
                block = {}
            m = re.match(r"\s*(?:- )?(work|read):\s*(\S+)", line)
            if m:
                block[m.group(1)] = m.group(2).strip('"')
    return errs


def short(work: dict) -> str:
    authors = [a.split(",")[0] for a in work.get("authors", [])]
    who = (
        authors[0]
        if len(authors) == 1
        else (" and ".join(authors) if len(authors) == 2 else f"{authors[0]} et al.")
    )
    return f"{who} ({work.get('year')})"


def full(work: dict) -> str:
    parts = [f"{', '.join(work.get('authors', []))} ({work.get('year')}), {work.get('title')}"]
    for key in ("container", "publisher", "edition"):
        if work.get(key):
            parts.append(str(work[key]))
    vol = work.get("volume")
    if vol:
        parts.append(f"{vol}({work['issue']})" if work.get("issue") else str(vol))
    if work.get("pages"):
        parts.append(f"pages {work['pages']}")
    if work.get("doi"):
        parts.append(f"doi:{work['doi']}")
    return ", ".join(parts)


def state(ref: dict, reg: Register) -> str:
    if ref.get("read") == "direct":
        return "read directly"
    if ref.get("read") == "via":
        return f"read through {short(reg.works[ref['via']])}"
    return "not read; only the publication data were checked"


def sources_line(reg: Register, name: str) -> str:
    entry = reg.funcs.get(name)
    if entry is None:
        return f"not yet recorded ({reg.gaps.get(name, 'no entry')})"
    if entry.get("kind") == "same-as":
        return f"same method as `{entry['of']}`; {'complete' if reg.complete(name) else 'open gap'}"
    parts = [f"[method note]({URL}{entry['method']})"]
    for ref in entry.get("refs", []):
        parts.append(f"{short(reg.works[ref['work']])}, {ref['role']}, {state(ref, reg)}")
    parts.append(
        "complete"
        if reg.complete(name)
        else f"open gap: {reg.gaps.get(name, 'see docs/missing-citations.txt')}"
    )
    return "; ".join(parts)


def bib(reg: Register) -> str:
    out = ["% Written by tools/bibliography.py from works.toml. Do not edit by hand.\n"]
    for key, w in reg.works.items():
        fields = [
            ("author", " and ".join(w.get("authors", []))),
            ("title", w.get("title")),
            ("year", w.get("year")),
            (
                "journal" if w.get("kind") == "paper" else "booktitle" if False else "howpublished",
                w.get("container"),
            ),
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
    out = [
        "# Sources and methods\n",
        "Written by `tools/bibliography.py`. Each work, the functions that use it, and whether anybody read it.\n",
    ]
    for key, w in reg.works.items():
        out.append(
            f"## {key}\n\n{full(w)}\n\nPublication data checked: {w.get('checked', 'no')}.\n"
        )
        used = []
        for name, e in sorted(reg.funcs.items()):
            for r in e.get("refs", []):
                if r.get("work") == key:
                    used.append(
                        f"- `{name}`: {r['role']}, locator {r.get('locator')}, {state(r, reg)}"
                    )
        out.append("\n".join(used) if used else "No function uses this work yet.")
        out.append("")
    return "\n".join(out) + "\n"


def doc_block(reg: Register, name: str) -> list[str]:
    entry = reg.funcs[name]
    lines = ["/// # References", "///"]
    if entry.get("kind") == "same-as":
        lines.append(f"/// - Same method as [`{entry['of']}`].")
    else:
        lines.append(f"/// - Method note: <{URL}{entry['method']}>")
        for ref in entry.get("refs", []):
            lines.append(
                f"/// - {full(reg.works[ref['work']])} ({ref['role']}; {state(ref, reg)})."
            )
    status = (
        "complete"
        if reg.complete(name)
        else f"open gap, {reg.gaps.get(name, 'see docs/missing-citations.txt')}"
    )
    lines.append(f"/// - Status: {status}.")
    return lines


def put_docs(reg: Register, text: str) -> str:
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
    out = []
    parts = re.split(r"(?m)^(### `(\w+)`\n)", text)
    out.append(parts[0])
    for i in range(1, len(parts), 3):
        head, name, body = parts[i], parts[i + 1], parts[i + 2]
        body = re.sub(r"(?m)^\*\*Sources:\*\*.*\n\n?", "", body)
        if name in reg.public:
            first, _, rest = body.partition("\n\n")
            body = (
                f"{first}\n\n**Sources:** {sources_line(reg, name)}\n\n{rest}"
                if first.strip()
                else body
            )
        out += [head, body]
    return "".join(out)


def readme(reg: Register, text: str) -> str:
    total = len(reg.public)
    done = sum(1 for n in reg.public if reg.complete(n))
    line = (
        f"Sources and methods: {done} of {total} public functions have a complete source or derivation; "
        f"{total - done} are open gaps, listed in [docs/missing-citations.txt](docs/missing-citations.txt). "
        f"Each work and what it supports: [docs/pages/bibliography.md](docs/pages/bibliography.md)."
    )
    block = f"{START}\n{line}\n{END}"
    if START in text:
        return re.sub(re.escape(START) + r".*?" + re.escape(END), lambda _: block, text, flags=re.DOTALL)
    return re.sub(r"(?m)^(## Sources\n)", lambda m: f"{m.group(1)}\n{block}\n", text, count=1)


def render(reg: Register) -> dict[str, str]:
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
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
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
