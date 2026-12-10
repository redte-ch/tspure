type User = {
  name: string
  age: number
}

function greet() {
  return this.name
}

const alice: User = { name: "Alice", age: 30 }
