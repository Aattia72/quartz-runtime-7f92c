const shell = "hpfn-shell-v2"

async function install() {
  const cache = await caches.open(shell)
  await cache.addAll([
    "/", "/manifest.webmanifest", "/icons/icon-192.png", "/icons/icon-512.png",
    "/icons/icon-maskable-512.png",
  ])
  // Registration follows load, so the first page's hashed bundles missed the fetch handler.
  const html = await (await cache.match("/")).text()
  const bundles = [...html.matchAll(/(?:src|href)="(\/assets\/[^"]+)"/g)].map(match => match[1])
  await cache.addAll(bundles)
  await self.skipWaiting()
}

async function activate() {
  const names = await caches.keys()
  await Promise.all(names.filter(name => name.startsWith("hpfn-") && name !== shell)
    .map(name => caches.delete(name)))
  await self.clients.claim()
}

function route(request) {
  const { origin, pathname } = new URL(request.url)
  if (request.method !== "GET" || origin !== location.origin || pathname === "/healthz" ||
      /^\/(dataset|jobs)(\/|$)/.test(pathname)) return "skip"
  if (request.mode === "navigate") return "page"
  return pathname.startsWith("/assets/") ? "asset" : "static"
}

async function serve(request, kind) {
  const cache = await caches.open(shell)
  if (kind !== "page") {
    const hit = await cache.match(request)
    if (hit) return hit
  }
  let response
  try {
    response = await fetch(request)
  } catch (error) {
    if (kind === "page") return cache.match("/")
    throw error
  }
  if (response.ok && kind !== "static") {
    await cache.put(kind === "page" ? "/" : request, response.clone()).catch(() => {})
  }
  return response
}

self.addEventListener("install", event => event.waitUntil(install()))
self.addEventListener("activate", event => event.waitUntil(activate()))
self.addEventListener("fetch", event => {
  const kind = route(event.request)
  if (kind !== "skip") event.respondWith(serve(event.request, kind))
})
