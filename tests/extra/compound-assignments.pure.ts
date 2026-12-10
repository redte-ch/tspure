export const f = (o: { n: number }): number => (o.n += 1, o.n ??= 2, o.n)
