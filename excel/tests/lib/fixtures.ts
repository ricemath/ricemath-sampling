import { readFileSync } from "node:fs";

/** One `R` line of the results file: slots are raw 64-bit patterns. */
export interface ResultLine {
  readonly type: string;
  readonly name: string;
  readonly variant: string;
  readonly args: readonly bigint[];
  readonly out: readonly bigint[];
  readonly status: number;
  readonly field: string;
}

/** Fixture files of the repository, with the flag of the `f32` files. */
export const FIXTURE_FILES: readonly (readonly [string, boolean])[] = [
  ["tests/fixtures/integers.tsv", false],
  ["tests/fixtures/values.tsv", false],
  ["tests/fixtures/values_f32.tsv", true],
  ["tests/data/alias_float.tsv", false],
  ["tests/data/dirichlet.tsv", false],
  ["tests/data/dirichlet_f32.tsv", true],
  ["tests/data/hypergeometric.tsv", false],
  ["tests/data/multinomial.tsv", false],
  ["tests/data/multivariate_normal.tsv", false],
  ["tests/data/multivariate_normal_f32.tsv", true],
  ["tests/data/normal_truncated.tsv", false],
  ["tests/data/normal_truncated_f32.tsv", true],
  ["tests/data/poisson_binomial.tsv", false],
  ["tests/data/reservoir_skip.tsv", false],
  ["tests/data/sphere.tsv", false],
  ["tests/data/sphere_f32.tsv", true],
  ["tests/data/stratified_grid.tsv", false],
  ["tests/data/stratified_grid_f32.tsv", true],
];

/** A hex list of 16-digit slots; a `-` field is an empty list and is never parsed as hex. */
function slots(field: string): bigint[] {
  return field === "-" || field === "" ? [] : field.split(",").map((h): bigint => BigInt(`0x${h}`));
}

/** Read the `R` lines of the results file and the count of its `END` line. */
export function readResults(path: string): { lines: ResultLine[]; end: number } {
  const lines: ResultLine[] = [];
  let end = -1;
  for (const text of readFileSync(path, "utf8").split("\n")) {
    const f = text.split(" ");
    if (f[0] === "END") end = Number(f[1]);
    if (f[0] !== "R" || f.length < 8) continue;
    const [, type = "", name = "", variant = "", args = "-", out = "-", status = "0", field = "-"] = f;
    lines.push({
      type,
      name,
      variant,
      args: slots(args),
      out: slots(out),
      status: Number(status),
      field: field === "-" ? "" : field,
    });
  }
  return { lines, end };
}

/** Read the data rows of a fixture file: `#` lines and the header are skipped, fields split at tabs. */
export function readFixture(path: string): string[][] {
  const rows = readFileSync(new URL(`../../../${path}`, import.meta.url), "utf8")
    .split("\n")
    .filter((l): boolean => l !== "" && !l.startsWith("#"))
    .map((l): string[] => l.split("\t"));
  return rows.slice(1);
}

/** The f64 that has the given bit pattern. */
export function bitsToNumber(bits: bigint): number {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, bits);
  return view.getFloat64(0);
}
