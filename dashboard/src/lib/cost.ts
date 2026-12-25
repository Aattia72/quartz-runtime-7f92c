type Order = {
  qty: number
  setsPerSheet: number
  lengthMm: number
  pricePerM: number
  currentSetsPerSheet?: number
}

export function positive(value: number) {
  return Number.isFinite(value) && value > 0
}

export type Estimate = {
  sheets: number; meters: number; cost: number
  currentSheets?: number; currentMeters?: number
  savedSheets?: number; savedMeters?: number; savedCost?: number
}
type Calculation = Estimate | { error: string }

export function orderCost({ qty, setsPerSheet, lengthMm, pricePerM, currentSetsPerSheet }: Order): Calculation {
  if (!positive(setsPerSheet)) return { error: "Không xếp được bộ nào." } as const
  if (![qty, lengthMm, pricePerM, currentSetsPerSheet ?? 1].every(positive)) {
    return { error: "Các giá trị phải lớn hơn 0." } as const
  }
  const sheets = Math.ceil(qty / setsPerSheet)
  const meters = sheets * lengthMm / 1000
  const cost = meters * pricePerM
  const base = { sheets, meters, cost }
  if (currentSetsPerSheet === undefined) return base
  const currentSheets = Math.ceil(qty / currentSetsPerSheet)
  const savedSheets = currentSheets - sheets
  const savedMeters = savedSheets * lengthMm / 1000
  return {
    ...base, currentSheets, currentMeters: currentSheets * lengthMm / 1000,
    savedSheets, savedMeters, savedCost: savedMeters * pricePerM,
  }
}

export function orderTotals(rows: (Calculation | undefined)[]): Estimate | undefined {
  const total: Estimate = { sheets: 0, meters: 0, cost: 0, savedSheets: 0, savedMeters: 0, savedCost: 0 }
  for (const row of rows) {
    if (!row || "error" in row) return
    total.sheets += row.sheets
    total.meters += row.meters
    total.cost += row.cost
    for (const key of ["savedSheets", "savedMeters", "savedCost"] as const) {
      total[key] = total[key] == null || row[key] == null ? undefined : total[key] + row[key]
    }
  }
  return total
}
