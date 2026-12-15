import * as sampling from "../src/functions.ts";

/** The sheet of the page examples: A1:H8 holds the four example words again and again. */
const WORDS = [2 ** 63, 2 ** 62, 2 ** 61, 2 ** 60];
export const sheet: number[][] = Array.from({ length: 8 }, (): number[] =>
  Array.from({ length: 8 }, (_, column): number => WORDS[column % 4] ?? 0),
);

const splitTop = (text: string): string[] => {
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (c === "{" || c === "(") depth++;
    if (c === "}" || c === ")") depth--;
    if (c === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts.map((p): string => p.trim());
};

const parseArg = (text: string): number | number[][] => {
  if (text === "A1:H8") return sheet;
  if (text.startsWith("{")) return [splitTop(text.slice(1, -1)).map(Number)];
  return Number(text);
};

const flatten = (value: unknown): unknown[] =>
  Array.isArray(value) ? value.flatMap(flatten) : [value];

/** Format like the C format %.12g. */
export const g12 = (x: number): string => {
  if (x === 0) return "0";
  const [mantissa = "", e = "0"] = x.toExponential(11).split("e");
  const exponent = Number(e);
  if (exponent < -4 || exponent >= 12) {
    const m = mantissa.includes(".") ? mantissa.replace(/\.?0+$/, "") : mantissa;
    return `${m}e${exponent < 0 ? "-" : "+"}${String(Math.abs(exponent)).padStart(2, "0")}`;
  }
  const fixed = x.toFixed(Math.max(0, 11 - exponent));
  return fixed.includes(".") ? fixed.replace(/\.?0+$/, "") : fixed;
};

export const show = (value: unknown): string => {
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  if (typeof value === "number") return g12(value);
  return String(value);
};

type Outcome = { values: unknown[] } | { code: string; message: string };

/** Run a formula such as =SAMPLING.EXPONENTIAL(2,A1:H8) through the add-in code. */
export function evaluate(formula: string): Outcome {
  const match = /^=SAMPLING\.([A-Z_0-9]+)\((.*)\)$/.exec(formula);
  if (!match?.[1]) throw new Error(`not a formula: ${formula}`);
  const fn = (sampling as unknown as Record<string, (...a: unknown[]) => unknown>)[
    match[1].toLowerCase()
  ];
  if (!fn) throw new Error(`no function ${match[1]}`);
  const args = match[2] === "" ? [] : splitTop(match[2] ?? "").map(parseArg);
  try {
    return { values: flatten(fn(...args)) };
  } catch (error) {
    if (!(error instanceof Error) || !("code" in error) || typeof error.code !== "string") {
      throw error;
    }
    return { code: error.code, message: error.message };
  }
}

export const line = (formula: string): string => {
  const r = evaluate(formula);
  return "values" in r
    ? `${formula} | ${r.values.map(show).join(" ")}`
    : `${formula} | ${r.code}; ${r.message}`;
};
