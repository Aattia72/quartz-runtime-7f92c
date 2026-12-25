import { memo } from "react"
import type { Output } from "../lib/api"
import { num } from "../lib/format"

export const SheetView = memo(function SheetView({ output, small = false }: { output: Output; small?: boolean }) {
  const { input: { L, W, pieces }, placements } = output
  const radii = new Map(pieces.map(p => [p.id, p.radius]))
  const ticks = Math.floor(L / 500)
  // CSS repeats the ticks so even long sheets have a bounded DOM.
  const labelStep = Math.max(1, Math.ceil(ticks / 6))
  const width = `min(100%, calc(var(--sheet-max-height) * ${L / W}))`
  const sheet = <div className={small ? "thumbnail" : "drawing"} style={small ? undefined : { width }}>
    <svg className="sheet" viewBox={`0 0 ${L} ${W}`} role="img" aria-label="Vị trí các mảnh rập trên vải">
      <g transform={`translate(0 ${W}) scale(1 -1)`}>
        {placements.map((p, i) => {
          const hue = (p.set_id * 137.508 + 30) % 360
          const paint = { fill: `hsl(${hue} 58% 67%)`, stroke: `hsl(${hue} 60% 31%)`,
            strokeWidth: small ? 0.25 : 0.65, vectorEffect: "non-scaling-stroke" }
          return p.center
            ? <circle key={i} cx={p.center[0]} cy={p.center[1]} r={radii.get(p.piece_id)} {...paint} />
            : <polygon key={i} points={p.vertices.join(" ")} {...paint} />
        })}
      </g>
    </svg>
    {!small && <div className="ruler numeric" aria-label="Thước đo theo chiều dài, đơn vị mm">
      <div style={{ backgroundSize: (500 / L * 100) + "% 100%" }} />
      {Array.from({ length: Math.floor(ticks / labelStep) + 1 }, (_, i) => {
        const mm = i * labelStep * 500
        const percent = mm / L * 100
        return <span key={mm} style={{ left: percent + "%", transform: `translateX(-${percent}%)` }}>{num(mm)}</span>
      })}
    </div>}
  </div>
  if (small) return sheet
  return <>
    <div className="sheet-scroll">{sheet}</div>
    <p className="hint sheet-hint">Vuốt ngang để xem cả tấm vải.</p>
  </>
})
