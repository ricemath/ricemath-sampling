# Source register

Every public function shows where its method comes from and how it works inside. A gap stays visible until it is
closed. The same form is used in every ricemath library; the website reads these files.

| File | Content |
|---|---|
| `works.toml` | One table for each work, `[brent1973]` (first author and year): `kind` (paper, book, standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the publication data were checked and the date, or "no". |
| `functions.toml` | One table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`, `refs` = list of `{work, locator, read, via, role}`, `note`. |
| `../methods/<module>.md` | A section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps that the code does, the range and errors, the derivation or the source. |
| `../missing-citations.txt` | `name<TAB>reason`, one line for each function that is not complete. |
| `first-gaps.txt` | The names at the start of the work. It only gets shorter. |
| `works.bib`, `../pages/bibliography.md` | Written by `tools/bibliography.py --write`. Do not edit. |

`kind`: `published` (a correlation or standard), `textbook`, `derived` (this repository derives it), `definition`
(a definition or simple helper), `algorithm`, `constants`, `same-as` (a bulk, `_u`, `_into` or typed form; `of` =
the plain function; no refs).

`read`: `direct`, `via` (then `via` = the key of the work that was read) or `none`. `role`: `formula`, `algorithm`,
`constants`, `range` or `see-also`. A work that nobody read has `read = "none"` and `locator = "missing"`. The
Crossref check proves the publication data only, not that the work was read.

A function is complete when it is: `definition` or `derived`, with its section holding a line that starts with
`**Definition.**` or `**Derivation.**` (a full derivation from stated starting equations); or another kind with one
ref that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be
derived.

Commands: `python3 -I tools/bibliography.py --check` (in the gate) and `--write`. The check fails when a public
function has no entry and is not in the gap list; a complete function is in the gap list; a gap name is not in
`first-gaps.txt`; a name does not exist in `src/`; a ref names no work; `via` or a heading is missing; a direct or
via ref has no locator; a spec citation with `work: <key>` says more than the register; or a written file differs
from the output of `--write`.

Paid standards (ISO, IEC, ASTM and others) are not read or used (owner decision of 2026-12-25, `AGENTS.md`). No
function of the parts done so far has only a paid standard as its source.
