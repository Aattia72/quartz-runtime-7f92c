export type Point = [number, number]
export type Piece = { id: string; quantity: number } & (
  | { vertices: Point[]; radius?: never }
  | { radius: number; vertices?: never }
)
export type Sheet = { L: number; W: number; pieces: Piece[] }

function polygonArea(points: Point[]) {
  const twice = points.reduce((sum, [x, y], i) => {
    const [nx, ny] = points[(i + 1) % points.length]
    return sum + x * ny - y * nx
  }, 0)
  return Math.abs(twice) / 2
}

export function setArea(pieces: Piece[]) {
  return pieces.reduce((sum, p) => sum + p.quantity * (
    p.vertices ? polygonArea(p.vertices) : Math.PI * p.radius ** 2
  ), 0)
}
