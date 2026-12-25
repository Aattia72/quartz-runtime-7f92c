import { memo, useEffect, useId, useMemo, useRef, type CSSProperties } from "react"
import type { Job } from "../lib/api"
import type { Piece, Sheet } from "../lib/area"
import { liveSetLayout, liveSheet, liveSlots, pieceMotion, showSweep, slotLayout, updateDropDelays } from "../lib/progress"
import { phaseLabel, ProgressBar } from "./Controls"
import { SheetView } from "./SheetView"

export const scanMs = 1350
type SetLayout = ReturnType<typeof liveSetLayout>

// Share geometry across copies while keeping each moving instance independent.
const Patterns = memo(function Patterns({ pieces, id, bounds }: {
  pieces: Piece[]; id: string; bounds: SetLayout["bounds"]
}) {
  return <defs>{pieces.map(({ vertices, radius }, i) => {
    const { x, y, w, h } = bounds[i]
    return <symbol key={i} id={`${id}-${i}`} viewBox={`${x} ${y} ${w} ${h}`}>
      {vertices ? <polygon points={vertices.join(" ")} transform={`translate(0 ${2 * y + h}) scale(1 -1)`} />
        : <circle r={radius} />}
    </symbol>
  })}</defs>
})

// The parent owns the latest-set highlight so a new arrival leaves earlier pieces untouched.
const SetPieces = memo(function SetPieces({ id, index, placements, starts }: {
  id: string; index: number; placements: SetLayout["placements"]; starts: number[]
}) {
  return placements.map(({ pattern, x, y, w, h }, i) => (
    <use key={i} href={`#${id}-${pattern}`} className="live-piece"
      x={x} y={y} width={w} height={h}
      style={{ "--tilt": `${pieceMotion(index, i).rotateDeg}deg`, animationDelay: `${starts[i]}ms` } as CSSProperties} />
  ))
})

export function NestingLive({ job, input, reducedMotion = false, onScanEnd }: {
  job: Job; input?: Sheet; reducedMotion?: boolean; onScanEnd?: () => void
}) {
  const id = useId()
  const { L, W, pieces } = liveSheet(job.task, job.output?.input ?? input)
  const { total, filled } = liveSlots(job)
  const { cols, rows } = slotLayout(total, L, W)
  const width = L / (cols || 1), height = W / (rows || 1)
  const hasSets = filled > 0
  const { bounds, placements } = useMemo(() => liveSetLayout(hasSets ? pieces : [], width, height),
    [hasSets, pieces, width, height])
  const visible = placements.length ? Math.min(filled, total) : 0
  const shown = useRef<number[][]>([])
  const delays = updateDropDelays(shown.current, visible, placements.length)
  useEffect(() => { shown.current = delays }, [delays])
  return <>
    <div className="progress live-progress">
      <span>{phaseLabel(job)}</span>
      <ProgressBar job={job} />
    </div>
    <div className="live-fabric">
      <svg className="sheet live-sheet" viewBox={`0 0 ${L} ${W}`} role="img" aria-label="Minh hoạ các bộ đã tìm được"
        style={{ "--drop-y": `${-0.6 * height}px` } as CSSProperties}>
        {visible > 0 && <Patterns id={id} pieces={pieces} bounds={bounds} />}
        {delays.map((starts, i) => {
          const hue = (i * 137.508 + 30) % 360
          return <g key={i} transform={`translate(${i % cols * width} ${Math.floor(i / cols) * height})`}
            fill={`hsl(${hue} 58% 67%)`} stroke={`hsl(${hue} 60% 31%)`}
            className={i === visible - 1 ? "live-latest" : undefined} style={{ animationDelay: `${starts[0]}ms` }}>
            <SetPieces id={id} index={i} placements={placements} starts={starts} />
          </g>
        })}
      </svg>
      {showSweep(!!job.output, reducedMotion) && <div className="live-sweep" aria-hidden="true">
        <span className="sweep-h" />
        <span className="sweep-v" />
      </div>}
      {!total && !job.output && <span className="live-loading">Đang đọc dữ liệu</span>}
      {job.output && <div className="live-scan" style={{ "--scan-duration": `${scanMs}ms` } as CSSProperties}>
        <div className="live-reveal"><SheetView output={job.output} small /></div>
        <div className="live-bar" onAnimationEnd={onScanEnd} />
      </div>}
    </div>
    <p className="hint">Hình mô phỏng các bộ đã tìm được. Sơ đồ cắt thật hiện ra khi xếp xong.</p>
  </>
}
