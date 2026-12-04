import { readFileSync } from "node:fs";

/** One `R` line of the results file: slots are raw 64-bit patterns. */
export interface ResultLine {
  readonly type: string;
  readonly name: string;
  readonly variant: string;
  readonly args: readonly bigint[];
  readonly out: readonly bigint[];
  readonly status: number;
}

/** A hex list of 16-digit slots; a `-` field is an empty list and is never parsed as hex. */
const slots = (field: string): bigint[] =>
  field === "-" || field === "" ? [] : field.split(",").map((h): bigint => BigInt(`0x${h}`));

/** Read the `R` lines of the results file and the count of its `END` line. */
export function readResults(path: string): { lines: ResultLine[]; end: number } {
  const lines: ResultLine[] = [];
  let end = -1;
  for (const text of readFileSync(path, "utf8").split("\n")) {
    const f = text.split(" ");
    if (f[0] === "END") end = Number(f[1]);
    if (f[0] !== "R" || f.length < 8) continue;
    const [, type = "", name = "", variant = "", args = "-", out = "-", status = "0"] = f;
    lines.push({ type, name, variant, args: slots(args), out: slots(out), status: Number(status) });
  }
  return { lines, end };
}

/** Read the data rows of a fixture file: `#` lines and the header are skipped, fields split at tabs. */
export function readFixture(path: string): string[][] {
  const url = new URL(`../../../${path}`, import.meta.url);
  const rows = readFileSync(url, "utf8").split("\n");
  return rows
    .filter((l): boolean => l !== "" && !l.startsWith("#"))
    .map((l): string[] => l.split("\t"))
    .slice(1);
}

/** The f64 that has the given bit pattern. */
export function bitsToNumber(bits: bigint): number {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, bits);
  return view.getFloat64(0);
}
