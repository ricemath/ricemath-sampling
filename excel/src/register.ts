import { load } from "../../wasm/js/sampling.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as fn from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, implementation: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const functions = Object.fromEntries(
  Object.entries(fn).map(([name, implementation]) => [name.toUpperCase(), implementation]),
);

Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("sampling.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Cannot load sampling.wasm: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message): Error => {
    const codes = {
      "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
      "#N/A": CustomFunctions.ErrorCode.notAvailable,
      "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
    };
    return new CustomFunctions.Error(codes[code], message);
  });
  for (const [id, implementation] of Object.entries(functions)) {
    CustomFunctions.associate(id, implementation);
  }
});
