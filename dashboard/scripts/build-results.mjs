import { readFileSync, writeFileSync } from "node:fs"
import { setArea } from "../src/lib/area.ts"

const root = new URL("../../", import.meta.url)
const read = path => readFileSync(new URL(path, root), "utf8")

// HPFN's bench format has no quoted fields. Match comparison runs by filename.
function csv(name) {
  const [header, ...lines] = read("results/" + name).trim().split(/\r?\n/)
  const fields = header.split(",")
  const rows = new Map()
  for (const line of lines) {
    const values = line.split(",")
    const row = Object.fromEntries(fields.map((field, i) => [field, values[i]]))
    if (!/^set_\d{6}\.json$/.test(row.file) || rows.has(row.file)) throw Error(name + ": " + row.file)
    for (const key of ["n_max", "shelf_n", "final_n", "ms"]) {
      if (!/^\d+$/.test(row[key])) throw Error(name + ": invalid " + key)
      row[key] = Number(row[key])
    }
    rows.set(row.file, row)
  }
  return rows
}

function bench(primary, reference, repeat) {
  const sparrow = reference && csv(reference)
  const second = repeat && csv(repeat)
  const misses = {}
  const rows = Array.from(csv(primary).values(), row => {
    const { file, n_max: ceiling, shelf_n: shelf, final_n: final, ms } = row
    const { L, W, pieces } = JSON.parse(read("data/train/" + file))
    const area = setArea(pieces)
    const waste = n => (L * W - n * area) / 1e6
    const gap = ceiling - final
    const bucket = gap >= 6 ? "6+" : gap
    misses[bucket] = (misses[bucket] ?? 0) + 1
    const other = sparrow?.get(file)
    const again = second?.get(file)
    if ((reference && !other) || (repeat && !again)) throw Error("Missing comparison for " + file)
    return {
      file, ceiling, shelf, final, ms, wa: waste(final), shelfWa: waste(shelf),
      sparrow: other?.final_n, sparrowWa: other && waste(other.final_n),
      run2: again?.final_n, ms2: again?.ms,
    }
  })
  const sum = key => rows.reduce((total, row) => total + row[key], 0)
  const count = rows.length
  const ceiling = sum("ceiling")
  const final = sum("final")
  const ms = sum("ms")
  return {
    sources: [primary, repeat, reference].filter(Boolean), count, ceiling, final,
    percent: 100 * final / ceiling, shelf: sum("shelf"), wa: sum("wa"), shelfWa: sum("shelfWa"),
    ms, meanMs: ms / count, maxMs: Math.max(...rows.map(r => r.ms)),
    ...(reference ? { rows, sparrow: sum("sparrow"), sparrowWa: sum("sparrowWa") } : { misses }),
    ...(repeat && { run2: sum("run2"), ms2: sum("ms2") }),
  }
}

const results = {
  ten: bench("pick10_run1.csv", "pick10_sparrow.csv", "pick10_run2.csv"),
  main: bench("main25_fast35sq30.csv", "f3_b1_sparrow.csv"),
  train: bench("train1000_fast35sq30.csv"),
}
writeFileSync(new URL("../src/data/results.json", import.meta.url), JSON.stringify(results, null, 2) + "\n")
for (const { count, final, wa } of Object.values(results)) {
  console.log(count + " files, " + final + " sets, WA " + wa.toFixed(4) + " m²")
}
