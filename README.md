# HPFN: giác sơ đồ cắt quần cho xưởng may

Ngày cập nhật: 2026-12-19

## TL;DR

- HPFN xếp nhiều bộ quần nhất có thể lên tấm vải 6000 × 1500 mm, khe tối thiểu 1 mm, trong 110 s mỗi file.
- Bản demo gồm engine Rust, server `hpfn-server` và website 4 màn hình, cài được như ứng dụng (PWA). Bấm đúp `run.bat` để bật, `stop.bat` để tắt, `public.bat` để có đường dẫn HTTPS cho người ngoài.
- Trên 1000 file train, cấu hình thi đạt 19 288 bộ, bằng 85,69 % trần diện tích. Không có output lỗi (đã kiểm tra trên máy).

## Chạy demo trên Windows

Máy cần có:

| Thành phần | Khi nào cần | Ghi chú |
|---|---|---|
| Windows 10 hoặc 11, x86-64 | Luôn cần | Bản server nhanh dùng lệnh AVX2. Máy không có AVX2 thì chạy với `-Plain`. |
| Server đã dựng | Luôn cần | `target-simd/release/hpfn-server.exe` hoặc `target/release/hpfn-server.exe`. Nếu chưa có, script tự dựng bản thường bằng `cargo`. |
| Website đã dựng | Luôn cần | Thư mục `web/`. Nếu chưa có, script tự dựng bằng Node 24. |
| Dữ liệu train | Luôn cần | Thư mục `data/train/` với 1000 file `set_000000.json` đến `set_000999.json`. |

### Bấm đúp để chạy

| Tệp | Tác dụng |
|---|---|
| `run.bat` | Bật server chạy ẩn ở `http://127.0.0.1:8080` và mở trình duyệt. Cửa sổ tự đóng sau vài giây; server vẫn chạy. Bấm lần nữa khi server đang chạy thì chỉ mở lại trình duyệt. |
| `stop.bat` | Tắt server và đường dẫn công khai. Chỉ tắt đúng tiến trình do `run.bat` hoặc `public.bat` mở. |
| `public.bat` | Như `run.bat`, thêm một đường dẫn HTTPS công khai và chép nó vào clipboard. Cửa sổ giữ nguyên để người dùng đọc đường dẫn. |

File `.bat` không mang được biểu tượng riêng. Lệnh `powershell -NoProfile -ExecutionPolicy Bypass -File tools\make-shortcuts.ps1 -Desktop` tạo ba lối tắt "HPFN - Bật", "HPFN - Tắt" và "HPFN - Công khai" có biểu tượng HPFN. Lối tắt nằm trong thư mục repo và trên màn hình nền. Lối tắt chứa đường dẫn của máy đang dùng, nên Git bỏ qua chúng.

### Cài như ứng dụng

Website là ứng dụng web cài được (PWA). Trên Edge hoặc Chrome, bấm nút "Cài ứng dụng" ở góc phải thanh trên cùng, hoặc biểu tượng cài trên thanh địa chỉ. Sau khi cài, HPFN có biểu tượng riêng và mở trong cửa sổ riêng. Khi server tắt, giao diện vẫn mở được và nhắc người dùng bấm `run.bat`.

Ứng dụng đã cài gắn với đúng địa chỉ đã mở. Bản cài từ `http://127.0.0.1:8080` cần `run.bat` chạy ở cổng 8080. Trên điện thoại, mở đường dẫn công khai của `public.bat` rồi chọn "Thêm vào màn hình chính".

Trên điện thoại, 4 màn hình chuyển xuống thanh tab ở đáy. Nội dung lùi vào vùng an toàn quanh tai thỏ, Dynamic Island và thanh vuốt của iPhone, Android. Ô nhập dùng chữ 16 px để iOS không tự phóng to; nút bấm cao ít nhất 44 px. Hình sơ đồ cắt vuốt ngang được.

### Đường dẫn công khai

`public.bat` thử Cloudflare Tunnel trước. Nếu Cloudflare lỗi, script tự chuyển sang Tailscale Funnel. Server vẫn chạy trên laptop, nên mọi lượt xếp có đủ số luồng của máy.

| Cách | Cần chuẩn bị | Đường dẫn |
|---|---|---|
| Cloudflare Tunnel (chính) | `cloudflared.exe` ở `target/tools/` hoặc trên PATH. Cài bằng `winget install --id Cloudflare.cloudflared`, hoặc tải từ trang phát hành chính thức của Cloudflare trên GitHub. Không cần tài khoản. | `https://<ngẫu nhiên>.trycloudflare.com`, đổi sau mỗi lần bật |
| Tailscale Funnel (dự phòng) | Cài Tailscale, đăng nhập, bật HTTPS và Funnel cho máy trong trang quản trị Tailscale. Làm một lần. | `https://<tên máy>.<tên mạng>.ts.net`, cố định |

Chọn cách cụ thể bằng `public.bat -Tunnel cloudflare` hoặc `public.bat -Tunnel tailscale`. Lưu ý khi trình bày:

- Bật `public.bat` trước giờ trình bày vài phút. Tên miền mới của Cloudflare cần khoảng 30 s để các máy chủ DNS đều nhận.
- Ai có đường dẫn cũng gửi được job. Chỉ bật trong buổi trình bày, rồi bấm `stop.bat`.
- Thử trước bằng mạng của địa điểm thi hoặc 4G của điện thoại.

### Chạy bằng dòng lệnh

```powershell
.\demo.cmd
```

Script khởi động server ở `http://127.0.0.1:8080` và mở trình duyệt. Nhấn Ctrl+C để dừng; script tắt server theo đúng mã tiến trình nó đã mở.

| Tùy chọn | Tác dụng |
|---|---|
| `-Port 8090` | Chạy ở cổng khác khi cổng 8080 đang bận. |
| `-NoBrowser` | Không tự mở trình duyệt. |
| `-Smoke` | Chạy bài kiểm tra đầu-cuối rồi thoát. Mã thoát 0 là đạt. |
| `-Rebuild` | Dựng lại server bản thường và website trước khi chạy. |
| `-Plain` | Dùng server bản thường thay cho bản AVX2. |

Trước khi lên trình bày, chạy `.\demo.cmd -Smoke`. Bài kiểm tra gọi server thật, xếp thật file set_000700 ở chế độ nhanh và kiểm tra: đủ 1000 file trong kho, chặn tên file sai, 0 bộ lỗi, khe nhỏ nhất từ 1 mm, ít nhất 25 bộ.

## Kịch bản demo 5 phút

| Bước | Màn hình | Thao tác | Điều cần chỉ cho người xem |
|---|---|---|---|
| 1 | Xếp sơ đồ | Chọn `set_000700.json`, chế độ Nhanh, bấm Xếp | Pha đang chạy và số bộ tăng dần. Khoảng 24 s ra 29 bộ, 0 bộ lỗi, khe nhỏ nhất 1,002 mm. |
| 2 | Kết quả đo | Mở tab | 10 file: 180 bộ. 25 file: HPFN 448 bộ, vải thừa 40,03 m² so với 50,32 m² của sparrow xếp cả tấm. Trên 1000 file, cấu hình thi đạt 19 288 bộ, bằng 85,69 % trần (đã kiểm tra trên máy). |
| 3 | Đơn hàng và tiền vải | Cỡ M = set_000700, cỡ L = set_000000, mỗi cỡ 240 bộ, vải kaki 62 000 đ/m, định mức hiện tại 21 và 25 bộ mỗi tấm | Đơn cần 17 tấm, 102 m, 6 324 000 đ. Tiết kiệm 5 tấm, 30 m, 1 860 000 đ so với định mức hiện tại. |
| 4 | Thử khổ vải | Khổ 1450, 1500, 1600 mm với giá 58 000, 62 000, 66 000 đ/m | Khổ 1600 mm rẻ nhất cho cả đơn dù giá mỗi mét cao nhất. |

Chế độ Nhanh dừng ở 45 s để demo gọn. Chế độ Thi đấu dùng đúng cấu hình nộp bài, dừng ở 110 s.

## Chạy theo luật thi bằng dòng lệnh

```powershell
cargo build --release --offline
.\target\release\hpfn.exe solve data\train\set_000700.json -o out\set_000700.json --cell-budget 35 --squeeze-secs 30 --strategy ab --pitch true --double 2 --race-secs 0 --threads 16 --lane-workers 2 --deadline 110
.\target\release\hpfn.exe validate data\train\set_000700.json out\set_000700.json --mode strict
```

Bản AVX2 nhanh hơn khoảng 2,1 lần ở bước kiểm va chạm. Lệnh dựng bản này:

```powershell
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3"
cargo +nightly build --release --offline --features simd --target-dir target-simd
```

## Kết quả chính

| Bộ file | Máy | Số bộ HPFN | Ghi chú |
|---|---|---|---|
| 10 file đội chọn | Ryzen 7 7840H | 180 (lần 1), 179 (lần 2) | sparrow xếp cả tấm: 167 bộ |
| 25 file mẫu | Ryzen 7 7840H | 448 | vải thừa 40,03 m²; sparrow 50,32 m²; xếp kệ 80,97 m² |
| 1000 file train, cấu hình thi | Máy hỗ trợ i9-12900K | 19 288 | 85,69 % trần diện tích, dùng 83,20 % diện tích vải, thừa 1 512,40 m². Trung bình 60,4 s mỗi file, chậm nhất 91,3 s (đã kiểm tra trên máy) |

Số liệu lấy từ các tệp CSV trong `results/`. Chi tiết từng file nằm ở Phụ lục A của Hồ Sơ Đăng Ký.

## Kiểm thử

| Lệnh | Phạm vi |
|---|---|
| `cargo test --release --offline` | Engine, validator, server (263 test đạt, 1 bỏ qua) |
| `npm.cmd --prefix dashboard test` | Logic website: tiền vải, chọn khổ, hàng đợi job, bộ nhớ đệm của service worker, thanh tiến độ (111 test) |
| `npm.cmd --prefix dashboard run typecheck` | Kiểu TypeScript |
| `.\demo.cmd -Smoke` | Server thật, website thật, một lần xếp thật |

## Thư mục

| Đường dẫn | Nội dung |
|---|---|
| `src/` | Engine HPFN, validator, dòng lệnh `hpfn`, server `hpfn-server` |
| `dashboard/` | Mã nguồn website (React, Vite, TypeScript, Tailwind) |
| `web/` | Website đã dựng, server phục vụ trực tiếp |
| `vendor/` | sparrow và jagua-rs, kèm ghi chú các chỗ đội sửa |
| `results/` | CSV kết quả đo |
| `docs/` | Hồ Sơ Đăng Ký, proposal sản phẩm, hình minh họa |
| `tools/` | Script tóm tắt kết quả, tính trần có tính khe, xuất Word |

## Tài liệu

- Hồ Sơ Đăng Ký: `docs/hpfn-ho-so-dang-ky-2026-12-19.md`
- Proposal sản phẩm cho xưởng may: `docs/hpfn-product-2026-12-19.md`
- Giấy phép thư viện bên thứ ba: `THIRD-PARTY-NOTICES.md`
