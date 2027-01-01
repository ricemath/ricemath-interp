/** @typedef {bigint | {num: bigint, den: bigint}} ExactInput */
/**
 * Check signed 64-bit parts before converting any input to a JavaScript number.
 * @param {bigint} value
 * @param {(reason: string) => never} invalid
 * @returns {bigint}
 */
function part(value, invalid) {
  if (typeof value !== "bigint" || value < -(1n << 63n) || value >= (1n << 63n)) {
    return invalid("exact input parts must be signed 64-bit bigints");
  }
  return value;
}

/**
 * Round a rational once to binary64 using integer division and ties to even.
 * @param {ExactInput} value
 * @param {(reason: string) => never} invalid
 * @returns {number}
 */
function convert(value, invalid) {
  if (typeof value !== "bigint" && (!value || typeof value !== "object")) {
    return invalid("expected a bigint or { num, den } with bigint parts");
  }
  let num = part(typeof value === "bigint" ? value : value.num, invalid);
  let den = part(typeof value === "bigint" ? 1n : value.den, invalid);
  if (den === 0n) return invalid("ratio denominator must not be zero");
  if (num % den === 0n) {
    const integer = num / den;
    const rounded = Number(integer);
    if (BigInt(rounded) !== integer) return invalid("integer must be exactly representable in f64");
    return rounded;
  }
  const sign = (num < 0n) !== (den < 0n) ? -1 : 1;
  if (num < 0n) num = -num;
  if (den < 0n) den = -den;
  let exponent = num.toString(2).length - den.toString(2).length;
  if (exponent >= 0 ? num < (den << BigInt(exponent)) : (num << BigInt(-exponent)) < den) exponent--;
  const shift = 52 - exponent;
  const dividend = shift >= 0 ? num << BigInt(shift) : num;
  const divisor = shift >= 0 ? den : den << BigInt(-shift);
  let significand = dividend / divisor;
  const twiceRemainder = 2n * (dividend % divisor);
  if (twiceRemainder > divisor || (twiceRemainder === divisor && significand % 2n === 1n)) significand++;
  return sign * Number(significand) * 2 ** -shift;
}
