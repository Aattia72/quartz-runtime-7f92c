import { expect, test } from "vitest"
import type { Job, Mode } from "./api"
import { setArea, type Sheet } from "./area"
import set700 from "./fixtures/set_000700.json"
import set023 from "./fixtures/set_000023.json"
import {
  dropDelays, liveSetLayout, liveSheet, liveSlots, packSet, pieceCopies, pieceMotion, remainingSeconds,
  setsFraction, shouldScan, showSweep, slotLayout, timeFraction, updateDropDelays,
} from "./progress"

function job(fields: Partial<Job>, mode: Mode = "quick"): Job {
  return { batch: 1, row: 0, task: { mode, source: "set_000700.json" }, state: "running", ...fields }
}

test.each([
  ["quick", "running", 22500, 0.5],
  ["contest", "running", 55000, 0.5],
  ["quick", "running", 60000, 0.97],
  ["quick", "running", undefined, 0],
  ["quick", "queued", 22500, 0],
  ["contest", "done", 23500, 1],
  ["quick", "failed", 22500, 0.5],
  ["contest", "failed", 120000, 0.97],
] as const)("%s %s at %s ms reports %s", (mode, state, elapsed_ms, fraction) => {
  expect(timeFraction(job({ state, elapsed_ms }, mode))).toBe(fraction)
})

test.each([
  ["quick", 30200, 15],
  ["contest", 30200, 80],
  ["quick", 60000, 0],
  ["contest", undefined, 110],
] as const)("%s at %s ms has %i seconds left", (mode, elapsed_ms, seconds) => {
  expect(remainingSeconds(job({ elapsed_ms }, mode))).toBe(seconds)
})

test.each(["queued", "done", "failed"] as const)("%s has no countdown", state => {
  expect(remainingSeconds(job({ state, elapsed_ms: 30200 }))).toBeNull()
})

test.each([undefined, 0])("unknown limit %s leaves the sheet empty", n_max => {
  const current = job({ n_max, best_n: 1 })
  expect(setsFraction(current)).toBeNull()
  expect(liveSlots(current)).toEqual({ total: 0, filled: 0 })
})

test("set progress is independent of elapsed time", () => {
  const current = job({ best_n: 29, n_max: 34, elapsed_ms: 22500 })
  expect(setsFraction(current)).toBe(29 / 34)
  expect(liveSlots(current)).toEqual({ total: 34, filled: 29 })
})

test.each([
  [34, undefined, 34, 0],
  [100, 29, 100, 29],
  [120, 31, 120, 31],
  [240, 60, 120, 30],
  [240, 61, 120, 30],
  [240, 62, 120, 31],
])("limit %i with %s sets draws %i slots with %i filled", (n_max, best_n, total, filled) => {
  expect(liveSlots(job({ n_max, best_n }))).toEqual({ total, filled })
})

test.each([0, -1])("%i sets need no grid", n => {
  expect(slotLayout(n, 6000, 1500)).toEqual({ cols: 0, rows: 0 })
})

test("34 sets on a 4:1 sheet fit into square slots", () => {
  expect(slotLayout(34, 6000, 1500)).toEqual({ cols: 12, rows: 3 })
  expect(slotLayout(34, 1500, 6000)).toEqual({ cols: 3, rows: 12 })
})

const file = { L: 4000, W: 1400, pieces: [{ id: "file", quantity: 1, radius: 12 }] }
const base = { L: 5000, W: 1600, pieces: [{ id: "base", quantity: 2, radius: 8 }] }

test.each(["quick", "contest"] as const)("%s uses the submitted dimensions and pieces", mode => {
  const { task } = job({}, mode)
  expect(liveSheet({ ...task, base, L: 7000 }, file)).toEqual({ ...base, L: 7000 })
  expect(liveSheet({ ...task, base, W: 1700 }, file)).toEqual({ ...base, W: 1700 })
  expect(liveSheet(task, file)).toEqual(file)
})

test("a missing file starts with an empty 4:1 sheet", () => {
  expect(liveSheet(job({}).task)).toEqual({ L: 6000, W: 1500, pieces: [] })
})

test("every displayed count fits without a spare full row or column", () => {
  for (let n = 1; n <= 120; n++) {
    const { cols, rows } = slotLayout(n, 6000, 1500)
    expect(cols).toBeGreaterThanOrEqual(rows)
    expect(cols * rows).toBeGreaterThanOrEqual(n)
    expect((cols - 1) * rows < n || cols * (rows - 1) < n).toBe(true)
  }
})

test("one set repeats each pattern by quantity in file order", () => {
  const quantities = [2, 1, 1, 3, 2, 2]
  expect(pieceCopies(quantities.map((quantity, i) => ({ id: `piece${i}`, quantity, radius: 8 }))))
    .toEqual([0, 0, 1, 2, 3, 3, 3, 4, 4, 5, 5])
  expect(pieceCopies([])).toEqual([])
})

const boxes = [{ w: 4, h: 2 }, { w: 2, h: 2 }, { w: 2, h: 1 }]

test("an exact fit keeps full scale and input order for equal heights", () => {
  expect(packSet(boxes, 8, 2)).toEqual([
    { x: 0, y: 0, w: 4, h: 2 }, { x: 4, y: 0, w: 2, h: 2 }, { x: 6, y: 0, w: 2, h: 1 },
  ])
})

test("a full shelf wraps to the next row without shrinking", () => {
  expect(packSet(boxes, 4, 4)).toEqual([
    { x: 0, y: 0, w: 4, h: 2 }, { x: 0, y: 2, w: 2, h: 2 }, { x: 2, y: 2, w: 2, h: 1 },
  ])
})

test("a tight cell shrinks all dimensions at the largest common scale", () => {
  const packed = packSet(boxes, 4, 2)
  expect(packed[0].w / packed[1].w).toBe(2)
  packed.forEach(({ x, y, w, h }, i) => {
    expect(x).toBeGreaterThanOrEqual(0)
    expect(y).toBeGreaterThanOrEqual(0)
    expect(x + w).toBeLessThanOrEqual(4)
    expect(y + h).toBeLessThanOrEqual(2)
    expect(w / boxes[i].w).toBeCloseTo(2 / 3, 5)
    expect(h / boxes[i].h).toBeCloseTo(2 / 3, 5)
  })
})

test("shelves start with tall pieces but results retain original indices", () => {
  expect(packSet([boxes[2], boxes[0], boxes[1]], 4, 4)).toEqual([
    { x: 2, y: 2, w: 2, h: 1 }, { x: 0, y: 0, w: 4, h: 2 }, { x: 0, y: 2, w: 2, h: 2 },
  ])
})

test("a lone wide pattern is width limited and an empty set has no placements", () => {
  expect(packSet([boxes[0]], 2, 8)).toEqual([{ x: 0, y: 0, w: 2, h: 1 }])
  expect(packSet([], 2, 8)).toEqual([])
})

test("a very small positive scale still gives a visible pattern", () => {
  expect(packSet([{ w: 2000000, h: 1000000 }], 1, 1)).toEqual([{ x: 0, y: 0, w: 1, h: 0.5 }])
})

test("circles use their full diameter and quantity", () => {
  const { bounds, placements } = liveSetLayout(base.pieces, 100, 100)
  expect(bounds).toEqual([{ x: -8, y: -8, w: 16, h: 16 }])
  expect(placements.map(({ pattern, w, h }) => [pattern, w, h])).toEqual([[0, 16, 16], [0, 16, 16]])
})

// Exact copies of data/train inputs so the tests also run without the local dataset.
test.each([["000700", set700], ["000023", set023]] as const)("%s covers at least 70 percent of its cell", (_, input) => {
  const { L, W, pieces } = input as Sheet
  const { total } = liveSlots(job({ n_max: Math.floor(L * W / setArea(pieces)) }))
  const { cols, rows } = slotLayout(total, L, W)
  const width = L / cols, height = W / rows
  const { bounds, placements } = liveSetLayout(pieces, width, height)
  const scale = placements[0].w / bounds[placements[0].pattern].w
  expect(placements.map(p => p.pattern)).toEqual(pieceCopies(pieces))
  for (const { x, y, w, h, pattern } of placements) {
    expect(x + w).toBeLessThanOrEqual(width)
    expect(y + h).toBeLessThanOrEqual(height)
    expect(w / bounds[pattern].w).toBeCloseTo(scale, 8)
    expect(h / bounds[pattern].h).toBeCloseTo(scale, 8)
  }
  const spanW = Math.max(...placements.map(p => p.x + p.w)) - Math.min(...placements.map(p => p.x))
  const spanH = Math.max(...placements.map(p => p.y + p.h)) - Math.min(...placements.map(p => p.y))
  expect(spanW * spanH / (width * height)).toBeGreaterThanOrEqual(0.70)
})

test("polls preserve delay references and append a fresh stagger only for new sets", () => {
  const first = updateDropDelays([], 2, 3)
  expect(updateDropDelays(first, 2, 3)).toBe(first)
  const next = updateDropDelays(first, 4, 3)
  expect(next[0]).toBe(first[0])
  expect(next[1]).toBe(first[1])
  expect(next.slice(2)).toEqual([[0, 35, 70], [175, 210, 245]])
  expect(updateDropDelays(next, 1, 3)).toEqual([first[0]])
  expect(updateDropDelays(next, 0, 3)).toEqual([])
})

test("a poll staggers only new sets and leaves one gap after the last piece starts", () => {
  const delays = dropDelays(2, 4, 3, 35, 105, 2500)
  expect(delays[0]).toBeUndefined()
  expect(delays[1]).toBeUndefined()
  expect(delays[2]).toEqual([0, 35, 70])
  expect(delays[3]).toEqual([175, 210, 245])
  expect(dropDelays(2, 4, 3)).toEqual(delays)
  expect(dropDelays(4, 4, 3)).toEqual([])
})

test.each([34, 120])("a jump to %i sets stays ordered across the full 2.5 second window", filled => {
  const delays = dropDelays(0, filled, 10).flat()
  expect(delays).toHaveLength(filled * 10)
  expect(delays[0]).toBe(0)
  expect(delays.at(-1)).toBe(2500)
  expect(delays).toEqual([...delays].sort((a, b) => a - b))
  expect(delays.at(-2)).toBeLessThan(2500)
})

test("a single piece has no initial delay", () => {
  expect(dropDelays(0, 1, 1)).toEqual([[0]])
})

test("piece angles are deterministic, bounded and vary by set and piece", () => {
  expect(pieceMotion(0, 0)).not.toEqual(pieceMotion(0, 1))
  expect(pieceMotion(0, 0)).not.toEqual(pieceMotion(1, 0))
  for (let set = 0; set < 120; set++) {
    for (let piece = 0; piece < 10; piece++) {
      const motion = pieceMotion(set, piece)
      expect(motion).toEqual(pieceMotion(set, piece))
      expect(Math.abs(motion.rotateDeg)).toBeLessThanOrEqual(25)
    }
  }
})

test.each([
  [true, true, false, true],
  [false, true, false, false],
  [true, true, true, false],
  [true, false, false, false],
] as const)("live=%s output=%s reduced motion=%s scans=%s", (wasLive, hasOutput, reducedMotion, scan) => {
  expect(shouldScan(wasLive, hasOutput, reducedMotion)).toBe(scan)
})

test.each([
  [false, false, true],
  [false, true, false],
  [true, false, false],
  [true, true, false],
] as const)("output=%s reduced motion=%s sweeps=%s", (hasOutput, reducedMotion, sweep) => {
  expect(showSweep(hasOutput, reducedMotion)).toBe(sweep)
})
