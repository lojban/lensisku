/** The top-up form accepts whole dollars or one or two decimal places. */
export function topUpCents(value: string): number | null {
  if (!/^\d{1,14}(?:\.\d{1,2})?$/.test(value)) return null
  const [whole, fraction = ''] = value.split('.')
  const cents = Number(whole + fraction.padEnd(2, '0'))
  return Number.isSafeInteger(cents) && cents >= 100 ? cents : null
}
