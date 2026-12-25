import { expect, test } from "vitest"
import { setArea } from "./area"

test("quantity applies to the whole polygon", () => {
  expect(setArea([
    { id: "a", quantity: 2, vertices: [[0,0],[10,0],[10,10],[0,10]] },
    { id: "b", quantity: 1, radius: 1 },
  ])).toBeCloseTo(200 + Math.PI)
})

test("clockwise concave polygon has positive area", () => {
  expect(setArea([{ id: "c", quantity: 1, vertices: [[0,0],[0,4],[2,2],[4,4],[4,0]] }])).toBe(12)
})
