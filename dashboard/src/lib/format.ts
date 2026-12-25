export function num(value: number, digits = 0) {
  return value.toLocaleString("vi-VN", { minimumFractionDigits: digits, maximumFractionDigits: digits })
}
export const money = (value: number) => num(value) + " đ"
export const meters = (value: number) => num(value, 2) + " m"
export const seconds = (ms: number) => num(ms / 1000, 2) + " s"
