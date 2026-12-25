import { expect, test } from "vitest"
import results from "../data/results.json"

test("10 matched files and two runs", () => {
  expect(results.ten).toMatchObject({ count: 10, final: 180, run2: 179, sparrow: 167, shelf: 135, ceiling: 207 })
  expect(results.ten.wa.toFixed(2)).toBe("14.61")
  expect(results.ten.sparrowWa.toFixed(2)).toBe("20.00")
  expect(results.ten.shelfWa.toFixed(2)).toBe("33.05")
})
test("25 matched files, waste summed before rounding and ratio of totals", () => {
  const bench = results.main
  expect(bench).toMatchObject({ count: 25, final: 448, sparrow: 420, shelf: 351, ceiling: 526 })
  expect(bench.wa.toFixed(2)).toBe("40.03")
  expect(bench.sparrowWa.toFixed(2)).toBe("50.32")
  expect(bench.percent.toFixed(2)).toBe("85.17")
  expect(bench.rows[0].ms).toBe(57535)
  expect(bench.meanMs).toBe(bench.ms / 25)
  expect(bench.maxMs).toBe(Math.max(...bench.rows.map(r => r.ms)))
})
test("full train distribution", () => {
  expect(results.train.sources).toEqual(["train1000_fast35sq30.csv"])
  expect(results.train).toMatchObject({ count: 1000, final: 19288, shelf: 15051, ceiling: 22508 })
  expect(results.train.wa.toFixed(2)).toBe("1512.40")
  expect(results.train.misses).toEqual({ 1: 60, 2: 275, 3: 286, 4: 202, 5: 130, "6+": 47 })
})
