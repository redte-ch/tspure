export const euros = (cents: number): string => {
  const pick = Math.random
  return (cents / 100).toFixed(2) + " €" + pick()
}
