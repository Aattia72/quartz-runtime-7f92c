import { useEffect, useState, useSyncExternalStore } from "react"
import { BarChart3, Download, LayoutGrid, Moon, ReceiptText, Ruler, Sun } from "lucide-react"
import { JobStore, listFiles, message } from "./lib/api"
import Solve from "./features/solve/Solve"
import Results from "./features/results/Results"
import Order from "./features/order/Order"
import WhatIf from "./features/whatif/WhatIf"

const tabs = [
  { name: "Xếp sơ đồ", short: "Xếp", Icon: LayoutGrid },
  { name: "Kết quả đo", short: "Kết quả", Icon: BarChart3 },
  { name: "Đơn hàng & tiền vải", short: "Đơn hàng", Icon: ReceiptText },
  { name: "Thử khổ vải", short: "Khổ vải", Icon: Ruler },
]

interface BeforeInstallPromptEvent extends Event {
  prompt(): Promise<unknown>
}

export default function App() {
  const [tab, setTab] = useState(0)
  const [install, setInstall] = useState<BeforeInstallPromptEvent | null>(null)
  const [dark, setDark] = useState(() => localStorage.getItem("hpfn-theme") === "dark")
  const [files, setFiles] = useState<string[]>([])
  const [error, setError] = useState("")
  const [store] = useState(() => new JobStore())
  const jobs = useSyncExternalStore(store.subscribe, store.snapshot)

  useEffect(() => {
    function offerInstall(event: Event) {
      event.preventDefault()
      setInstall(event as BeforeInstallPromptEvent)
    }
    const installed = () => setInstall(null)
    window.addEventListener("beforeinstallprompt", offerInstall)
    window.addEventListener("appinstalled", installed)
    return () => {
      window.removeEventListener("beforeinstallprompt", offerInstall)
      window.removeEventListener("appinstalled", installed)
    }
  }, [])

  useEffect(() => {
    const theme = dark ? "dark" : "light"
    document.documentElement.dataset.theme = theme
    const surface = getComputedStyle(document.documentElement).getPropertyValue("--surface").trim()
    // The production CSS minifier can shorten six-digit surface colours.
    const color = surface.replace(/^#(.)(.)(.)$/, "#$1$1$2$2$3$3")
    document.querySelector('meta[name="theme-color"]')?.setAttribute("content", color)
    localStorage.setItem("hpfn-theme", theme)
  }, [dark])

  useEffect(() => {
    const controller = new AbortController()
    listFiles(controller.signal).then(setFiles).catch(e => {
      if (!controller.signal.aborted) setError(message(e))
    })
    function stop(event?: PageTransitionEvent) {
      if (event?.persisted) return
      controller.abort()
      store.stop()
    }
    window.addEventListener("pagehide", stop)
    return () => {
      window.removeEventListener("pagehide", stop)
      stop()
    }
  }, [store])

  return <>
    <header>
      <div className="wrap topbar">
        <strong className="brand inline-flex items-center gap-2">
          <img src="/icons/favicon.svg" alt="" width={28} height={28} className="shrink-0" />HPFN
        </strong>
        <nav aria-label="Chức năng">
          {tabs.map(({ name, short, Icon }, i) => <button key={name} aria-label={name}
            aria-current={tab === i ? "page" : undefined} onClick={() => setTab(i)}>
            <Icon aria-hidden="true" />
            <span className="tab-short">{short}</span>
            <span className="tab-full">{name}</span>
          </button>)}
        </nav>
        <div className="actions">
          {install && <button className="icon" aria-label="Cài ứng dụng" title="Cài ứng dụng"
            onClick={() => {
              void install.prompt().catch(() => {})
              setInstall(null)
            }}><Download /></button>}
          <button className="icon" aria-label={dark ? "Giao diện sáng" : "Giao diện tối"}
            onClick={() => setDark(!dark)}>{dark ? <Sun /> : <Moon />}</button>
        </div>
      </div>
    </header>
    <main className="wrap">
      <h1>{tabs[tab].name}</h1>
      {error && tab !== 1 && <p role="alert">Không tải được danh sách tệp. {error}</p>}
      <datalist id="dataset">{files.map(file => <option key={file} value={file} />)}</datalist>
      <div hidden={tab !== 0}><Solve store={store} jobs={jobs.solve} first={files[0]} /></div>
      {tab === 1 && <Results />}
      <div hidden={tab !== 2}><Order store={store} jobs={jobs.order} /></div>
      <div hidden={tab !== 3}><WhatIf store={store} jobs={jobs.whatif} /></div>
    </main>
  </>
}
