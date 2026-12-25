import { describe, expect, it, vi } from "vitest"

// The dashboard has browser types only. Use just these two Node test APIs.
const { readFileSync } = await vi.importActual<{
  readFileSync(path: URL, encoding: "utf8"): string
}>("node:fs")
const { runInNewContext } = await vi.importActual<{
  runInNewContext(source: string, context: object): void
}>("node:vm")
const source = readFileSync(new URL("../../public/sw.js", import.meta.url), "utf8")
const location = { origin: "http://127.0.0.1:8080" }
function request(path: string, method = "GET", mode = "cors") {
  return { url: new URL(path, location.origin).href, method, mode }
}

function worker() {
  const cache = { match: vi.fn(), put: vi.fn<Cache["put"]>().mockResolvedValue(undefined), addAll: vi.fn() }
  const caches = {
    open: vi.fn(async () => cache),
    keys: async () => ["hpfn-shell-v1", "hpfn-shell-v2", "other"],
    delete: vi.fn(),
  }
  const fetch = vi.fn()
  const handlers: Record<string, (event: object) => void> = {}
  const self = {
    location, skipWaiting: vi.fn(), clients: { claim: vi.fn() },
    addEventListener(name: string, handler: (event: object) => void) { handlers[name] = handler },
  }
  const context = { self, caches, fetch, location, URL }
  runInNewContext(source, context)
  const { route } = context as typeof context & { route(req: ReturnType<typeof request>): string }
  function dispatch(name: string, req?: ReturnType<typeof request>) {
    const respond = vi.fn()
    handlers[name](name === "fetch" ? { request: req, respondWith: respond } : { waitUntil: respond })
    return respond
  }
  return { route, dispatch, self, caches, cache, fetch }
}

describe("service worker routing", () => {
  it.each([
    ["GET", "/", "navigate", "page"],
    ["GET", "/assets/index-abc.js", "cors", "asset"],
    ["GET", "/icons/icon-192.png", "cors", "static"],
    ["GET", "/dataset/set_000700.json", "cors", "skip"],
    ["POST", "/jobs?mode=quick", "cors", "skip"],
    ["GET", "/jobs/7/result", "cors", "skip"],
    ["GET", "/healthz", "cors", "skip"],
    ["GET", "https://example.com/x.js", "cors", "skip"],
    ["POST", "/", "navigate", "skip"],
    ["GET", "/jobs", "navigate", "skip"],
    ["GET", "/dataset", "navigate", "skip"],
    ["GET", "/assets/index-abc.js", "navigate", "page"],
  ])("%s %s (%s) -> %s", (method, path, mode, expected) => {
    expect(worker().route(request(path, method, mode))).toBe(expected)
  })

  it.each(["/jobs/7/result", "/dataset"])("leaves %s to the browser", path => {
    expect(worker().dispatch("fetch", request(path))).not.toHaveBeenCalled()
  })
})

describe("offline shell", () => {
  it("installs the shell and its first-load Vite bundles before taking over", async () => {
    const { dispatch, caches, cache, self } = worker()
    cache.match.mockResolvedValue(new Response(
      '<script src="/assets/index-a.js"></script><link href="/assets/index-b.css"><a href="/jobs">'
    ))
    await dispatch("install").mock.calls[0][0]
    expect(caches.open).toHaveBeenCalledWith("hpfn-shell-v2")
    expect(cache.addAll.mock.calls.flat(2)).toEqual([
      "/", "/manifest.webmanifest", "/icons/icon-192.png", "/icons/icon-512.png",
      "/icons/icon-maskable-512.png", "/assets/index-a.js", "/assets/index-b.css",
    ])
    expect(cache.addAll).toHaveBeenCalledBefore(self.skipWaiting)
  })

  it("only deletes obsolete HPFN caches before claiming clients", async () => {
    const { dispatch, caches, self } = worker()
    await dispatch("activate").mock.calls[0][0]
    expect(caches.delete.mock.calls).toEqual([["hpfn-shell-v1"]])
    expect(caches.delete).toHaveBeenCalledBefore(self.clients.claim)
  })

  it("falls back to the root page when navigation fails", async () => {
    const { dispatch, cache, fetch } = worker()
    const shell = new Response("offline")
    cache.match.mockResolvedValue(shell)
    fetch.mockRejectedValue(new TypeError("offline"))
    expect(await dispatch("fetch", request("/?x", "GET", "navigate")).mock.calls[0][0]).toBe(shell)
    expect(cache.match).toHaveBeenCalledWith("/")
    expect(fetch).toHaveBeenCalledBefore(cache.match)
  })

  it.each(["/assets/index-abc.js", "/icons/icon-192.png"])("uses cached %s without network", async path => {
    const { dispatch, cache, fetch } = worker()
    const hit = new Response("cached")
    cache.match.mockResolvedValue(hit)
    const req = request(path)
    expect(await dispatch("fetch", req).mock.calls[0][0]).toBe(hit)
    expect(cache.match).toHaveBeenCalledWith(req)
    expect(fetch).not.toHaveBeenCalled()
  })

  it.each([
    ["/?x", "navigate", 200, true],
    ["/?x", "navigate", 503, false],
    ["/assets/index-abc.js", "cors", 200, true],
    ["/assets/index-abc.js", "cors", 404, false],
    ["/other.png", "cors", 200, false],
  ] as const)("handles network response for %s (%s, %i)", async (path, mode, status, store) => {
    const { dispatch, cache, fetch } = worker()
    const req = request(path, "GET", mode)
    const response = new Response("network", { status })
    fetch.mockResolvedValue(response)
    expect(await dispatch("fetch", req).mock.calls[0][0]).toBe(response)
    expect(fetch).toHaveBeenCalledWith(req)
    if (store) {
      const [key, copy] = cache.put.mock.calls[0]
      expect(key).toBe(mode === "navigate" ? "/" : req)
      expect(copy).not.toBe(response)
      expect(await copy.text()).toBe("network")
    } else expect(cache.put).not.toHaveBeenCalled()
  })

  it("returns the live page even when the cache is full", async () => {
    const { dispatch, cache, fetch } = worker()
    const live = new Response("live")
    fetch.mockResolvedValue(live)
    cache.put.mockRejectedValue(new Error("quota"))
    expect(await dispatch("fetch", request("/", "GET", "navigate")).mock.calls[0][0]).toBe(live)
    expect(cache.match).not.toHaveBeenCalled()
  })

  it("keeps concurrent asset responses under their own keys when the second finishes first", async () => {
    const { dispatch, cache, fetch } = worker()
    const first = Promise.withResolvers<Response>()
    fetch.mockReturnValueOnce(first.promise).mockResolvedValueOnce(new Response("css"))
    const js = request("/assets/app.js")
    const css = request("/assets/app.css")
    const pending = dispatch("fetch", js).mock.calls[0][0]
    await dispatch("fetch", css).mock.calls[0][0]
    first.resolve(new Response("js"))
    await pending
    const writes = cache.put.mock.calls.map(async ([key, value]) => [key, await value.text()])
    expect(await Promise.all(writes)).toEqual([[css, "css"], [js, "js"]])
  })
})
