export const f = (x: any): number => [x.constructor, x.__proto__, x.prototype, x["__proto__"]].length
