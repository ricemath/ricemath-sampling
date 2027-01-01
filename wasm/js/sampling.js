// @generated number-form sections by tools/gen_wasm_number_forms.py; remaining wrapper is maintained here.
// JavaScript wrapper of the ricemath sampling WebAssembly module (see docs/wasm.md).
// The wrapper computes nothing: every number comes from the module.

/** Status kinds of the C library, and the code of a malformed call. */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NO_CONVERGENCE: 3, NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100,
});

/** Error of a failed call. */
export class SamplingError extends Error {
  /**
   * @param {number} status Full status code of the call.
   * @param {string} input Name of the core argument in error, or an empty string.
   * @param {string} reason Reason text of the detail record.
   */
  constructor(status, input, reason) {
    const kind = status === STATUS.BAD_CALL ? status : status & 0xff;
    const code = (Object.entries(STATUS).find(([, v]) => v === kind) ?? ['UNKNOWN_ERROR'])[0].toLowerCase();
    super(`${code}${input ? ` (${input})` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'SamplingError';
    /** @type {number} */ this.status = status;
    /** @type {string} */ this.code = code;
    /** @type {string} */ this.input = input;
    /** @type {string} */ this.reason = reason;
  }
}

const LIST = 'R';
// Argument spec: `name` is an f64 slot, `:U` a u64 slot (BigInt), `[name]` a counted list,
// `name...` the rest of the slots, `R` the random words (BigInt array).
// Result spec: `x` f64, `u` u64 (BigInt), `*` a vector; fields `name:kind` make an object.
/** @type {ReadonlyArray<readonly [string, string, string, string]>} member, function, arguments, result */
const TABLE = [
  ['standardNormal', 'standard_normal', 'R', 'x'],
  ['normal', 'normal', 'mean standard_deviation R', 'x'],
  ['normalTail', 'normal_tail', 'a R', 'x'],
  ['exponential', 'exponential', 'rate R', 'x'],
  ['weibull', 'weibull', 'shape scale R', 'x'],
  ['gumbel', 'gumbel', 'location scale R', 'x'],
  ['logistic', 'logistic', 'location scale R', 'x'],
  ['cauchy', 'cauchy', 'location scale R', 'x'],
  ['pareto', 'pareto', 'shape scale R', 'x'],
  ['gamma', 'gamma', 'shape scale R', 'x'],
  ['beta', 'beta', 'a b R', 'x'],
  ['chiSquared', 'chi_squared', 'degrees_of_freedom R', 'x'],
  ['studentT', 'student_t', 'degrees_of_freedom R', 'x'],
  ['uniformFine', 'uniform_fine', 'R', 'x'],
  ['uniformOpen', 'uniform_open', 'bits:U', 'x'],
  ['bernoulli', 'bernoulli', 'p R', 'x'],
  ['geometric', 'geometric', 'p R', 'u'],
  ['bernoulliRatio', 'bernoulli_ratio', 'numerator:U denominator:U R', 'x'],
  ['uniformBelow', 'uniform_below', 'n:U R', 'u'],
  ['shuffle', 'shuffle', '[items:U] R', 'u*'],
  ['chooseSorted', 'choose_sorted', 'n:U count R', 'u*'],
  ['reservoirOffer', 'reservoir_offer', '[items:U] seen:U item:U R', 'items:u* seen:u'],
  ['weightedReservoirOffer', 'weighted_reservoir_offer', '[items:U] [keys] len item:U weight R', 'items:u* keys:x* len:x'],
  ['aliasBuild', 'alias_build', 'weights:U...', 'total:u threshold:u* alias:x* work:x*'],
  ['aliasSample', 'alias_sample', '[threshold:U] [alias] total:U R', 'x'],
  ['stratified', 'stratified', 'count R', 'x*'],
  ['latinHypercube', 'latin_hypercube', 'n count R', 'x*'],
  ['aliasWeightsFromFloat', 'alias_weights_from_float', 'weights...', 'lost:x scaled:u*'],
  ['aliasBuildFloat', 'alias_build_float', 'weights...', 'total:u scaled:u* threshold:u* alias:x* work:x*'],
  ['poisson', 'poisson', 'mean R', 'u'],
  ['binomial', 'binomial', 'n:U p R', 'u'],
  ['hypergeometric', 'hypergeometric', 'population:U successes:U draws:U R', 'u'],
  ['multinomial', 'multinomial', 'n:U [weights] count R', 'u*'],
  ['dirichlet', 'dirichlet', '[alpha] R', 'x*'],
  ['fisherF', 'fisher_f', 'd1 d2 R', 'x'],
  ['normalTruncated', 'normal_truncated', 'lower upper R', 'x'],
  ['normalBetween', 'normal_between', 'mean std_dev lower upper R', 'x'],
  ['choleskyLower', 'cholesky_lower', '[covariance] n', 'x*'],
  ['multivariateNormal', 'multivariate_normal', '[mean] [lower] count R', 'x*'],
  ['unitSphere', 'unit_sphere', 'count R', 'x*'],
  ['unitBall', 'unit_ball', 'count R', 'x*'],
  ['latinHypercubeCentered', 'latin_hypercube_centered', 'n count R', 'x*'],
  ['jitteredGrid', 'jittered_grid', 'k d R', 'x*'],
  ['reservoirSkipStart', 'reservoir_skip_start', 'k:U R', 'x'],
  ['reservoirSkipNext', 'reservoir_skip_next', 'k:U w R', 'w:x skip:u slot:u'],
  ['vonMises', 'von_mises', 'location concentration R', 'x'],
];

// BEGIN GENERATED NUMBER FORMS
/** @type {ReadonlyArray<readonly [string, string, string, readonly number[]]>} */
const NUMBER_FORMS = [
  ['standardNormalF32', 'standard_normal', 'f32', []],
  ['normalF32', 'normal', 'f32', [0, 1]],
  ['normalTailF32', 'normal_tail', 'f32', [0]],
  ['exponentialF32', 'exponential', 'f32', [0]],
  ['weibullF32', 'weibull', 'f32', [0, 1]],
  ['gumbelF32', 'gumbel', 'f32', [0, 1]],
  ['logisticF32', 'logistic', 'f32', [0, 1]],
  ['cauchyF32', 'cauchy', 'f32', [0, 1]],
  ['paretoF32', 'pareto', 'f32', [0, 1]],
  ['gammaF32', 'gamma', 'f32', [0, 1]],
  ['betaF32', 'beta', 'f32', [0, 1]],
  ['chiSquaredF32', 'chi_squared', 'f32', [0]],
  ['studentTF32', 'student_t', 'f32', [0]],
  ['uniformFineF32', 'uniform_fine', 'f32', []],
  ['uniformOpenF32', 'uniform_open', 'f32', []],
  ['bernoulliF32', 'bernoulli', 'f32', [0]],
  ['geometricF32', 'geometric', 'f32', [0]],
  ['weightedReservoirOfferF32', 'weighted_reservoir_offer', 'f32', [1, 4]],
  ['stratifiedF32', 'stratified', 'f32', []],
  ['latinHypercubeF32', 'latin_hypercube', 'f32', []],
  ['aliasWeightsFromFloatF32', 'alias_weights_from_float', 'f32', [0]],
  ['aliasWeightsFromFloatRatio', 'alias_weights_from_float', 'ratio', [0]],
  ['aliasWeightsFromFloatI64', 'alias_weights_from_float', 'integer', [0]],
  ['aliasBuildFloatF32', 'alias_build_float', 'f32', [0]],
  ['aliasBuildFloatRatio', 'alias_build_float', 'ratio', [0]],
  ['aliasBuildFloatI64', 'alias_build_float', 'integer', [0]],
  ['poissonF32', 'poisson', 'f32', [0]],
  ['binomialF32', 'binomial', 'f32', [1]],
  ['multinomialF32', 'multinomial', 'f32', [1]],
  ['dirichletF32', 'dirichlet', 'f32', [0]],
  ['fisherFF32', 'fisher_f', 'f32', [0, 1]],
  ['normalTruncatedF32', 'normal_truncated', 'f32', [0, 1]],
  ['normalBetweenF32', 'normal_between', 'f32', [0, 1, 2, 3]],
  ['choleskyLowerF32', 'cholesky_lower', 'f32', [0]],
  ['multivariateNormalF32', 'multivariate_normal', 'f32', [0, 1]],
  ['unitSphereF32', 'unit_sphere', 'f32', []],
  ['unitBallF32', 'unit_ball', 'f32', []],
  ['latinHypercubeCenteredF32', 'latin_hypercube_centered', 'f32', []],
  ['jitteredGridF32', 'jittered_grid', 'f32', []],
  ['reservoirSkipStartF32', 'reservoir_skip_start', 'f32', []],
  ['reservoirSkipNextF32', 'reservoir_skip_next', 'f32', [1]],
  ['vonMisesF32', 'von_mises', 'f32', [0, 1]],
  ['latinHypercubeCentredF32', 'latin_hypercube_centered', 'f32', []],
];
// END GENERATED NUMBER FORMS

/** @param {string} reason */
const bad = (reason) => new SamplingError(STATUS.BAD_CALL, '', reason);

/** Validate a signed 64-bit integer before any conversion.
 * @param {unknown} value @returns {bigint}
 */
function integer64(value) {
  if (typeof value !== 'bigint' || value < -(2n ** 63n) || value >= 2n ** 63n) throw bad('expected signed 64-bit bigint');
  return value;
}

/** One rounding for a fraction; refuse an integer that a number cannot hold.
 * @param {unknown} value @param {boolean} integerOnly @returns {number}
 */
function realNumber(value, integerOnly) {
  if (typeof value === 'bigint' || integerOnly) {
    const n = integer64(value);
    const result = Number(n);
    if (BigInt(result) !== n) throw bad('integer cannot be represented exactly as a number');
    return result;
  }
  if (value === null || typeof value !== 'object' || !('num' in value) || !('den' in value)) throw bad('expected bigint or { num, den }');
  const num = integer64(value.num);
  const den = integer64(value.den);
  if (den === 0n) throw bad('denominator must not be zero');
  if (num % den === 0n) {
    const whole = num / den;
    const result = Number(whole);
    if (BigInt(result) !== whole) throw bad('integer cannot be represented exactly as a number');
    return result;
  }
  // Both parts may exceed 53 bits. Round the rational itself, not its parts.
  const negative = (num < 0n) !== (den < 0n);
  const a = num < 0n ? -num : num;
  const b = den < 0n ? -den : den;
  if (a === 0n) return 0;
  let exponent = a.toString(2).length - b.toString(2).length;
  if (exponent >= 0 ? a < (b << BigInt(exponent)) : (a << BigInt(-exponent)) < b) exponent -= 1;
  const shift = 52 - exponent;
  const numerator = shift >= 0 ? a << BigInt(shift) : a;
  const denominator = shift >= 0 ? b : b << BigInt(-shift);
  let significand = numerator / denominator;
  const remainder = numerator % denominator;
  if (2n * remainder > denominator || (2n * remainder === denominator && significand % 2n !== 0n)) significand += 1n;
  const result = Number(significand) * 2 ** (exponent - 52);
  return negative ? -result : result;
}

/**
 * Flatten positional arguments to slots (numbers or BigInts).
 * @param {string} spec
 * @param {readonly unknown[]} args
 */
function slotsOf(spec, args) {
  /** @type {(number | bigint)[]} */
  const out = [];
  /** @param {unknown} v @param {boolean} big */
  const put = (v, big) => {
    if (typeof v !== (big ? 'bigint' : 'number')) throw bad(`expected ${big ? 'bigint' : 'number'}`);
    out.push(/** @type {number | bigint} */ (v));
  };
  const tokens = spec.split(' ');
  if (args.length !== tokens.length) throw bad('wrong number of arguments');
  tokens.forEach((t, i) => {
    const v = args[i];
    const big = t === LIST || t.includes(':U');
    if (t === LIST || t.endsWith('...')) {
      if (!Array.isArray(v)) throw bad('expected array');
      v.forEach((e) => put(e, big));
    } else if (t.startsWith('[')) {
      if (!Array.isArray(v)) throw bad('expected array');
      out.push(v.length);
      v.forEach((e) => put(e, big));
    } else put(v, big);
  });
  return out;
}

/** @typedef {number | bigint | readonly (number | bigint)[]} ResultPart */
/** @typedef {ResultPart | Readonly<Record<string, ResultPart>>} Decoded */

/**
 * Decode result slots by result spec.
 * @param {string} spec
 * @param {number} length
 * @param {(index: number) => number} f
 * @param {(index: number) => bigint} u
 */
function decode(spec, length, f, u) {
  /** @param {string} kind @param {number} at @param {number} n */
  const read = (kind, at, n) => {
    const a = Array.from({ length: n }, (_, i) => (kind === 'u' ? u(at + i) : f(at + i)));
    return a;
  };
  if (!spec.includes(':')) {
    return spec.endsWith('*') ? Object.freeze(read(spec[0], 0, length)) : read(spec, 0, 1)[0];
  }
  const fields = spec.split(' ').map((t) => t.split(':'));
  const stars = fields.filter(([, k]) => k.endsWith('*')).length;
  const share = stars ? Math.floor((length - (fields.length - stars)) / stars) : 0;
  /** @type {Record<string, ResultPart>} */
  const result = {};
  let at = 0;
  for (const [name, k] of fields) {
    const n = k.endsWith('*') ? share : 1;
    const part = read(k[0], at, n);
    result[name] = k.endsWith('*') ? Object.freeze(part) : part[0];
    at += n;
  }
  return Object.freeze(result);
}

/** @param {Uint8Array} bytes */
const text = (bytes) => new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0) < 0 ? bytes.length : bytes.indexOf(0)));

/**
 * Exports of the sampling module used by this wrapper.
 * @typedef {WebAssembly.Exports & {
 *   memory: WebAssembly.Memory,
 *   rm_sampling_wasm_function_count: () => number,
 *   rm_sampling_wasm_function_name: (index: number) => number,
 *   rm_sampling_wasm_args: (length: number) => number,
 *   rm_sampling_wasm_call: (index: number) => number,
 *   rm_sampling_wasm_call_f32: (index: number) => number,
 *   rm_sampling_wasm_error_ptr: () => number,
 *   rm_sampling_wasm_result_ptr: () => number,
 *   rm_sampling_wasm_result_len: () => number,
 *   rm_sampling_wasm_version: () => number
 * }} SamplingExports
 */

/** File name of the module packaged next to this file (wasm/build-npm.sh copies it). */
const PACKAGED = 'sampling.wasm';

/**
 * Bytes of the packaged module: node:fs in Node (file: URL), fetch in a browser.
 * The module names are in variables so that the type check needs no Node types.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packaged() {
  const url = new URL(PACKAGED, import.meta.url);
  if (url.protocol === 'file:') {
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    /** @type {{ readFile: (path: string) => Promise<Uint8Array> }} */
    const fs = await import(fsName);
    /** @type {{ fileURLToPath: (url: URL) => string }} */
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw bad(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Load the module. With no argument, load the .wasm file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  const input = source === undefined ? await packaged() : source;
  const module = input instanceof WebAssembly.Module ? input : await WebAssembly.compile(/** @type {BufferSource} */ (input));
  const instance = await WebAssembly.instantiate(module, {});
  const e = /** @type {SamplingExports} */ (instance.exports);
  /** @param {number} ptr */
  const cstr = (ptr) => {
    const bytes = new Uint8Array(e.memory.buffer);
    return text(bytes.subarray(ptr, bytes.indexOf(0, ptr)));
  };
  const functionNames = Object.freeze(Array.from({ length: e.rm_sampling_wasm_function_count() }, (_, i) => cstr(e.rm_sampling_wasm_function_name(i))));
  const rows = new Map(TABLE.map((r) => [r[1], r]));

  /** @param {'rm_sampling_wasm_call' | 'rm_sampling_wasm_call_f32'} entry */
  const precision = (entry) => {
    /** @param {string} name @param {readonly unknown[]} args */
    const call = (name, args) => {
      if (name === 'latin_hypercube_centred') name = 'latin_hypercube_centered'; // Deprecated alias.
      const row = rows.get(name);
      const number = functionNames.indexOf(name);
      if (!row || number < 0) throw bad(`unknown function: ${name}`);
      const slots = slotsOf(row[2], args);
      const ptr = e.rm_sampling_wasm_args(slots.length);
      if (ptr === 0 && slots.length > 0) throw bad('too many arguments');
      const view = new DataView(e.memory.buffer);
      slots.forEach((v, i) => (typeof v === 'bigint' ? view.setBigUint64(ptr + 8 * i, v, true) : view.setFloat64(ptr + 8 * i, v, true)));
      const status = e[entry](number);
      const after = new DataView(e.memory.buffer);
      if (status !== 0) {
        const at = e.rm_sampling_wasm_error_ptr();
        const raw = new Uint8Array(e.memory.buffer, at, 208);
        throw new SamplingError(status, text(raw.subarray(48, 80)), text(raw.subarray(80, 208)));
      }
      const base = e.rm_sampling_wasm_result_ptr();
      const n = e.rm_sampling_wasm_result_len();
      /** @param {number} i */
      const f = (i) => after.getFloat64(base + 8 * i, true);
      return decode(row[3], n, f, (i) => after.getBigUint64(base + 8 * i, true));
    };
    /** @type {Record<string, ((...args: unknown[]) => Decoded) | typeof call>} */
    const api = { call };
    for (const [member, name] of TABLE) api[member] = /** @param {...unknown} a */ (...a) => call(name, a);
    /**
     * Same native function as latinHypercubeCentered (TABLE row 'latin_hypercube_centered'): calls
     * `call` directly, so no spread into the union type of the `api` members is needed.
     * @deprecated Use latinHypercubeCentered.
     */
    api.latinHypercubeCentred = /** @param {...unknown} a */ (...a) => call('latin_hypercube_centered', a);
    for (const [member, name, form, real] of NUMBER_FORMS) {
      api[member] = /** @param {...unknown} args */ (...args) => {
        const converted = args.map((value, i) => {
          if (!real.includes(i)) return value;
          /** @param {unknown} x */
          const convert = (x) => {
            if (form !== 'f32') return realNumber(x, form === 'integer');
            if (typeof x !== 'number') throw bad('expected number');
            return Math.fround(x);
          };
          return Array.isArray(value) ? value.map(convert) : convert(value);
        });
        return (form === 'f32' ? singleCall : doubleCall)(name, converted);
      };
    }
    return Object.freeze(api);
  };

  const doubleCall = precision('rm_sampling_wasm_call').call;
  const singleCall = precision('rm_sampling_wasm_call_f32').call;
  return Object.freeze({
    version: cstr(e.rm_sampling_wasm_version()),
    exports: e,
    functionNames,
    f64: precision('rm_sampling_wasm_call'),
    f32: precision('rm_sampling_wasm_call_f32'),
  });
}
