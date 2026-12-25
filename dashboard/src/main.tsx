import { createRoot } from "react-dom/client"
import "@fontsource/be-vietnam-pro/latin-400.css"
import "@fontsource/be-vietnam-pro/vietnamese-400.css"
import "@fontsource/be-vietnam-pro/latin-600.css"
import "@fontsource/be-vietnam-pro/vietnamese-600.css"
import "@fontsource/jetbrains-mono/latin-400.css"
import "./styles/tokens.css"
import App from "./App"

createRoot(document.getElementById("root")!).render(<App />)

if (import.meta.env.PROD && "serviceWorker" in navigator) {
  window.addEventListener("load", () => {
    void navigator.serviceWorker.register("/sw.js").catch(() => {})
  })
}
