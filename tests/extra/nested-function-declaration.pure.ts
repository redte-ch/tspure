export function f(): number {
  function g(): number { return 1 }
  return g()
}
