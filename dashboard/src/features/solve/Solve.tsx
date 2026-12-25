import { useEffect, useState, type FormEvent } from "react"
import { Download, Play } from "lucide-react"
import { ModeSwitch, Numeric, Panel, Progress, SourcePicker, sourceName, useSource, type JobsProps } from "../../components/Controls"
import { NestingLive, scanMs } from "../../components/NestingLive"
import { SheetView } from "../../components/SheetView"
import { expired, message, request, type Job, type Mode, type Source } from "../../lib/api"
import { setArea, type Piece, type Sheet } from "../../lib/area"
import { positive } from "../../lib/cost"
import { num } from "../../lib/format"
import { shouldScan } from "../../lib/progress"

function Pattern({ piece }: { piece: Piece }) {
  const { vertices, radius } = piece
  const xs = vertices?.map(p => p[0]) ?? [-radius!, radius!]
  const ys = vertices?.map(p => p[1]) ?? [-radius!, radius!]
  const x = Math.min(...xs), y = Math.min(...ys)
  const w = Math.max(...xs) - x, h = Math.max(...ys) - y
  return <figure>
    <svg viewBox={`${x} ${y} ${w} ${h}`} aria-label={piece.id}>
      {vertices ? <polygon points={vertices.join(" ")} transform={`translate(0 ${2 * y + h}) scale(1 -1)`} />
        : <circle r={radius} />}
    </svg>
    <figcaption>{piece.id} <span className="numeric">×{piece.quantity}</span></figcaption>
  </figure>
}

function Preview({ input }: { input: Sheet }) {
  return <Panel>
    <div className="heading"><h2>Mảnh rập trong một bộ</h2>
      <span className="numeric">{num(input.L)} × {num(input.W)} mm</span></div>
    <div className="grid-paper patterns">
      {input.pieces.map((piece, index) => <Pattern key={index} piece={piece} />)}
    </div>
    <p className="hint">Hình từng mảnh được thu phóng riêng. Chạy xếp để xem sơ đồ trên tấm vải.</p>
  </Panel>
}

function Completed({ job }: { job: Job }) {
  const { input, strict } = job.output!
  const [error, setError] = useState(() => job.expiresAt! <= Date.now() ? expired : "")
  const url = `/jobs/${job.id}/result`
  useEffect(() => {
    const timer = setTimeout(() => setError(expired), Math.max(0, job.expiresAt! - Date.now()))
    return () => clearTimeout(timer)
  }, [job.expiresAt])
  const metrics = [
    ["Bộ hợp lệ (Nf)", num(strict.Nf)],
    ["Bộ lỗi (Ne)", num(strict.Ne)],
    ["Vải thừa (WA)", num(strict.WA / 1e6, 3) + " m²"],
    ["Khe nhỏ nhất", strict.min_gap == null ? "–" : num(strict.min_gap, 4) + " mm"],
    ["Tận dụng vải", num(100 * strict.Nf * setArea(input.pieces) / (input.L * input.W), 2) + "%"],
  ]
  async function download() {
    try {
      const blob = await (await request(url)).blob()
      const link = document.createElement("a")
      link.href = URL.createObjectURL(blob)
      link.download = sourceName(job.task.source).replace(/\.json$/i, "_placements.json")
      link.click()
      setTimeout(() => URL.revokeObjectURL(link.href), 1000)
      setError("")
    } catch (e) { setError(message(e)) }
  }
  return <Panel>
    <div className="heading"><h2>Sơ đồ cắt</h2>
      <span className="numeric">{num(input.L)} × {num(input.W)} mm</span></div>
    <SheetView output={job.output!} />
    <dl className="metrics">{metrics.map(([key, value]) =>
      <div key={key}><dt>{key}</dt><dd>{value}</dd></div>)}</dl>
    {error && <p role="alert">{error}</p>}
    {error !== expired && <a className="action" href={url} download
      onClick={e => { e.preventDefault(); void download() }}><Download />Tải kết quả JSON</a>}
  </Panel>
}

// A batch/row key ties the live history and fallback timer to this selection alone.
function JobLayout({ job, input }: { job: Job; input?: Sheet }) {
  const [pending, setPending] = useState(!job.output)
  const reduced = typeof window !== "undefined" && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches
  const scanning = shouldScan(pending, !!job.output, !!reduced)
  useEffect(() => {
    if (!scanning) return
    const timer = setTimeout(() => setPending(false), scanMs + 300)
    return () => clearTimeout(timer)
  }, [scanning])
  if (job.output && !scanning) return <Completed job={job} />
  return <Panel>
    <h2>{scanning ? "Đang dựng sơ đồ cắt" : "Đang xếp sơ đồ"}</h2>
    <NestingLive job={job} input={input} reducedMotion={reduced} onScanEnd={() => setPending(false)} />
  </Panel>
}

export default function Solve({ store, jobs, first }: JobsProps & { first?: string }) {
  const [selection, select] = useState<Source[]>()
  const sources = selection ?? [first ?? ""]
  const single = sources.length === 1
  const loaded = useSource(single ? sources[0] : "")
  const [mode, setMode] = useState<Mode>("quick")
  const [length, setLength] = useState("")
  const [width, setWidth] = useState("")
  const [row, setRow] = useState(0)
  const selected = jobs[row]
  const live = selected && !selected.output && (selected.state === "queued" || selected.state === "running")
  const sameSource = single && selected?.task.source === sources[0]
  const selectedFile = useSource(live && !selected.task.base && !sameSource ? selected.task.source : "")
  const invalid = [length, width].some(v => v !== "" && !positive(+v))
  function submit(e: FormEvent) {
    e.preventDefault()
    if (invalid || !sources[0]) return
    setRow(0)
    store.start("solve", sources.map(source => ({
      mode, source, base: loaded?.input, L: length ? +length : undefined, W: width ? +width : undefined,
    })))
  }
  return <div className="workspace">
    <Panel>
      <form className="stack" onSubmit={submit} noValidate>
        <h2>Dữ liệu đầu vào</h2>
        <SourcePicker multiple value={sources} change={select} />
        {loaded?.error && <p role="alert">{loaded.error}</p>}
        <div>
          <div className="pair">
            <Numeric label="Chiều dài (mm)" optional value={length} change={setLength}
              placeholder={loaded?.input ? String(loaded.input.L) : "Theo tệp"} />
            <Numeric label="Khổ vải (mm)" optional value={width} change={setWidth}
              placeholder={loaded?.input ? String(loaded.input.W) : "Theo tệp"} />
          </div>
          <p className="hint">Để trống để giữ kích thước trong tệp.</p>
        </div>
        <ModeSwitch value={mode} change={setMode} />
        <button className="primary" disabled={!sources[0] || invalid}><Play />Chạy xếp</button>
      </form>
    </Panel>
    <div className="stack">
      {!!jobs.length && <Panel>
        <h2>Tiến độ xếp</h2>
        <div className="jobs">{jobs.map(job => <button key={job.id ?? job.row} aria-pressed={job.row === row}
          onClick={() => setRow(job.row)}>
          <span>{sourceName(job.task.source)}</span><Progress job={job} />
        </button>)}</div>
      </Panel>}
      {selected?.output || live
        ? <JobLayout key={`${selected.batch}-${selected.row}`} job={selected}
          input={sameSource ? loaded?.input : selectedFile?.input} />
        : loaded?.input ? <Preview input={loaded.input} />
        : !jobs.length && <Panel><div className="grid-paper empty">
          {single ? "Chọn tệp trong kho hoặc tải tệp JSON lên." : "Chạy xếp để xem sơ đồ từng tệp."}
        </div></Panel>}
    </div>
  </div>
}
