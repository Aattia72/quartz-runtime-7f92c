import { useState, type FormEvent } from "react"
import { Plus, Trash2 } from "lucide-react"
import { ModeSwitch, Numeric, Panel, Progress, SourcePicker, type JobsProps } from "../../components/Controls"
import { fabrics } from "../../data/fabrics"
import type { Job, Mode, Source } from "../../lib/api"
import { orderCost, orderTotals, positive, type Estimate } from "../../lib/cost"
import { meters, money, num } from "../../lib/format"

type Row = { key: number; size: string; source: Source; qty: string; current: string }
const newRow = (key: number): Row => ({ key, size: "", source: "", qty: "", current: "" })
const count = (value: string) => positive(+value) && Number.isSafeInteger(+value)

function Amounts({ value, compare }: { value: Estimate; compare: boolean }) {
  return <>
    <td>{num(value.sheets)}</td><td>{meters(value.meters)}</td><td>{money(value.cost)}</td>
    {compare && <>
      <td>{value.savedSheets == null ? "–" : num(value.savedSheets)}</td>
      <td>{value.savedMeters == null ? "–" : meters(value.savedMeters)}</td>
      <td>{value.savedCost == null ? "–" : money(value.savedCost)}</td>
    </>}
  </>
}

type OrderRun = { rows: Row[]; price: number; fabric: string }
function Estimates({ run, jobs }: { run: OrderRun; jobs: Job[] }) {
  const compare = run.rows.some(row => row.current)
  const values = jobs.map(({ output }, i) => output && orderCost({
    qty: +run.rows[i].qty, pricePerM: run.price, setsPerSheet: output.strict.Nf, lengthMm: output.input.L,
    currentSetsPerSheet: run.rows[i].current ? +run.rows[i].current : undefined,
  }))
  const total = orderTotals(values)
  return <Panel>
    <div className="heading"><h2>Ước tính tiền vải</h2><span>{run.fabric} · {money(run.price)}/m</span></div>
    <div className="scroll">
      <table>
        <thead><tr><th>Cỡ</th><th>Số bộ</th><th>Bộ/tấm</th><th>Số tấm</th><th>Vải</th><th>Tiền vải</th>
          {compare && <><th>Tấm tiết kiệm</th><th>Vải tiết kiệm</th><th>Tiền tiết kiệm</th></>}</tr></thead>
        <tbody>{jobs.map((job, i) => {
          const value = values[i]
          return <tr key={job.id ?? job.row}>
            <th>{run.rows[i].size}</th><td>{num(+run.rows[i].qty)}</td>
            {!value ? <td colSpan={compare ? 7 : 4}><Progress job={job} /></td>
              : "error" in value ? <td colSpan={compare ? 7 : 4} role="alert">{value.error}</td>
              : <><td>{num(job.output!.strict.Nf)}</td><Amounts value={value} compare={compare} /></>}
          </tr>
        })}</tbody>
        <tfoot><tr><th>Tổng</th>{total ? <>
          <td>{num(run.rows.reduce((sum, r) => sum + +r.qty, 0))}</td><td>–</td>
          <Amounts value={total} compare={compare} /></>
          : <td colSpan={compare ? 8 : 5}>chưa đủ</td>}</tr></tfoot>
      </table>
    </div>
    {compare && <p className="hint">Số âm là phần tăng thêm. Chỉ cộng phần tiết kiệm khi mọi cỡ có định mức xưởng.</p>}
  </Panel>
}

export default function Order({ store, jobs }: JobsProps) {
  const [rows, setRows] = useState([newRow(0)])
  const [fabric, setFabric] = useState(0)
  const [price, setPrice] = useState(String(fabrics[0].price))
  const [mode, setMode] = useState<Mode>("quick")
  const [run, setRun] = useState<OrderRun>()
  const [error, setError] = useState("")
  function update(row: Row, patch: Partial<Row>) {
    setRows(rows.map(item => item === row ? { ...item, ...patch } : item))
  }
  function submit(e: FormEvent) {
    e.preventDefault()
    if (rows.some(r => !r.size.trim() || !r.source)) return setError("Nhập cỡ và chọn tệp cho từng dòng.")
    if (!positive(+price) || rows.some(r => !count(r.qty) || (r.current && !count(r.current)))) {
      return setError("Nhập đơn giá dương và số bộ nguyên dương.")
    }
    setError("")
    setRun({ rows, price: +price, fabric: fabrics[fabric].name })
    store.start("order", rows.map(({ source }) => ({ source, mode })))
  }
  return <div className="stack">
    <form onSubmit={submit} noValidate className="stack">
      <Panel>
        <div className="heading"><h2>Chi tiết đơn hàng</h2>
          <button type="button" onClick={() => setRows([...rows, newRow(rows.at(-1)!.key + 1)])}><Plus />Thêm cỡ</button>
        </div>
        {rows.map(row => <div className="order-row" key={row.key}>
          <label>Cỡ<input placeholder="M" value={row.size} onChange={e => update(row, { size: e.target.value })} /></label>
          <SourcePicker value={[row.source]} change={([source]) => update(row, { source })} />
          <Numeric label="Số bộ đặt" whole value={row.qty} change={qty => update(row, { qty })} />
          <Numeric label="Bộ/tấm hiện tại của xưởng" optional whole value={row.current}
            placeholder="Không bắt buộc" change={current => update(row, { current })} />
          <button type="button" className="icon" disabled={rows.length === 1} aria-label="Xóa cỡ"
            onClick={() => setRows(rows.filter(r => r !== row))}><Trash2 /></button>
        </div>)}
      </Panel>
      <Panel>
        <div className="order-settings">
          <label>Loại vải<select value={fabric} onChange={e => {
            const index = +e.target.value
            setFabric(index)
            setPrice(String(fabrics[index].price ?? ""))
          }}>{fabrics.map((f, i) => <option key={f.name} value={i}>{f.name}</option>)}</select></label>
          <Numeric label="Đơn giá (đ/m)" value={price} change={setPrice} />
          <ModeSwitch value={mode} change={setMode} />
          <button className="primary">Tính</button>
        </div>
        <p className="hint">Giá tham khảo tra ngày 2026-12-18, xưởng sửa theo giá nhập thật.</p>
        {error && <p role="alert">{error}</p>}
      </Panel>
    </form>
    {run && <Estimates run={run} jobs={jobs} />}
  </div>
}
