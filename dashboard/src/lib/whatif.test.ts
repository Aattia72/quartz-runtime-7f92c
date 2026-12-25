import { expect, test } from "vitest"
import { pickBest, withSheet } from "./whatif"

test("overrides dimensions independently without changing the base", () => {
  const base = { W: 1500, L: 6000, pieces: [{ id: "a", quantity: 1, radius: 10 }] }
  const updated = withSheet(base, { W: 1600 })
  expect(updated).not.toBe(base)
  expect(updated).toEqual({ ...base, W: 1600 })
  expect(withSheet(base, { W: 1400, L: 5000 })).toEqual({ ...base, W: 1400, L: 5000 })
  expect([base.W, base.L]).toEqual([1500, 6000])
})

const first = { W: 1500, n: 30, price: 62000 }
const second = { W: 1600, n: 40, price: 70000 }
test("higher unit price wins with fewer sheets", () => {
  expect(pickBest([first, second], 120, 6000)).toBe(second)
})
test("equal total costs prefer fewer meters, independent of order", () => {
  const a = { ...first, price: 60000 }
  const b = { ...second, n: 20, price: 40000 }
  expect(pickBest([b, a], 120, 6000)).toBe(a)
})
test("4150 mm cost tie prefers 16.6 m over 24.9 m", () => {
  const a = { W: 1500, n: 30, price: 60000 }
  const b = { W: 1600, n: 20, price: 40000 }
  expect(pickBest([a, b], 120, 4150)).toBe(a)
  expect(pickBest([b, a], 120, 4150)).toBe(a)
})
test("a difference of exactly half a dong favors the cheaper row", () => {
  const a = { ...first, price: 100 }
  const b = { ...second, price: 133.5 }
  expect(pickBest([b, a], 120, 1000)).toBe(a)
})
test("equal meters within half a dong keep the earlier row", () => {
  const a = { ...first, price: 100 }
  const b = { ...a, W: 1600, price: 99.9 }
  expect(pickBest([a, b], 120, 1000)).toBe(a)
})
test("whole-dong costs prevent chained ties in either order", () => {
  const r1 = { W: 1400, n: 30, price: 15000 }
  const r2 = { W: 1500, n: 40, price: 20000.1 }
  const r3 = { W: 1600, n: 60, price: 30000.3 }
  expect(pickBest([r1, r2, r3], 120, 1000)).toBe(r2)
  expect(pickBest([r3, r2, r1], 120, 1000)).toBe(r2)
})
test("rounding creates a tie and fewer sheets win in either order", () => {
  const p = { W: 1400, n: 2, price: 400.4 }
  const q = { W: 1500, n: 1, price: 199.75 }
  expect(pickBest([p, q], 2, 1000)).toBe(p)
  expect(pickBest([q, p], 2, 1000)).toBe(p)
})
test("rounding breaks a tie and lower cost wins in either order", () => {
  const a = { W: 1400, n: 1, price: 200.2 }
  const b = { W: 1500, n: 2, price: 400.6 }
  expect(pickBest([a, b], 2, 1000)).toBe(a)
  expect(pickBest([b, a], 2, 1000)).toBe(a)
})
test("excludes failed and empty candidates", () => {
  expect(pickBest([first, { ...second, failed: true }, { ...second, n: 0 }], 120, 6000)).toBe(first)
})
test("all empty means no winner", () => {
  expect(pickBest([{ ...first, n: 0 }, { ...second, n: 0 }], 120, 6000)).toBeUndefined()
})
