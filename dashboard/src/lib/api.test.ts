import { afterEach, expect, test, vi } from "vitest"
import { JobStore, checkFiles, request, readSource, runJob, type Task, type Runner } from "./api"

const input = { L: 6000, W: 1500, pieces: [{ id: "a", quantity: 1, radius: 10 }] }
const task: Task = { source: "set_000001.json", mode: "quick" }
const output = { input, placements: [], strict: { Nf: 3, Ne: 0, WA: 2, min_gap: null } }

function setup() {
  const pending: Array<ReturnType<typeof Promise.withResolvers<typeof output>>> = []
  const runner: Runner = async (_, update) => {
    const next = Promise.withResolvers<typeof output>()
    pending.push(next)
    update({ id: String(pending.length) })
    return next.promise
  }
  return { store: new JobStore(runner), pending }
}

test("one four-slot limit across tabs, queue takes the next free slot", async () => {
  const { store, pending } = setup()
  store.start("solve", [task, task, task])
  store.start("order", [task, task])
  expect(pending).toHaveLength(4)
  expect(store.snapshot().order[1].state).toBe("queued")
  pending[2].resolve(output)
  await vi.waitFor(() => expect(pending).toHaveLength(5))
})

test("out of order completions stay attached to their rows and IDs", async () => {
  const { store, pending } = setup()
  store.start("order", [task, task])
  pending[1].resolve(output)
  await vi.waitFor(() => expect(store.snapshot().order[1].state).toBe("done"))
  expect(store.snapshot().order[0].state).toBe("running")
  pending[0].resolve({ ...output, strict: { ...output.strict, Nf: 9 } })
  await vi.waitFor(() => expect(store.snapshot().order.map(j => [j.id, j.output?.strict.Nf])).toEqual([["1", 9], ["2", 3]]))
})

test("one failure preserves its sibling", async () => {
  const { store, pending } = setup()
  store.start("whatif", [task, task])
  pending[0].reject(new Error("Lỗi"))
  pending[1].resolve(output)
  await vi.waitFor(() => expect(store.snapshot().whatif.map(j => j.state)).toEqual(["failed", "done"]))
})

test("completion keeps its own expiry across row changes", async () => {
  const { store, pending } = setup()
  store.start("solve", [task, task])
  const start = Date.now()
  pending[0].resolve(output)
  await vi.waitFor(() => expect(store.snapshot().solve[0].expiresAt).toBeGreaterThanOrEqual(start + 3600000))
  const expiry = store.snapshot().solve[0].expiresAt
  pending[1].resolve(output)
  await vi.waitFor(() => expect(store.snapshot().solve[1].state).toBe("done"))
  expect(store.snapshot().solve[0].expiresAt).toBe(expiry)
})

test("rerun drops old queued work and ignores old completions without freeing active slots", async () => {
  const { store, pending } = setup()
  store.start("solve", Array(5).fill(task))
  store.start("solve", [task])
  expect(pending).toHaveLength(4)
  pending[0].resolve(output)
  await vi.waitFor(() => expect(store.snapshot().solve[0].id).toBe("5"))
  pending[4].resolve(output)
  pending[1].reject(new Error("cũ"))
  await vi.waitFor(() => expect(store.snapshot().solve).toMatchObject([{ id: "5", state: "done" }]))
  expect(pending).toHaveLength(5)
})

afterEach(() => { vi.unstubAllGlobals(); vi.useRealTimers() })

const file = new File(["{}"], "data.JSON")
test("malformed geometry cannot reach the preview", async () => {
  const bad = new File([JSON.stringify({ ...input, pieces: [{ vertices: [null] }] })], "bad.json")
  await expect(readSource(bad, new AbortController().signal)).rejects.toThrow("Dữ liệu JSON không hợp lệ.")
})
test("rejects invalid dimensions before submission", async () => {
  const bad = new File([JSON.stringify({ ...input, W: 0 })], "bad.json")
  await expect(readSource(bad, new AbortController().signal)).rejects.toThrow("lớn hơn 0")
})
test("case insensitive JSON up to 5 MiB", () => {
  expect(checkFiles([new File([new Uint8Array(5 * 1024 * 1024)], "data.JSON")])).toBe("")
})
test("max 10 files", () => {
  expect(checkFiles(Array(11).fill(file))).toBe("Mỗi lần chỉ gửi tối đa 10 tệp.")
})
test("rejects non-JSON files", () => {
  expect(checkFiles([new File([], "bad.txt")])).toBe("Hãy chọn các tệp có đuôi .json.")
})
test("local size and HTTP 413 give identical messages", async () => {
  const message = checkFiles([new File([new Uint8Array(5242881)], "large.json")])
  expect(message).toBe("Tệp vượt quá 5 MB. Hãy chọn tệp nhỏ hơn.")
  vi.stubGlobal("fetch", async () => new Response(null, { status: 413 }))
  await expect(request("/jobs")).rejects.toThrow(message)
})
test.each([404, 409])("job HTTP %i means expired", async status => {
  vi.stubGlobal("fetch", async () => new Response(null, { status }))
  await expect(request("/jobs/a/result")).rejects.toThrow("Kết quả đã hết hạn, hãy chạy lại")
})
test("a missing dataset is not an expired job", async () => {
  vi.stubGlobal("fetch", async () => new Response(null, { status: 404 }))
  await expect(request("/dataset/set_000000.json")).rejects.toThrow("Không tìm thấy tệp")
})

test("polls after 500 ms, stops on done, uses strict Nf instead of progress", async () => {
  vi.useFakeTimers()
  const responses = [input, { id: "test" }, { state: "running" }, { state: "done", best_n: 99 }, output, output]
  const fetcher = vi.fn(async () => Response.json(responses.shift()))
  vi.stubGlobal("fetch", fetcher)
  const result = runJob(task, () => {}, new AbortController().signal)
  await vi.advanceTimersByTimeAsync(499)
  expect(fetcher).toHaveBeenCalledTimes(3)
  await vi.advanceTimersByTimeAsync(501)
  expect((await result).strict.Nf).toBe(3)
  expect(fetcher).toHaveBeenCalledTimes(6)
})

function pollingStore(firstStatus: () => Response, count = 5) {
  vi.useFakeTimers()
  let submissions = 0
  const poll = vi.fn(firstStatus)
  vi.stubGlobal("fetch", async (path: string, options: RequestInit) => {
    if (options.method === "POST") return Response.json({ id: String(++submissions) })
    if (path === "/jobs/1") return poll()
    if (path.endsWith("/result") || path.endsWith("/report")) return Response.json(output)
    return Response.json({ state: "running" })
  })
  const store = new JobStore()
  store.start("solve", Array(count).fill({ ...task, base: input }))
  return { store, poll, submissions: () => submissions }
}

function brokenBody(error = new TypeError("network")) {
  return { ok: true, status: 200, json: async () => { throw error } } as unknown as Response
}

test("status body failures hold the slot and retry every 500 ms", async () => {
  let attempts = 0
  const { store, poll, submissions } = pollingStore(() => {
    if (++attempts <= 2) return brokenBody()
    return Response.json({ state: attempts === 3 ? "running" : "done" })
  })
  await vi.advanceTimersByTimeAsync(0)
  for (const attempt of [1, 2]) {
    expect(store.snapshot().solve[0].state).toBe("running")
    expect(submissions()).toBe(4)
    await vi.advanceTimersByTimeAsync(499)
    expect(poll).toHaveBeenCalledTimes(attempt)
    await vi.advanceTimersByTimeAsync(1)
    expect(poll).toHaveBeenCalledTimes(attempt + 1)
  }
  expect(store.snapshot().solve[0].state).toBe("running")
  expect(submissions()).toBe(4)
  await vi.advanceTimersByTimeAsync(500)
  expect(poll).toHaveBeenCalledTimes(4)
  expect(store.snapshot().solve[0].state).toBe("done")
  expect(store.snapshot().solve[4].id).toBe("5")
  expect(submissions()).toBe(5)
  store.stop()
})

test("malformed status JSON releases the slot without retry", async () => {
  const { store, poll, submissions } = pollingStore(() => brokenBody(new SyntaxError()))
  await vi.advanceTimersByTimeAsync(0)
  expect(store.snapshot().solve[0]).toMatchObject({ state: "failed", error: "Dữ liệu JSON không hợp lệ." })
  expect(submissions()).toBe(5)
  expect(store.snapshot().solve[4].id).toBe("5")
  await vi.advanceTimersByTimeAsync(500)
  expect(poll).toHaveBeenCalledTimes(1)
  store.stop()
})

test("abort during a status body retry wait stops polling", async () => {
  const { store, poll } = pollingStore(() => brokenBody(), 1)
  await vi.advanceTimersByTimeAsync(100)
  expect(store.snapshot().solve[0].state).toBe("running")
  expect(poll).toHaveBeenCalledTimes(1)
  store.stop()
  await vi.advanceTimersByTimeAsync(500)
  expect(poll).toHaveBeenCalledTimes(1)
})

test("fetch and status body failures share the 20-failure limit", async () => {
  let attempts = 0
  const { store, poll, submissions } = pollingStore(() => {
    if (++attempts % 2 === 1) throw new TypeError("fetch failed")
    return brokenBody()
  })
  await vi.advanceTimersByTimeAsync(9499)
  expect(poll).toHaveBeenCalledTimes(19)
  expect(store.snapshot().solve[0].state).toBe("running")
  expect(submissions()).toBe(4)
  await vi.advanceTimersByTimeAsync(1)
  expect(poll).toHaveBeenCalledTimes(20)
  expect(store.snapshot().solve[0]).toMatchObject({ state: "failed", error: "Mất kết nối tới máy chủ, hãy chạy lại." })
  expect(store.snapshot().solve[4].id).toBe("5")
  store.stop()
})

test("a decoded running status resets consecutive body failures", async () => {
  let attempts = 0
  const { store, poll } = pollingStore(() => {
    if (++attempts === 20) return Response.json({ state: "running" })
    if (attempts === 40) return Response.json({ state: "done" })
    return brokenBody()
  }, 1)
  await vi.advanceTimersByTimeAsync(19500)
  expect(poll).toHaveBeenCalledTimes(40)
  expect(store.snapshot().solve[0].state).toBe("done")
  store.stop()
})

test("two HTTP 500 polls hold the fourth slot until completion", async () => {
  let attempts = 0
  const { store, poll, submissions } = pollingStore(() => {
    if (++attempts <= 2) return new Response(null, { status: 500 })
    return Response.json({ state: attempts === 3 ? "running" : "done" })
  })
  for (const ms of [499, 500, 500]) {
    await vi.advanceTimersByTimeAsync(ms)
    expect(submissions()).toBe(4)
    expect(store.snapshot().solve.map(j => j.state)).toEqual(["running", "running", "running", "running", "queued"])
  }
  expect(poll).toHaveBeenCalledTimes(3)
  await vi.advanceTimersByTimeAsync(1)
  expect(store.snapshot().solve[0].state).toBe("done")
  expect(store.snapshot().solve[4].id).toBe("5")
  expect(submissions()).toBe(5)
  store.stop()
})

test("20 consecutive network errors fail the job and release its slot", async () => {
  const { store, poll, submissions } = pollingStore(() => { throw new TypeError("fetch failed") })
  await vi.advanceTimersByTimeAsync(9499)
  expect(poll).toHaveBeenCalledTimes(19)
  expect(store.snapshot().solve[0].state).toBe("running")
  expect(submissions()).toBe(4)
  await vi.advanceTimersByTimeAsync(1)
  expect(poll).toHaveBeenCalledTimes(20)
  expect(store.snapshot().solve[0]).toMatchObject({ state: "failed", error: "Mất kết nối tới máy chủ, hãy chạy lại." })
  expect(store.snapshot().solve[4].id).toBe("5")
  store.stop()
})

test.each([404, 409])("status HTTP %i expires immediately without retry", async status => {
  const { store, poll } = pollingStore(() => new Response(null, { status }), 1)
  await vi.advanceTimersByTimeAsync(1000)
  expect(poll).toHaveBeenCalledTimes(1)
  expect(store.snapshot().solve[0]).toMatchObject({ state: "failed", error: "Kết quả đã hết hạn, hãy chạy lại" })
  store.stop()
})

test("a successful poll resets consecutive failures", async () => {
  let attempts = 0
  const { store, poll } = pollingStore(() => {
    if (++attempts === 20) return Response.json({ state: "running" })
    if (attempts === 40) return Response.json({ state: "done" })
    return new Response(null, { status: 503 })
  }, 1)
  await vi.advanceTimersByTimeAsync(19500)
  expect(poll).toHaveBeenCalledTimes(40)
  expect(store.snapshot().solve[0].state).toBe("done")
  store.stop()
})

test("abort during a transient retry wait stops polling", async () => {
  const { store, poll } = pollingStore(() => { throw new TypeError("offline") }, 1)
  await vi.advanceTimersByTimeAsync(100)
  expect(store.snapshot().solve[0].state).toBe("running")
  store.stop()
  await vi.advanceTimersByTimeAsync(500)
  expect(poll).toHaveBeenCalledTimes(1)
})

test("abort while waiting prevents a further poll", async () => {
  vi.useFakeTimers()
  const responses = [input, { id: "test" }, { state: "running" }]
  const fetcher = vi.fn(async () => Response.json(responses.shift()))
  vi.stubGlobal("fetch", fetcher)
  const controller = new AbortController()
  const result = runJob(task, () => {}, controller.signal)
  await vi.advanceTimersByTimeAsync(100)
  controller.abort()
  await expect(result).rejects.toThrow()
  await vi.advanceTimersByTimeAsync(500)
  expect(fetcher).toHaveBeenCalledTimes(3)
})

test("failed status stops polling without requesting a report or result", async () => {
  const responses = [input, { id: "bad" }, { state: "failed" }]
  const fetcher = vi.fn(async () => Response.json(responses.shift()))
  vi.stubGlobal("fetch", fetcher)
  await expect(runJob(task, () => {}, new AbortController().signal)).rejects.toThrow("Không thể xếp")
  expect(fetcher).toHaveBeenCalledTimes(3)
})

test("submission uses the overridden dimensions and does not cache responses", async () => {
  const responses = [input, { id: "new" }, { state: "done" }, output, output]
  const calls: { path: string; options: RequestInit }[] = []
  vi.stubGlobal("fetch", async (path: string, options: RequestInit) => {
    calls.push({ path, options })
    return Response.json(responses.shift())
  })
  await runJob({ ...task, mode: "contest", L: 7000, W: 1200 }, () => {}, new AbortController().signal)
  expect(calls[1].path).toBe("/jobs?mode=contest")
  expect(JSON.parse(String(calls[1].options.body))).toEqual({ ...input, L: 7000, W: 1200 })
  expect(calls.every(c => c.options.cache === "no-store")).toBe(true)
})
