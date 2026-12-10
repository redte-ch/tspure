export async function* g(): AsyncGenerator<number> {
  yield await 1
}
