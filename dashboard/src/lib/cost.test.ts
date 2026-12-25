import { expect, test } from "vitest"
import { orderCost, orderTotals } from "./cost"

const order = { qty: 121, setsPerSheet: 31, lengthMm: 6000, pricePerM: 62000 }

test("rounds up both sheet counts before computing savings", () => {
  expect(orderCost({ ...order, currentSetsPerSheet: 29 })).toMatchObject({
    sheets: 4, meters: 24, cost: 1488000, currentSheets: 5, currentMeters: 30,
    savedSheets: 1, savedMeters: 6, savedCost: 372000,
  })
})

test("exact division needs no extra sheet or comparison", () => {
  const result = orderCost({ ...order, qty: 120, setsPerSheet: 30 })
  expect(result).toMatchObject({ sheets: 4 })
  expect(result).not.toHaveProperty("savedCost")
})

test("one pending or failed row prevents partial totals", () => {
  const row = orderCost(order)
  expect(orderTotals([row, undefined])).toBeUndefined()
  expect(orderTotals([row, orderCost({ ...order, setsPerSheet: 0 })])).toBeUndefined()
})

test("savings total only covers a fully specified comparison", () => {
  const row = orderCost({ ...order, currentSetsPerSheet: 29 })
  expect(orderTotals([row, row])).toMatchObject({
    sheets: 8, meters: 48, cost: 2976000, savedSheets: 2, savedMeters: 12, savedCost: 744000,
  })
  expect(orderTotals([row, orderCost(order)])?.savedCost).toBeUndefined()
})

test.each(["qty", "setsPerSheet", "lengthMm", "pricePerM", "currentSetsPerSheet"])(
  "rejects nonpositive %s", key => {
    for (const value of [0, -1]) {
      expect(orderCost({ ...order, [key]: value })).toHaveProperty("error")
    }
  },
)
