// Amounts stay text, because numbers in JavaScript can't hold every amount exactly.

/** An amount as people type it, or `undefined` if it isn't clearly one. `60,00` is not. */
export function readAmount(typed: string): string | undefined {
  const text = typed.trim().replace(/^(-?)\s*\$\s*/, "$1");
  const match = /^(-?)(\d{1,3}(?:,\d{3})+|\d+)?(?:\.(\d{0,2}))?$/.exec(text);
  if (!match) return undefined;
  const [, sign = "", whole, cents] = match;
  if (whole === undefined && !cents) return undefined;
  const dollars = (whole ?? "0").replaceAll(",", "").replace(/^0+(?=\d)/, "");
  if (dollars.length > 12) return undefined;
  return cents ? `${sign}${dollars}.${cents.padEnd(2, "0")}` : `${sign}${dollars}`;
}

/** `-1234.5` as `-$1,234.50`, and `97.00` as `$97`. */
export function showAmount(amount: string): string {
  const [, sign = "", whole = "", cents] = /^(-?)(\d+)(?:\.(\d+))?$/.exec(amount) ?? [];
  const grouped = whole.replace(/\B(?=(\d{3})+$)/g, ",");
  return `${sign}$${grouped}${Number(cents) ? `.${cents?.padEnd(2, "0")}` : ""}`;
}

export function isZero(amount: string): boolean {
  return /^-?0+(\.0+)?$/.test(amount);
}
