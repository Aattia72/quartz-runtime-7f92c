import type { Sheet } from "./area"
import { orderCost } from "./cost"

export function withSheet(input: Sheet, { W, L }: { W: number; L?: number }): Sheet {
  return { ...input, W, L: L ?? input.L }
}

type Candidate = { W: number; n: number; price: number; failed?: boolean }

export function pickBest<T extends Candidate>(rows: T[], qty: number, L: number): T | undefined {
  let best: T | undefined
  let bestCost = Infinity
  let bestSheets = Infinity
  for (const row of rows) {
    if (row.failed) continue
    const result = orderCost({ qty, setsPerSheet: row.n, lengthMm: L, pricePerM: row.price })
    if ("error" in result) continue
    const cost = Math.round(result.cost)
    if (cost < bestCost || (cost === bestCost && result.sheets < bestSheets)) {
      best = row
      bestCost = cost
      bestSheets = result.sheets
    }
  }
  return best
}
