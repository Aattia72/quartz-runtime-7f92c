import type { Job, Mode, Task } from "./api"
import type { Piece, Sheet } from "./area"
import { withSheet } from "./whatif"

export const budgetMs: Record<Mode, number> = { quick: 45000, contest: 110000 }

export function timeFraction(job: Job) {
  if (job.state === "queued") return 0
  if (job.state === "done") return 1
  return Math.min((job.elapsed_ms ?? 0) / budgetMs[job.task.mode], 0.97)
}

export function remainingSeconds(job: Job) {
  if (job.state !== "running") return null
  const left = budgetMs[job.task.mode] - (job.elapsed_ms ?? 0)
  return Math.max(0, Math.ceil(left / 1000))
}

export function setsFraction({ best_n = 0, n_max = 0 }: Job) {
  return n_max > 0 ? best_n / n_max : null
}

export function liveSheet(task: Task, input?: Sheet) {
  const base = task.base ?? input ?? { L: 6000, W: 1500, pieces: [] }
  return withSheet(base, { L: task.L, W: task.W ?? base.W })
}

export function liveSlots({ best_n = 0, n_max = 0 }: Job) {
  if (n_max <= 0) return { total: 0, filled: 0 }
  const total = Math.min(n_max, 120)
  // Multiply before dividing so an exact slot boundary cannot round down twice.
  return { total, filled: Math.floor(best_n * total / n_max) }
}

export function slotLayout(n: number, L: number, W: number) {
  if (n <= 0) return { cols: 0, rows: 0 }
  let layout = { cols: n, rows: 1 }
  let best = Infinity
  // Compare each tight grid by the ratio of the longer slot edge to the shorter.
  for (let rows = 1; rows <= n; rows++) {
    const cols = Math.ceil(n / rows)
    if ((rows - 1) * cols >= n) continue
    const aspect = (L / cols) / (W / rows)
    const distortion = Math.max(aspect, 1 / aspect)
    if (distortion < best) {
      best = distortion
      layout = { cols, rows }
    }
  }
  return layout
}

// Index each instance in a set back to its reusable SVG pattern.
export function pieceCopies(pieces: Piece[]) {
  return pieces.flatMap(({ quantity }, index) => Array.from({ length: quantity }, () => index))
}

type Size = { w: number; h: number }
type Box = Size & { x: number; y: number }

// Pack tallest first at one scale, retaining input order for SVG keys and drop timing.
export function packSet(boxes: Size[], cellW: number, cellH: number): Box[] {
  const order = boxes.map((_, i) => i).sort((a, b) => boxes[b].h - boxes[a].h || a - b)
  function place(scale: number) {
    const packed: Box[] = []
    let x = 0, y = 0, rowHeight = 0
    for (const i of order) {
      const w = boxes[i].w * scale, h = boxes[i].h * scale
      if (w > cellW) return
      if (x + w > cellW) {
        x = 0
        y += rowHeight
        rowHeight = 0
      }
      if (y + h > cellH) return
      packed[i] = { x, y, w, h }
      x += w
      rowHeight = Math.max(rowHeight, h)
    }
    return packed
  }

  // Bound the search by the largest single piece so tiny scales retain precision.
  let high = boxes.reduce((limit, { w, h }) => Math.min(limit, cellW / w, cellH / h), 1)
  const largest = place(high)
  if (largest) return largest
  let low = 0
  for (let step = 0; step < 20; step++) {
    const mid = (low + high) / 2
    if (place(mid)) low = mid
    else high = mid
  }
  return place(low)!
}

// Use the same bounds for each symbol's viewBox and all its scaled copies.
export function liveSetLayout(pieces: Piece[], width: number, height: number) {
  const bounds = pieces.map(({ vertices, radius }) => {
    const xs = vertices?.map(p => p[0]) ?? [-radius!, radius!]
    const ys = vertices?.map(p => p[1]) ?? [-radius!, radius!]
    const x = Math.min(...xs), y = Math.min(...ys)
    return { x, y, w: Math.max(...xs) - x, h: Math.max(...ys) - y }
  })
  const copies = pieceCopies(pieces)
  const inset = Math.min(width, height) * 0.01
  const packed = packSet(copies.map(i => bounds[i]), width - 2 * inset, height - 2 * inset)
  const placements = packed.map(({ x, y, w, h }, i) =>
    ({ pattern: copies[i], x: x + inset, y: y + inset, w, h }))
  return { bounds, placements }
}

// Distribute starting angles across 51 degrees without changing them between polls.
export function pieceMotion(setIndex: number, pieceIndex: number) {
  return { rotateDeg: (setIndex * 19 + pieceIndex * 23) % 51 - 25 }
}

// Schedule only new sets, compressing the whole poll proportionally when it exceeds the cap.
export function dropDelays(from: number, filled: number, piecesPerSet: number,
  stepMs = 35, setGapMs = 105, capMs = 2500) {
  const delays: number[][] = []
  const span = (piecesPerSet - 1) * stepMs
  const stride = span + setGapMs
  const last = (filled - from - 1) * stride + span
  const scale = last > capMs ? capMs / last : 1
  for (let set = from; set < filled; set++) {
    delays[set] = Array.from({ length: piecesPerSet }, (_, i) =>
      Math.round(((set - from) * stride + i * stepMs) * scale))
  }
  return delays
}

// Preserve existing rows by reference so memoised sets skip unchanged polls.
export function updateDropDelays(previous: number[][], filled: number, piecesPerSet: number) {
  const from = previous.length
  if (filled === from) return previous
  if (filled < from) return previous.slice(0, filled)
  return previous.concat(dropDelays(from, filled, piecesPerSet).slice(from))
}

// Reveal a result only when its live panel was visible and motion is enabled.
export function shouldScan(wasLive: boolean, hasOutput: boolean, reducedMotion: boolean) {
  return wasLive && hasOutput && !reducedMotion
}

export function showSweep(hasOutput: boolean, reducedMotion: boolean): boolean {
  return !hasOutput && !reducedMotion
}
