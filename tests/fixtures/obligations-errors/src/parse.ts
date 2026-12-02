export function parse(text: string): number {
  if (text === '') {
    throw new Error('empty input')
  }
  const n = Number(text)
  if (Number.isNaN(n)) {
    throw new RangeError('not a number')
  }
  return n
}

export function double(n: number): number {
  return n * 2
}

export function check(a: number, b: number): number {
  if (a < 0)
    throw new Error('bad')
  if (b < 0)
    throw new Error('bad')
  return a + b
}

export class Counter {
  step(by: number): number {
    if (by < 0) throw new Error('negative step')
    return by
  }
}
