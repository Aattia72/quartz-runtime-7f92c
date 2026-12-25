import type { Point, Sheet } from "./area"
import { positive } from "./cost"
import { withSheet } from "./whatif"

export type Mode = "quick" | "contest"
export type Source = string | File
export type Task = { source: Source; mode: Mode; W?: number; L?: number; base?: Sheet }
export type Placement = { set_id: number; piece_id: string } & (
  | { vertices: Point[]; center?: never } | { center: Point; vertices?: never }
)
type Report = { Nf: number; Ne: number; WA: number; min_gap: number | null }
export type Output = { input: Sheet; placements: Placement[]; strict: Report }
type Progress = { id?: string; phase?: string; elapsed_ms?: number; best_n?: number; n_max?: number }
type Status = Progress & { state: "running" | "done" | "failed"; mode: Mode }
export type Job = Progress & {
  batch: number
  row: number
  task: Task
  state: "queued" | Status["state"]
  output?: Output
  expiresAt?: number
  error?: string
}
export type Runner = (task: Task, update: (progress: Progress) => void, signal: AbortSignal) => Promise<Output>
type Scope = "solve" | "order" | "whatif"
const sizeError = "Tệp vượt quá 5 MB. Hãy chọn tệp nhỏ hơn."
export const expired = "Kết quả đã hết hạn, hãy chạy lại"

export function checkFiles(files: File[]) {
  if (files.length > 10) return "Mỗi lần chỉ gửi tối đa 10 tệp."
  if (files.some(f => !/\.json$/i.test(f.name))) return "Hãy chọn các tệp có đuôi .json."
  if (files.some(f => f.size > 5 * 1024 * 1024)) return sizeError
  return ""
}

export function message(error: unknown) {
  if (error instanceof TypeError) return "Không thể kết nối với máy chủ. Hãy bấm đúp run.bat để bật máy chủ."
  if (error instanceof SyntaxError) return "Dữ liệu JSON không hợp lệ."
  return error instanceof Error ? error.message : "Không thể hoàn tất."
}

class HttpError extends Error {
  readonly status: number

  constructor(status: number, message: string) {
    super(message)
    this.status = status
  }
}

export async function request(path: string, options?: RequestInit) {
  const response = await fetch(path, { cache: "no-store", ...options })
  const { status } = response
  if (status === 413) throw new HttpError(status, sizeError)
  if (path.startsWith("/jobs/") && [404, 409].includes(status)) throw new HttpError(status, expired)
  if (status === 404) throw new HttpError(status, "Không tìm thấy tệp trong kho.")
  if (!response.ok) throw new HttpError(status, `Máy chủ trả về lỗi ${status}.`)
  return response
}

export async function listFiles(signal: AbortSignal): Promise<string[]> {
  return (await (await request("/dataset", { signal })).json()).files
}

export async function readSource(source: Source, signal: AbortSignal): Promise<Sheet> {
  let input: Sheet
  if (typeof source === "string") {
    if (!/^set_\d{6}\.json$/.test(source)) throw Error("Chọn tệp trong kho hoặc tải tệp JSON lên.")
    input = await (await request("/dataset/" + encodeURIComponent(source), { signal })).json()
  } else {
    const error = checkFiles([source])
    if (error) throw Error(error)
    input = JSON.parse(await source.text())
  }
  const valid = input && Array.isArray(input.pieces) && input.pieces.length && input.pieces.every(p =>
    p && typeof p.id === "string" && positive(p.quantity) && (
      p.vertices == null ? positive(p.radius) :
        Array.isArray(p.vertices) && p.vertices.length >= 3 && p.vertices.length <= 2048 &&
        p.vertices.every(point => Array.isArray(point) && point.length === 2 && point.every(Number.isFinite))
    ))
  if (!valid) throw Error("Dữ liệu JSON không hợp lệ.")
  if (![input.L, input.W].every(positive)) throw Error("Chiều dài và khổ vải phải lớn hơn 0.")
  return input
}

function waitForPoll(signal: AbortSignal) {
  return new Promise<void>((resolve, reject) => {
    signal.throwIfAborted()
    const timer = setTimeout(() => {
      signal.removeEventListener("abort", abort)
      resolve()
    }, 500)
    function abort() {
      clearTimeout(timer)
      reject(signal.reason)
    }
    signal.addEventListener("abort", abort, { once: true })
  })
}

export const runJob: Runner = async (task, update, signal) => {
  const base = task.base ?? await readSource(task.source, signal)
  const input = withSheet(base, { W: task.W ?? base.W, L: task.L })
  if (![input.L, input.W].every(positive)) throw Error("Chiều dài và khổ vải phải lớn hơn 0.")
  const { id } = await (await request("/jobs?mode=" + task.mode, {
    method: "POST", signal, body: JSON.stringify(input),
  })).json()
  update({ id })
  const path = "/jobs/" + encodeURIComponent(id)
  let failures = 0
  for (;;) {
    let status: Status
    try {
      const response = await request(path, { signal })
      status = await response.json()
    } catch (error) {
      signal.throwIfAborted()
      if (error instanceof Error && error.name === "AbortError") throw error
      if (error instanceof SyntaxError) throw error
      if (error instanceof HttpError && error.status < 500) throw error
      // Keep the slot while the server may still be solving this job.
      if (++failures >= 20) throw Error("Mất kết nối tới máy chủ, hãy chạy lại.")
      await waitForPoll(signal)
      continue
    }
    failures = 0
    const { elapsed_ms, best_n, n_max, phase } = status
    update({ elapsed_ms, best_n, n_max, phase })
    if (status.state === "failed") throw Error("Không thể xếp. Kiểm tra dữ liệu và chạy lại.")
    if (status.state === "done") break
    await waitForPoll(signal)
  }
  const [result, report] = await Promise.all(["result", "report"].map(async part =>
    (await request(path + "/" + part, { signal })).json()
  ))
  return { input, placements: result.placements, strict: report.strict }
}

// A replaced batch loses its queued tasks. Already submitted jobs retain their
// slots until the server finishes, but cannot publish into the replacement.
export class JobStore {
  private batches: Record<Scope, Job[]> = { solve: [], order: [], whatif: [] }
  private listeners = new Set<() => void>()
  private waiting: { scope: Scope; job: Job }[] = []
  private active = 0
  private serial = 0
  private controller = new AbortController()
  private runner: Runner

  constructor(runner: Runner = runJob) { this.runner = runner }
  snapshot = () => this.batches
  subscribe = (listener: () => void) => {
    this.listeners.add(listener)
    return () => { this.listeners.delete(listener) }
  }
  stop = () => {
    this.waiting = []
    this.controller.abort()
  }

  private publish(scope: Scope, jobs: Job[]) {
    this.batches = { ...this.batches, [scope]: jobs }
    this.listeners.forEach(listener => listener())
  }

  start(scope: Scope, tasks: Task[]) {
    const batch = ++this.serial
    const jobs: Job[] = tasks.map((task, row) => ({ task, batch, row, state: "queued" }))
    this.waiting = this.waiting.filter(entry => entry.scope !== scope)
    this.waiting.push(...jobs.map(job => ({ scope, job })))
    this.publish(scope, jobs)
    this.pump()
  }

  private pump() {
    while (this.active < 4 && this.waiting.length) {
      const { scope, job } = this.waiting.shift()!
      this.active++
      void this.execute(scope, job)
    }
  }

  private async execute(scope: Scope, job: Job) {
    const { signal } = this.controller
    const update = (patch: Partial<Job>) => {
      const jobs = this.batches[scope]
      if (signal.aborted || jobs[job.row]?.batch !== job.batch) return
      const next = jobs.slice()
      next[job.row] = { ...jobs[job.row], ...patch }
      this.publish(scope, next)
    }
    try {
      update({ state: "running" })
      const output = await this.runner(job.task, update, signal)
      update({ state: "done", output, expiresAt: Date.now() + 3600000 })
    } catch (error) {
      update({ state: "failed", error: message(error) })
    } finally {
      this.active--
      this.pump()
    }
  }
}
