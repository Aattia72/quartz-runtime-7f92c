import { useState, type FormEvent } from "react"
import { Play, Plus, Trash2 } from "lucide-react"
import { Numeric, Panel, Progress, SourcePicker, useSource, type JobsProps } from "../../components/Controls"
import { SheetView } from "../../components/SheetView"
import type { Job, Source } from "../../lib/api"
import { orderCost, positive } from "../../lib/cost"
import { meters, money, num } from "../../lib/format"
import { pickBest } from "../../lib/whatif"

const initial = [
  { key: 0, width: "1450", price: "58000" },
  { key: 1, width: "1500", price: "62000" },
  { key: 2, width: "1600", price: "66000" },
]
type Run = { rows: typeof initial; qty: number; L: number }

function Comparison({ run, jobs }: { run: Run; jobs: Job[] }) {
  const { qty, L } = run
  const candidates = jobs.map((job, i) => ({
    job, W: +run.rows[i].width, price: +run.rows[i].price, n: job.output?.strict.Nf ?? 0,
    failed: job.state === "failed",
  }))
  const finished = jobs.every(job => job.state === "failed" || job.state === "done")
  const best = finished ? pickBest(candidates, qty, L) : undefined
  return <Panel>
    <div className="heading"><h2>Ước tính theo khổ</h2><span>{num(qty)} bộ · Dài {num(L)} mm</span></div>
    <div className="scroll">
      <table>
        <thead><tr><th>Khổ (mm)</th><th>Đơn giá/m</th><th>Bộ/tấm</th><th>Số tấm</th>
          <th>Vải</th><th>Tiền vải</th><th>Mét/bộ trên tấm</th><th>Sơ đồ</th></tr></thead>
        <tbody>{candidates.map(candidate => {
          const { job, W, n, price } = candidate
          const value = orderCost({ qty, setsPerSheet: n, lengthMm: L, pricePerM: price })
          return <tr key={job.id ?? job.row} className={best === candidate ? "winner" : ""}>
            <th>{num(W)}{best === candidate && <span className="pill done">Rẻ nhất</span>}</th>
            <td>{money(price)}</td>
            {!job.output ? <td colSpan={6}><Progress job={job} /></td>
              : "error" in value ? <td role="alert" colSpan={6}>{value.error}</td>
              : <><td>{num(n)}</td><td>{num(value.sheets)}</td><td>{meters(value.meters)}</td>
                <td>{money(value.cost)}</td><td>{meters(L / 1000 / n)}</td>
                <td><SheetView output={job.output} small /></td></>}
          </tr>
        })}</tbody>
      </table>
    </div>
    {finished && !best && <p role="alert">Không có khổ vải nào xếp được bộ hợp lệ.</p>}
  </Panel>
}

export default function WhatIf({ store, jobs }: JobsProps) {
  const [source, setSource] = useState<Source>("")
  const loaded = useSource(source)
  const [length, setLength] = useState<string>()
  const [quantity, setQuantity] = useState("")
  const [rows, setRows] = useState(initial)
  const [run, setRun] = useState<Run>()
  const [error, setError] = useState("")
  const currentLength = length ?? String(loaded?.input?.L ?? "")
  function submit(e: FormEvent) {
    e.preventDefault()
    const L = +currentLength
    const qty = +quantity
    if (!loaded?.input) return setError("Chọn tệp hợp lệ và chờ đọc dữ liệu.")
    if (!positive(qty) || !Number.isSafeInteger(qty)) return setError("Nhập số bộ nguyên dương.")
    if (!positive(L) || rows.some(r => !positive(+r.width) || !positive(+r.price))) {
      return setError("Chiều dài, khổ vải và đơn giá phải lớn hơn 0.")
    }
    setError("")
    setRun({ rows, qty, L })
    store.start("whatif", rows.map(r => ({ mode: "quick", source, base: loaded.input, L, W: +r.width })))
  }
  return <div className="stack">
    <form className="workspace" noValidate onSubmit={submit}>
      <Panel>
        <div className="stack">
          <h2>Mẫu gốc</h2>
          <SourcePicker value={[source]} change={([next]) => { setSource(next); setLength(undefined); setError("") }} />
          {loaded?.error && <p role="alert">{loaded.error}</p>}
          <div className="pair">
            <Numeric label="Chiều dài (mm)" value={currentLength} change={setLength} placeholder="Theo tệp" />
            <Numeric label="Số bộ đặt" whole value={quantity} change={setQuantity} />
          </div>
          <p>Chạy nhanh từng khổ trong tối đa 45 giây. Nếu tiền vải bằng nhau, ưu tiên phương án dùng ít mét hơn.</p>
        </div>
      </Panel>
      <Panel>
        <div className="heading"><h2>Khổ vải cần thử</h2>
          <button type="button" onClick={() => setRows([...rows, { key: rows.at(-1)!.key + 1, price: "", width: "" }])}>
            <Plus />Thêm khổ</button></div>
        {rows.map(row => <div className="width-row" key={row.key}>
          <Numeric label="Khổ (mm)" value={row.width} change={width => setRows(rows.map(r => r === row ? { ...r, width } : r))} />
          <Numeric label="Đơn giá (đ/m)" value={row.price} change={price => setRows(rows.map(r => r === row ? { ...r, price } : r))} />
          <button type="button" className="icon" disabled={rows.length === 1} aria-label="Xóa khổ"
            onClick={() => setRows(rows.filter(r => r !== row))}><Trash2 /></button>
        </div>)}
        {error && <p role="alert">{error}</p>}
        <button className="primary mt-4"><Play />Chạy so sánh</button>
      </Panel>
    </form>
    {run && <Comparison run={run} jobs={jobs} />}
  </div>
}
