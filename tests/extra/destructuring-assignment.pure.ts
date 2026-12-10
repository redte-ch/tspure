export const f = (a: number, b: number): number => {
  const t = [a, b]
  ;[a, b] = t
  return a
}
