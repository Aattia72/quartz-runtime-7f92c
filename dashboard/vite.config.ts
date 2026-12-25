import { defineConfig } from "vite"
import react from "@vitejs/plugin-react"
import tailwindcss from "@tailwindcss/vite"

const server = "http://127.0.0.1:8080"
export default defineConfig({
  plugins: [react(), tailwindcss()],
  build: { outDir: "../web", emptyOutDir: true, assetsInlineLimit: 0 },
  server: { proxy: { "/jobs": server, "/dataset": server, "/healthz": server } },
})
