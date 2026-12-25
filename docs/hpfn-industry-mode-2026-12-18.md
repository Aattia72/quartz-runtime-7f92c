# HPFN Industry mode: từ tấm thi đấu tới cuộn vải

2026-12-18 · Line · DRAFT
> Mục đích: mô tả Industry mode của HPFN: nó khác Competitive mode ở đâu, phần nào đã chạy được tính tới ngày 2026-12-18, và phần nào còn phải làm ở chung kết.

## TL;DR

- Competitive mode là bản dự thi: nhiều bộ nhất trên tấm 6000 × 1500 mm, xoay tự do, dừng trước 110 s. Industry mode dùng cùng engine cho xưởng: cuộn vải dài, khóa canh sợi, thời gian do người dùng chọn.
- Lõi của Industry mode đã chạy ở dòng lệnh. Khóa canh sợi làm tốn thêm 0,5 đến 4,6 % chiều dài vải ở viên gạch 4 bộ. Trên tấm thi đấu, nó làm mất 1 bộ ở cả hai file đã thử (đã kiểm tra trên máy).
- Phần còn phải làm là giao diện web, bước nén khi khóa canh sợi và bảng tính vải cho đơn hàng.

## Bối cảnh

Mẫu S1 của BTC ghi rõ: sản phẩm chung kết bắt buộc kế thừa sản phẩm vòng loại và phát triển thêm. Đội chọn Industry mode làm hướng phát triển thêm, vì nó dùng lại toàn bộ engine và trả lời nhu cầu thật của xưởng may.

Đề thi cho phép xoay mảnh góc bất kỳ trên một tấm cố định. Ở xưởng, vải đi theo cuộn, và mảnh rập phải nằm theo canh sợi của vải, nên chỉ được xoay 0° hoặc 180°. Một sơ đồ cắt được dùng lại cho nhiều lớp vải, nên xưởng chấp nhận chờ lâu hơn 2 phút để có sơ đồ tốt hơn.

## Hai chế độ, một engine

| | Competitive mode | Industry mode |
|---|---|---|
| Mục tiêu | Nhiều bộ nhất trên một tấm, chấm theo WA | Ít vải nhất cho một đơn hàng |
| Khổ vải | Tấm cố định 6000 × 1500 mm | Cuộn: khổ cố định, tìm chiều dài ngắn nhất cho N bộ |
| Góc xoay | Tự do | Khóa canh sợi: 0° hoặc 180° |
| Thời gian | Cứng: dừng trước 110 s | Mềm: người dùng chọn |
| Đầu ra | JSON cho checker | JSON và hình SVG của sơ đồ |
| Trạng thái | DONE, là bản dự thi | Lõi DONE ở dòng lệnh, giao diện OPEN |

```mermaid
flowchart LR
  A[Bộ rập JSON] --> B[Giải viên gạch]
  B --> C[Nhân đôi chu kỳ]
  C --> D{Chế độ}
  D -->|Competitive| E[Lát tấm 6000 mm]
  E --> F[Nén thêm một bộ]
  D -->|Industry| G[Lặp viên gạch theo cuộn]
  G --> H[Chiều dài cho N bộ]
  F --> I[Validator f64]
  H --> I
```

Cả hai chế độ dùng chung ba khối: giải viên gạch, nhân đôi chu kỳ và validator. Chúng chỉ khác ở bước cuối. Competitive mode lát viên gạch vào tấm cố định rồi nén để thêm một bộ. Industry mode lặp viên gạch dọc theo cuộn cho tới khi đủ số bộ của đơn hàng.

## Phần đã chạy được tính tới 2026-12-18

### Xếp cuộn và khóa canh sợi

Engine có lệnh xếp k bộ vào dải rộng 1500 mm sao cho dải ngắn nhất, và nhận danh sách góc xoay cho phép. Đội chạy 4 bộ trong 30 s trên laptop ngày 2026-12-18. Mọi kết quả đều qua validator, khe nhỏ nhất từ 1,010 mm (đã kiểm tra trên máy).

| File | Xoay tự do | Khóa 0° và 180° | Vải tốn thêm khi khóa |
|---|---|---|---|
| set_000000, 4 bộ | 784,8 mm | 821,0 mm | 4,6 % |
| set_000600, 4 bộ | 781,3 mm | 785,6 mm | 0,5 % |

Hình dưới là set_000000. Khi xoay tự do, các ống quần đứng dọc theo chiều rộng vải. Khi khóa canh sợi, chúng buộc phải nằm theo chiều dài cuộn:

![set_000000, 4 bộ: xoay tự do và khóa canh sợi](assets-2026-12-18/industry-strip-000.svg)

### Khóa canh sợi trên tấm thi đấu

Đội chạy cả quy trình trên tấm 6000 × 1500 mm với góc xoay khóa ở 0° và 180°, viên gạch 35 s, không có bước nén. Cả hai sơ đồ đều qua validator (đã kiểm tra trên máy).

| File | Xoay tự do, chưa nén | Xoay tự do, có nén | Khóa canh sợi, chưa nén |
|---|---|---|---|
| set_000000 (n_max 35) | 30 bộ | 31 bộ | 29 bộ |
| set_000600 (n_max 37) | 32 bộ | 32 bộ | 31 bộ |

Khóa canh sợi làm mất 1 bộ so với xoay tự do ở cả hai file. Hai file chưa đủ để kết luận cho cả tập dữ liệu.

### Định mức vải cho một đơn hàng

Viên gạch cho luôn định mức vải, vì nó lặp lại được vô hạn dọc theo cuộn. Ở set_000000, viên 12 bộ xoay tự do lặp lại sau mỗi 2334,0 mm (đã kiểm tra trên máy).

| Đơn hàng set_000000 | Cách cắt | Vải cần |
|---|---|---|
| 120 bộ | Cuộn: 10 viên gạch 12 bộ | 23,34 m |
| 120 bộ | Tấm 6 m: 4 tấm, mỗi tấm 31 bộ | 24,00 m, dư 4 bộ |

Tính theo mỗi bộ, viên gạch tốn 194,5 mm vải, còn tấm đã nén tốn 193,5 mm. Bước nén vì vậy cũng có ích cho cuộn vải, và đó là một việc của chung kết.

## Phần còn phải làm

| Việc | Vì sao cần | Trạng thái |
|---|---|---|
| Công tắc Competitive và Industry trên web | Industry mode mới chỉ chạy ở dòng lệnh | OPEN |
| Lệnh xếp cuộn cho N bộ | Engine mới xếp từng viên gạch; chưa tự ghép viên gạch thành sơ đồ cho cả đơn hàng | OPEN |
| Bước nén khi khóa canh sợi | Bước nén hiện tại xoay nhẹ từng mảnh; khi khóa canh sợi nó chỉ được dịch | OPEN |
| Bảng định mức vải | Quy số bộ ra mét vải cho đơn hàng người dùng nhập | OPEN |
| Đo khóa canh sợi trên tập lớn | Mới đo 2 file | OPEN |
| Xuất sơ đồ cho máy cắt | Hướng mở rộng, chưa cam kết | OPEN |

## Rủi ro

| Rủi ro | Hậu quả | Giảm thiểu |
|---|---|---|
| Khóa canh sợi làm viên gạch kém hơn nhiều ở một số bộ rập | Tốn vải hơn mức 0,5 đến 4,6 % đã đo | Đo trên tập lớn trước khi công bố con số |
| Xưởng cần ràng buộc đội chưa biết | Sơ đồ không cắt được ngay | Hỏi người làm nghề trước khi thiết kế giao diện |
| Thời gian mềm khiến người dùng chờ lâu | Trải nghiệm kém | Luôn có sơ đồ hợp lệ sau vài giây, rồi cải thiện dần |

## Quyết định và bước tiếp

| Việc | Ai làm | Trạng thái |
|---|---|---|
| Chọn Industry mode làm hướng phát triển thêm cho chung kết | Line | OPEN |
| Đo khóa canh sợi trên 50 file | Đội | OPEN |
| Thiết kế công tắc chế độ trên web | Đội | OPEN |

## Nguồn

- Mẫu S1 của BTC IT Hackathon 2026: yêu cầu sản phẩm chung kết kế thừa sản phẩm vòng loại (2026-12-18, đã kiểm tra trên máy).
- Lệnh xếp cuộn: `hpfn strip <input> --sets 4 --secs 30 --angles 0,180 -o <output>`; bỏ `--angles` để xoay tự do (2026-12-18, đã kiểm tra trên máy).
- Lệnh tấm thi đấu khóa canh sợi: `hpfn solve <input> -o <output> --cell-budget 35 --double 2 --race-secs 0 --deadline 110 --squeeze-secs 0 --cell-angles 0,180` (2026-12-18, đã kiểm tra trên máy).
- Log lần chạy bản chính set_000000: viên 12 bộ dài 2333,2 mm, bước lặp 2334,0 mm (2026-12-18, đã kiểm tra trên máy).
- README của sparrow: chế độ góc xoay rời rạc (2026-12-12, read).
