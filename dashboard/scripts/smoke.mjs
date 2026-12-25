import assert from "node:assert/strict"
import { setTimeout as delay } from "node:timers/promises"
import { parseArgs } from "node:util"

let failures = 0

function fail(name, error) {
  failures++
  const reason = error.cause?.message ?? error.message
  console.log(`FAIL ${name}: ${reason.replace(/[\r\n]+/g, " ")}`)
}

async function check(name, test) {
  try {
    const value = await test()
    console.log("PASS " + name)
    return value
  } catch (error) {
    fail(name, error)
  }
}

async function smoke() {
  const { values } = parseArgs({ options: {
    base: { type: "string", default: "http://127.0.0.1:8080" },
    file: { type: "string", default: "set_000700.json" },
    mode: { type: "string", default: "quick" },
    "min-sets": { type: "string", default: "25" },
    timeout: { type: "string", default: "150" },
  } })
  const { file, mode } = values
  const base = values.base.replace(/\/$/, "")
  const minSets = Number(values["min-sets"])
  const timeout = Number(values.timeout) * 1000
  assert(["quick", "contest"].includes(mode), "expected --mode quick or contest")
  assert(values["min-sets"].trim() && Number.isInteger(minSets) && minSets >= 0, "invalid --min-sets")
  assert(Number.isInteger(timeout) && timeout > 0 && timeout <= 2147483647, "invalid --timeout")

  // Bound response bodies and polling sleeps as well as connection attempts.
  const signal = AbortSignal.timeout(timeout)
  async function request(path, options, expected = 200) {
    const response = await fetch(base + path, { ...options, signal })
    assert(response.status === expected, `${path} expected HTTP ${expected}, got ${response.status}`)
    return response
  }
  const json = async (path, options) => (await request(path, options)).json()
  const post = body => ({ method: "POST", headers: { "Content-Type": "application/json" }, body })

  await check("healthz", async () => {
    assert.equal((await (await request("/healthz")).text()).trim(), "ok")
  })
  await check("website", async () => {
    const html = await (await request("/")).text()
    assert(html.includes('id="root"'), "missing root element")
  })
  const manifest = await check("manifest", async () => {
    const response = await request("/manifest.webmanifest")
    assert.match(response.headers.get("content-type") ?? "", /manifest\+json/i)
    const manifest = await response.json()
    for (const key of ["name", "start_url", "display"]) assert(manifest[key], "missing " + key)
    for (const size of ["192x192", "512x512"]) {
      assert(manifest.icons.some(icon => icon.sizes === size), "missing icon " + size)
    }
    return manifest
  })
  for (const { src } of manifest?.icons ?? []) {
    await check(src, async () => {
      assert.match((await request(src)).headers.get("content-type") ?? "", /image\/png/i)
    })
  }
  await check("service worker", async () => {
    assert.match((await request("/sw.js")).headers.get("content-type") ?? "", /javascript/i)
  })
  await check("dataset", async () => {
    const { files } = await json("/dataset")
    assert(Array.isArray(files) && files.length === 1000, `expected 1000 files, got ${files?.length}`)
    assert(files.includes(file), "missing " + file)
  })
  await check("bad filename", () => request("/dataset/..%2FCargo.toml", {}, 400))
  await check("missing file", () => request("/dataset/set_999999.json", {}, 404))
  await check("bad mode", () => request("/jobs?mode=bogus", post("{}"), 400))

  const job = await check("solve", async () => {
    const problem = await json("/dataset/" + encodeURIComponent(file))
    const start = performance.now()
    const { id } = await json("/jobs?mode=" + mode, post(JSON.stringify(problem)))
    assert(id, "missing job id")
    const path = "/jobs/" + encodeURIComponent(id)
    while (true) {
      const { state, error, n_max } = await json(path)
      if (state === "done") {
        assert(Number.isInteger(n_max), "missing n_max")
        return { path, n_max, seconds: ((performance.now() - start) / 1000).toFixed(1) }
      }
      assert(state === "running", error || "job state " + state)
      await delay(1000, undefined, { signal })
    }
  })
  if (!job) return

  const strict = await check("report", async () => {
    const { strict } = await json(job.path + "/report")
    assert(strict, "missing strict report")
    return strict
  })
  if (strict) {
    const { Ne, Nf, min_gap } = strict
    await check("Ne", () => assert(Ne === 0, `expected 0, got ${Ne}`))
    await check("Nf", () => assert(Number.isInteger(Nf) && Nf >= minSets, `expected >= ${minSets}, got ${Nf}`))
    await check("min_gap", () => {
      assert(min_gap === null || (Number.isFinite(min_gap) && min_gap >= 1 - 1e-6), `invalid gap ${min_gap}`)
    })
  }
  await check("result", async () => {
    const { placements } = await json(job.path + "/result")
    assert(Array.isArray(placements) && placements.length > 0, "no placements")
  })
  if (!failures) {
    console.log(`SMOKE PASS file=${file} mode=${mode} sets=${strict.Nf}/${job.n_max} seconds=${job.seconds} min_gap=${strict.min_gap}`)
  }
}

try {
  await smoke()
} catch (error) {
  fail("options", error)
}
if (failures) {
  console.log(`SMOKE FAIL ${failures} checks`)
  process.exitCode = 1
}
