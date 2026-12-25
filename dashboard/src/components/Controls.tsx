import { useEffect, useState, type ReactNode } from "react"
import { Upload, X } from "lucide-react"
import { checkFiles, message, readSource, type Job, type JobStore, type Mode, type Source } from "../lib/api"
import type { Sheet } from "../lib/area"
import { positive } from "../lib/cost"
import { num } from "../lib/format"
import { budgetMs, remainingSeconds, timeFraction } from "../lib/progress"

export type JobsProps = { store: JobStore; jobs: Job[] }

export function Panel({ children }: { children: ReactNode }) {
  return <section className="rounded-lg border border-[var(--border)] bg-[var(--surface)]">{children}</section>
}

export function Numeric({ label, value, change, placeholder, optional, whole }: {
  label: string; value: string; change: (value: string) => void
  placeholder?: string; optional?: boolean; whole?: boolean
}) {
  const invalid = value !== "" && (!positive(+value) || (whole && !Number.isSafeInteger(+value)))
  return <label>{label}
    <input type="number" inputMode={whole ? "numeric" : "decimal"} step={whole ? 1 : "any"}
      required={!optional} min={whole ? 1 : 0} value={value} placeholder={placeholder}
      aria-invalid={!!invalid} onChange={e => change(e.target.value)} />
    {invalid && <span role="alert">{whole ? "Nhập số nguyên dương." : "Nhập số lớn hơn 0."}</span>}
  </label>
}

export function ModeSwitch({ value, change }: { value: Mode; change: (mode: Mode) => void }) {
  return <fieldset><legend>Chế độ</legend>
    <div className="switch">
      <button type="button" aria-pressed={value === "quick"} onClick={() => change("quick")}>Nhanh ({num(budgetMs.quick / 1000)} s)</button>
      <button type="button" aria-pressed={value === "contest"} onClick={() => change("contest")}>Thi đấu ({num(budgetMs.contest / 1000)} s)</button>
    </div>
  </fieldset>
}

export const sourceName = (source: Source) => typeof source === "string" ? source : source.name

export function SourcePicker({ value, change, multiple = false }: {
  value: Source[]; change: (sources: Source[]) => void; multiple?: boolean
}) {
  const [error, setError] = useState("")
  const source = value[0]
  return <div className="picker">
    <div className="flex flex-wrap items-end gap-2">
      {typeof source === "string" || !source
        ? <label className="grow basis-40">Tệp trong kho
          <input list="dataset" autoComplete="off" value={source || ""} placeholder="set_000000.json"
            onFocus={e => e.target.select()} onChange={e => { setError(""); change([e.target.value]) }} />
        </label>
        : <div className="selected-file">
          <span>{value.length === 1 ? source.name : `Đã chọn ${value.length} tệp`}</span>
          <button type="button" className="icon" aria-label="Bỏ chọn tệp" onClick={() => change([""])}><X /></button>
        </div>}
      <label className="upload"><Upload />Tải lên
        <input type="file" accept=".json,application/json" multiple={multiple}
          aria-label="Chọn tệp JSON" onChange={e => {
            const files = Array.from(e.target.files ?? [])
            e.target.value = ""
            if (!files.length) return
            const reason = checkFiles(files)
            setError(reason)
            change(reason ? [""] : files)
          }} />
      </label>
    </div>
    {multiple && <p className="hint">Tối đa 10 tệp, mỗi tệp tối đa 5 MB</p>}
    {error && <p role="alert">{error}</p>}
  </div>
}

export function useSource(source: Source) {
  const [loaded, setLoaded] = useState<{ source: Source; input?: Sheet; error?: string }>()
  useEffect(() => {
    if (!source) return
    const controller = new AbortController()
    readSource(source, controller.signal).then(input => {
      if (!controller.signal.aborted) setLoaded({ source, input })
    }).catch(e => {
      if (!controller.signal.aborted) setLoaded({ source, error: message(e) })
    })
    return () => controller.abort()
  }, [source])
  return loaded?.source === source ? loaded : undefined
}

const phases: Record<string, string> = {
  parse: "Đọc dữ liệu", shelf: "Xếp ban đầu", cells: "Tìm viên gạch", squeeze: "Nén thêm bộ",
  shrink: "Thu gọn sơ đồ", reach: "Thử thêm bộ", tail: "Xếp phần vải cuối",
  race: "Xếp lại cả tấm", validate: "Kiểm tra kết quả", done: "Hoàn tất", failed: "Thất bại",
}
const labels = { queued: "Chờ chạy", running: "Đang xếp", done: "Hoàn tất", failed: "Thất bại" }

export function StatusPill({ state }: { state: Job["state"] }) {
  return <span className={"pill " + state}>{labels[state]}</span>
}

export function phaseLabel(job: Job) {
  return job.state === "running" ? phases[job.phase ?? ""] ?? "Đang gửi" : labels[job.state]
}

export function ProgressBar({ job }: { job: Job }) {
  const percent = timeFraction(job) * 100
  return <span className="progress-track" role="progressbar" aria-label="Tiến độ xếp"
    aria-valuemin={0} aria-valuemax={100} data-state={job.state}
    aria-valuenow={job.state === "queued" ? undefined : Math.round(percent)}>
    <span style={{ width: `${percent}%` }} />
  </span>
}

export function Progress({ job }: { job: Job }) {
  const remaining = remainingSeconds(job)
  return <span className="progress">
    <StatusPill state={job.state} />
    {job.state === "running" && <span>{phaseLabel(job)}</span>}
    <ProgressBar job={job} />
    {job.n_max != null && job.n_max > 0 && <span className="numeric">{num(job.best_n ?? 0)} / {num(job.n_max)} bộ</span>}
    {remaining !== null && <small>còn ~{num(remaining)} s</small>}
    {job.state === "done" && <small>xong trong {num((job.elapsed_ms ?? 0) / 1000, 1)} s</small>}
    {job.error && <span role="alert">{job.error}</span>}
  </span>
}
