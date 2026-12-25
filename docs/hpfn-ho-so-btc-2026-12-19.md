# THUYẾT MINH ĐỀ TÀI THAM GIA VÒNG LOẠI IT HACKATHON 2026

ĐẠI HỌC QUỐC GIA THÀNH PHỐ HỒ CHÍ MINH · TRƯỜNG ĐẠI HỌC QUỐC TẾ · Mẫu S1

## A. THÔNG TIN CHUNG

### A1. Tên Nhóm

`[Line điền tên nhóm]`

### A2. Tên đề tài

- Tên tiếng Việt: HPFN - Xếp bộ rập quần lên tấm vải bằng viên gạch tuần hoàn và nén tập thể chính xác.
- Tên tiếng Anh: HPFN (Hybrid Periodic-to-Free Nesting) - Periodic tiles and exact collective compaction for trouser marker making.

### A3. Nhóm trưởng

| Mục | Nội dung |
|---|---|
| Họ và tên | `[bổ sung sau]` |
| Khoa | `[bổ sung sau]` |
| Trường | `[bổ sung sau]` |
| Mã số sinh viên | `[bổ sung sau]` |
| Ngày, tháng, năm sinh | `[bổ sung sau]` |
| Nam/Nữ | `[bổ sung sau]` |
| Địa chỉ | `[bổ sung sau]` |
| Điện thoại | `[bổ sung sau]` |
| Email | `[bổ sung sau]` |

### A5. Thành viên Nhóm

Thành viên (KHÔNG bao gồm Nhóm trưởng)

| TT | Họ và tên | Mã số sinh viên | Khoa | Trường | Email | Số điện thoại |
|---|---|---|---|---|---|---|
| 1 | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` |
| 2 | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` |
| 3 | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` |
| 4 | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` |

## B. MÔ TẢ ĐỀ TÀI

### B1. Tổng quan tình hình nghiên cứu trong, ngoài nước

**B1.1 Bài toán của đề**

Đề [8] cho 2 phút để xếp các bộ rập quần lên tấm 6000 × 1500 mm. Các mảnh có thể lõm, được xoay tự do, cách nhau ít nhất 1 mm và không được lật.

Với n bộ đủ loại và số lượng mảnh, vải thừa WA = L·W − n·A_bộ. WA chỉ giảm khi thêm trọn bộ.

BTC ưu tiên tổng WA thấp, xét thời gian nếu chênh dưới 0,01 mm². Sai định dạng, có bộ vi phạm hoặc quá 120 s thì mất cả tấm.

Trần diện tích bằng ⌊L·W / A_bộ⌋, bỏ qua khe.

**Bảng 1. Thống kê 1000 file train (đã kiểm tra trên máy).**

| Đại lượng | Giá trị |
|---|---|
| Loại mảnh mỗi bộ | 6 đến 16 |
| Số đỉnh mỗi loại mảnh | trung vị 36, lớn nhất 96 |
| Trần diện tích | nhỏ nhất 6, trung vị 21, lớn nhất 44 bộ |
| Tổng số mảnh trên tấm khi đạt trần diện tích | trung vị 483, lớn nhất 1428 |
| Mật độ cần để đạt trần diện tích | trung vị 0,978 |

![Hình 1. Tám loại mảnh của một bộ quần trong set_000600, vẽ cùng tỉ lệ](assets-2026-12-14/input-600-pieces.svg)

**B1.2 Ngoài nước**

Các nghiên cứu [1], [2], [3] dùng hình học, mô hình toán và quy hoạch phi tuyến. Trên TROUSERS, sparrow [4] đạt mật độ 91,73 % sau 20 phút với 3 luồng (cited).

HPFN mở rộng cách lặp mảnh giống nhau [5] sang nhóm mảnh khác hình và dùng phép chiếu ràng buộc [6] để giữ khe 1 mm.

**B1.3 Trong nước**

Qua 150 sơ đồ của 30 đơn áo T-shirt, Nguyễn Thị Lệ [7] ghi nhận sơ đồ càng nhiều sản phẩm, định mức vải càng giảm (cited).

**B1.4 Các hướng xếp rập**

**Bảng 2. So sánh các hướng xếp trên 25 file mẫu (trần 526 bộ).**

| Hướng | Hạn chế | Số đo của đội |
|---|---|---|
| Xếp kệ | Bỏ trống hốc | 351 bộ, 66,7 % trần (đã kiểm tra trên máy) |
| No-fit polygon và heuristic | Phụ thuộc góc xoay [1] (theo một nguồn, chưa kiểm) | Chưa chạy |
| sparrow cả tấm | 500 đến 1400 mảnh trong 2 phút | 420 bộ, 79,8 % trần (đã kiểm tra trên máy) |
| Lặp một bộ | Phí vải ở mép | 418 bộ theo bước lặp đã đo (đã kiểm tra trên máy) |
| Học máy | Cần dữ liệu có nhãn | Chưa chạy |
| HPFN | Chưa đạt trần | 448 bộ, 85,2 % trần (đã kiểm tra trên máy) |

**B1.5 Vấn đề còn tồn tại**

- Với 100 s, sparrow đạt 79,8 % trần trên 25 file (đã kiểm tra trên máy).
- Nới hình để giữ khe khiến trung vị khe gần nhất đạt 1,11 đến 1,15 mm (đã kiểm tra trên máy).

### B2. Ý tưởng khoa học, tính cấp thiết và tính mới

**B2.1 Tính cấp thiết**

Bảng 3 dùng số đo laptop ngày 2026-12-18 (đã kiểm tra trên máy) và giá kaki 62 000 đồng/m (located).

**Bảng 3. Đơn hàng trên set_000000: số tấm 6 m và tiền vải theo từng cách xếp.**

| Đơn hàng | Xếp kệ, 25 bộ mỗi tấm | sparrow xếp cả tấm, 29 bộ mỗi tấm | HPFN, 31 bộ mỗi tấm | HPFN bớt được so với sparrow |
|---|---|---|---|---|
| 120 bộ | 5 tấm, 30 m | 5 tấm, 30 m | 4 tấm, 24 m | 6 m, 372 000 đồng |
| 121 bộ | 5 tấm, 30 m | 5 tấm, 30 m | 4 tấm, 24 m | 6 m, 372 000 đồng |
| 1 000 bộ | 40 tấm, 240 m | 35 tấm, 210 m | 33 tấm, 198 m | 12 m, 744 000 đồng |
| 10 000 bộ | 400 tấm, 2 400 m | 345 tấm, 2 070 m | 323 tấm, 1 938 m | 132 m, khoảng 8,2 triệu đồng |

Nén set_000000 từ 30 lên 31 bộ mỗi tấm giúp đơn 121 bộ giảm từ 5 xuống 4 tấm.

**B2.2 Từ khối lặp đến xếp tự do**

HPFN lặp khối dọc tấm rồi bỏ ranh giới giữa các khối, dịch và xoay từng mảnh để gom khe thừa.

**B2.3 Kiến trúc hệ thống**

![Hình 2. Kiến trúc HPFN: lối vào, sáu bước của engine trên trục thời gian 110 s, thư viện nền](assets-2026-12-18/architecture.svg)

**Bảng 4. Công nghệ theo từng lớp của kiến trúc và giấy phép.**

| Lớp | Công nghệ | Vai trò | Giấy phép |
|---|---|---|---|
| Engine xếp | Rust (edition 2024) | Sáu bước của engine, chạy song song theo nhóm luồng | Của đội |
| Thư viện xếp tự do | sparrow 0.3.0 (đội có chỉnh sửa và ghi lại) | Tách chồng lấn và nén | MIT |
| Hình học va chạm | jagua-rs 2.0.0 | Kiểm chồng lấn và khe | MPL-2.0 (dùng nguyên bản) |
| Server | axum 0.8, tokio 1, tower-http 0.6 | Nhận file, báo tiến độ, trả sơ đồ | MIT |
| Dòng lệnh và dữ liệu | clap 4, serde 1, serde_json 1, rand 0.10 | Chạy lô, đọc và ghi JSON | MIT hoặc Apache-2.0 |
| Website | React, Vite, Tailwind CSS, lucide-react, TypeScript, font OFL | Bốn màn hình, cài được như ứng dụng | MIT; lucide-react ISC; TypeScript Apache-2.0; font OFL-1.1 |
| Đường dẫn công khai khi demo | cloudflared; Tailscale dự phòng | Cho giám khảo mở web trên điện thoại | Apache-2.0; BSD-3-Clause |
| Các thư viện Rust còn lại | 166 thư viện từ crates.io | Phụ trợ | MIT, Apache-2.0, BSD, Zlib hoặc Unicode |

Web và dòng lệnh dùng chung engine, mỗi nhóm 2 luồng. Đến 110 s, engine trả sơ đồ hợp lệ có nhiều bộ nhất đã tìm được.

**B2.4 Sáu bước của engine**

**Bước 1. Xếp kệ (vài mili giây).** Engine xếp các hình chữ nhật bao mảnh thành cột để có ngay sơ đồ hợp lệ.

**Bước 2. Giải viên gạch (35 s).** Bốn nhóm chạy sparrow song song cho 1, 2, 3 và 4 bộ. Mỗi nhóm tìm dải ngắn nhất trên khổ 1500 mm. Với set_000000, viên 3 bộ có 36 mảnh, cả tấm có 372 mảnh.

![Hình 3. Viên gạch 3 bộ của set_000000 đặt trong khung tấm vải: cả bài toán thu về 36 mảnh này](assets-2026-12-18/tile-000.svg)

**Bước 3. Nhân đôi (2 lần, mỗi lần 10 s).** Engine nhân đôi viên ngắn nhất tính theo mỗi bộ. sparrow lồng các mảnh ở mép nối. Engine chỉ nhận viên mới nếu ngắn hơn hai bản cũ đặt cạnh nhau.

**Bước 4. Bước lặp và lát (dưới 1 s).** Với mỗi viên và bản xoay 180°, p(u, v) là dịch chuyển ngang nhỏ nhất đặt v sau u mà vẫn giữ khe 1 mm. Nếu hai mảnh cách nhau r < 1 mm, engine loại khoảng bán kính 1 − r quanh điểm thử. Engine làm tròn lên khi khoảng còn lại hẹp hơn 0,01 mm.

Trạng thái (n, v) chứa n bộ, kết thúc bằng v. Mép trái của v bằng mép trái của u cộng p(u, v), không nhỏ hơn vạch “clear”. Vạch này bằng mép phải xa nhất của các viên trước u cộng 1 mm.

Quy hoạch động ưu tiên mép trái nhỏ nhất, nếu hòa thì so vạch “clear”. Chọn n lớn nhất có mép phải cuối không vượt 6000 mm.

**Bước 5. Nén tập thể (tối đa 30 s).** Engine thử thêm 1 bộ nếu (chiều dài − 6000) / chiều dài không quá 2 %. Mỗi bước đẩy mép phải vào 0,25 đến 1 mm rồi xét các cặp đỉnh và cạnh cách nhau dưới 1,002 mm.

Với khe thiếu s mm, engine tách mảnh theo pháp tuyến một lượng λ = ω·s / (w_A + w_B). Trọng số w tính cả quán tính xoay, ω từ 1,8 đến 1,9. Nếu sau 3000 lượt quét vẫn thiếu quá 0,0001 mm, engine lùi và giảm nửa bước. Nhánh dừng khi bước đẩy dưới 0,02 mm.

**Bước 6. Bộ kiểm và sửa (vài mili giây).** Bộ kiểm 64 bit đọc JSON, kiểm tra từng bộ có đủ loại và số lượng mảnh. Sai lệch sau xoay và dời không vượt 1e-7 mm. Mọi đỉnh phải trong tấm, mọi khe từ 1 + 1e-5 mm.

Với nhóm xung đột tối đa 20 bộ, engine tìm tập hợp lệ lớn nhất. Với nhóm lớn hơn, engine loại dần bộ nhiều xung đột nhất.

**B2.5 Gom khe thừa trên cả tấm**

Dãy 31 bộ của set_000000 dài 6033,5 mm, vượt 33,5 mm. Nén 0,38 s đưa cả 31 bộ vào 6000 mm (đã kiểm tra trên máy). Engine chọn nhánh đầu tiên đạt 6000 mm và qua bộ kiểm. Nếu cả sáu nhánh thất bại, engine giữ kết quả lát.

![Hình 4. set_000000 trước và sau bước nén: 31 bộ từ 6033,5 mm về 6000 mm](assets-2026-12-18/squeeze-000.svg)

![Hình 5. Vùng Z ở mép phải, phóng to; vạch đỏ đứt là mép tấm ở 6000 mm](assets-2026-12-18/squeeze-000-zoom.svg)

**B2.6 Các lựa chọn thiết kế**

**Bảng 5. Bảy lựa chọn thiết kế của HPFN.**

| Cách thường gặp | HPFN | Bằng chứng (đã kiểm tra trên máy) | Trạng thái |
|---|---|---|---|
| Xếp cả tấm | Xếp trong viên gạch | 25 file, 420 so với 448 bộ | Đã có |
| Sao chép nguyên | Nhân đôi và trộn cỡ viên | set_000700 từ 24 đến 28 bộ lên 29 | Đã có |
| Giảm chiều dài | Tăng số bộ nguyên | 160 file thêm 39 bộ | Đã có |
| Nới hình, 32 bit | Biên gốc, 64 bit | Sau nén từ 1,0019 mm | Đã có |
| Có thể thiếu output | Giữ sơ đồ hợp lệ | 1000 file, 0 output lỗi | Đã có |
| Trần diện tích | Trần có khe | 249 file hạ trần | Đã có |
| AI đặt mảnh | Chia thời gian | 16 trên 18 file thiếu trên 90 mm bị kẹt | Hướng phát triển (C7) |

**B2.7 Tính mới**

**Bảng 6. Năm điểm mới và số đo.**

| Điểm mới | Nội dung | Số đo (đã kiểm tra trên máy) | Trạng thái |
|---|---|---|---|
| Nhân đôi và lát trộn cỡ viên | Nén lại mép nối | set_000700 còn 819,4 mm so với 822,3 mm | Đã có |
| Nén tập thể | Dịch và xoay đồng thời | 160 file thêm 39 bộ, 0 file giảm | Đã có |
| Chia thời gian | Theo log từng bước | 25 file từ 93,0 xuống 61,5 s mỗi file, từ 444 lên 448 bộ | Đã có |
| Bộ kiểm độc lập | Loại bộ vi phạm | 0 output lỗi | Đã có |
| Trần có khe | Tính viền 0,5 mm theo [9] | Giảm 1 bộ ở 249 trên 1000 file | Đã có |

### B3. Kết quả nghiên cứu sơ khởi

**B3.1 Máy đo và cách chạy**

**Bảng 7. Hai máy đo (đã kiểm tra trên máy).**

| Mục | Laptop | Máy hỗ trợ |
|---|---|---|
| Vai trò | Chạy web, đo 10, 25 và 160 file | Đo 1000 file |
| CPU | AMD Ryzen 7 7840H, 8 nhân 16 luồng | Intel Core i9-12900K, 16 nhân 24 luồng |
| RAM | 16 GB DDR5-5600 | 64 GB |
| Hệ điều hành | Windows 11 Pro | Windows |
| Luồng sử dụng | 16 | 16 |
| GPU | Không dùng | Không dùng |

Cả hai máy chạy Rust 64 bit, AVX2. Đội đo từ lúc nhận file tới khi kiểm xong. Xếp kệ lấy từ bước 1, sparrow chạy riêng 100 s mỗi file.

**B3.2 Sáu bước trên set_000700**

Mỗi bộ có 6 loại mảnh, tổng 11 mảnh. Trần diện tích là 34 bộ. Đội đo trên laptop ngày 2026-12-18 (đã kiểm tra trên máy).

**Bảng 8. Lượt đầu trên set_000700.**

| Bước | Kết quả | Số bộ hợp lệ | Xong ở giây |
|---|---|---|---|
| Xếp kệ | 231 mảnh | 21 | 0,007 |
| Giải viên gạch | Viên 2 bộ dài 410,6 mm, ngắn nhất theo mỗi bộ | 21 | 35 |
| Nhân đôi lần 1 | Viên 4 bộ dài 819,4 mm | 21 | 45,1 |
| Nhân đôi lần 2 | Viên 8 bộ dài 1639,7 mm | 21 | 55,5 |
| Lát | Chọn trong 12 biến thể, dãy dài 5925,9 mm | 29 | 56,6 |
| Nén tập thể | Dãy 30 bộ dài 6121,6 mm, vượt 1,99 %. Một nhánh tới 6000 mm sau 9,6 s | 30 | 66,1 |
| Kiểm | 0 bộ vi phạm, khe nhỏ nhất 1,0020 mm, vải thừa 1,281 m² | 30 | 66,1 |

![Hình 6. set_000700 với xếp kệ 21 bộ, sparrow 27 bộ và HPFN 30 bộ](assets-2026-12-18/demo-700-compare.svg)

![Hình 7. Sơ đồ cuối của HPFN trên set_000700: 30 bộ trên tấm 6000 × 1500 mm](assets-2026-12-18/demo-700-final.svg)

**B3.3 Mười file đội chọn**

Trần từ 9 đến 39 bộ (đã kiểm tra trên máy).

**Bảng 9. Mười file đội chọn: tổng hợp.**

| Đại lượng | Xếp kệ | sparrow xếp cả tấm | HPFN lần 1 | HPFN lần 2 |
|---|---|---|---|---|
| Tổng số bộ, trần 207 | 135 (65,2 %) | 167 (80,7 %) | 180 (87,0 %) | 179 (86,5 %) |
| Tổng vải thừa | 33,05 m² | 20,00 m² | 14,61 m² | 14,87 m² |
| Tỉ lệ dùng vải | 63,3 % | 77,8 % | 83,8 % | 83,5 % |
| Thời gian trung bình | dưới 0,1 s | 98,7 s | 60,3 s | 59,1 s |
| File nén thêm 1 bộ | Không áp dụng | Không áp dụng | 023, 029, 700 | 023, 029 |

![Hình 8. Số bộ từng file và trần diện tích (vạch đỏ)](assets-2026-12-18/chart-pick10.svg)

Cả hai lần, HPFN thắng sparrow ở 9 file và hòa ở set_000238.

**B3.4 So sánh trên 25 file mẫu**

Đội lấy các file cách đều 20, bắt đầu từ set_000000 (đã kiểm tra trên máy).

**Bảng 10. 25 file mẫu, trần diện tích 526 bộ.**

| Cách xếp | Số bộ | % trần | Vải thừa | Thời gian mỗi file |
|---|---|---|---|---|
| Xếp kệ | 351 | 66,7 % | 80,97 m² | dưới 0,1 s |
| Lặp một bộ | 418 | 79,5 % | không tính | suy từ viên 1 bộ |
| sparrow xếp cả tấm | 420 | 79,8 % | 50,32 m² | trung bình 98,6 s |
| HPFN | 448 | 85,2 % | 40,03 m² | trung bình 61,5 s, trung vị 60,1 s, chậm nhất 91,2 s |

![Hình 9. Số bộ theo cách xếp trên 25 file mẫu](assets-2026-12-18/chart-compare25.svg)

Nén tăng từ 443 lên 448 bộ. HPFN hơn sparrow nhiều nhất ở set_000240 (4 bộ).

**B3.5 Bước nén trên 160 file mẫu**

Đội đo cùng lượt trên laptop ngày 2026-12-18 (đã kiểm tra trên máy).

**Bảng 11. 160 file mẫu trước và sau bước nén.**

| Đại lượng | Trước bước nén | Sau bước nén |
|---|---|---|
| Số bộ trên 160 file | 2947 | 2986 (+39, +1,32 %) |
| So với trần 3500 bộ | 84,20 % | 85,31 % |
| Tỉ lệ dùng vải | 81,71 % | 82,74 % |
| Khe nhỏ nhất | từ 1,010 mm | từ 1,0019 mm |
| Thời gian mỗi file | không áp dụng | trung vị 57,5 s |

![Hình 10. Kết quả và thời gian nén trên 160 file](assets-2026-12-18/chart-squeeze160.svg)

Trong 63 file thử nén, 39 file thành công trong 17 s đầu. Engine bỏ qua 97 file vượt ngưỡng 2 %. Nén kẹt ở 24/160 file, tốn thêm khoảng 21 s mỗi file (đã kiểm tra trên máy).

Khi dãy vượt tấm dưới 70 mm, 30/31 file nén được. Khi vượt trên 90 mm, 16/18 file kẹt (đã kiểm tra trên máy).

**B3.6 1000 file train, cấu hình thi**

Máy hỗ trợ chạy từ 2026-12-18 15:10 đến 2026-12-19 07:58 (đã kiểm tra trên máy).

**Bảng 12. Hai lượt chạy trên 1000 file train (đã kiểm tra trên máy).**

| Đại lượng | Bước nén tắt (2026-12-17) | Cấu hình thi (2026-12-18 đến 2026-12-19) |
|---|---|---|
| Trần diện tích | 22 508 bộ | 22 508 bộ |
| Sau xếp kệ | 15 051 (66,87 %) | 15 051 (66,87 %) |
| Số bộ trước bước nén | 18 986 (84,35 %) | 19 062 (84,69 %) |
| Số bộ cuối | 18 986 (84,35 %) | 19 288 (85,69 %) |
| Tổng vải thừa | 1 633,46 m² | 1 512,40 m² |
| Tỉ lệ dùng vải | 81,85 % | 83,20 % |
| Output lỗi | 0 | 0 |
| Thời gian trung bình mỗi file | 58,1 s | 60,4 s |
| Thời gian trung vị | 57,9 s | 57,2 s |
| Thời gian ở mốc 95 % | 63,5 s | 86,0 s |
| File chậm nhất | 71,6 s | 91,3 s |
| File vượt 110 s | 0 | 0 |

Trong lượt thi, nén thêm 226 bộ trên 226 file, không file nào giảm. Thời gian nén thành công có trung vị 0,8 s, dài nhất 17,3 s (đã kiểm tra trên máy).

Hai lượt khác nhau từ trước khi nén. So với lượt tắt nén ngày 2026-12-17, tổng tăng 302 bộ. Chỉ set_000001 giảm từ 24 xuống 23 bộ (đã kiểm tra trên máy).

Có 62/1000 file nén hơn 29,0 s mà không thêm bộ (đã kiểm tra trên máy).

Nhóm trần 6 đến 10 bộ đạt 83,9 % trần, trung bình 55,9 s mỗi file. Nhóm 31 đến 44 bộ đạt 86,4 %, trung bình 63,5 s (đã kiểm tra trên máy).

![Hình 11. Số bộ thiếu so với trần và thời gian trên 1000 file train](assets-2026-12-19/chart-train1000.svg)

**B3.7 Độ ổn định**

sparrow dùng điểm xuất phát ngẫu nhiên.

**Bảng 13. Độ lệch giữa các lượt (đã kiểm tra trên máy).**

| Phép đo | Kết quả |
|---|---|
| 10 file đội chọn | Cùng số bộ ở 9 trên 10 file |
| set_000700 | 30 và 29 bộ. Lần 2, viên 2 bộ dài 413,3 mm thay vì 410,6 mm. Dãy 30 bộ vượt 2,20 %, quá ngưỡng 2 % nên không nén |
| 40 file mẫu, hai phiên bản liên tiếp | Số bộ trước bước nén giống nhau ở cả 40 file |

**B3.8 Trần có tính khe 1 mm**

Khe 1 mm cho phép bao mỗi mảnh bằng một viền rộng 0,5 mm mà các viền không chồng nhau. Theo bất đẳng thức Brunn-Minkowski [9], mảnh diện tích A sau khi thêm viền chiếm ít nhất (√A + 0,5·√π)². Các viền nằm trong tấm nới ra 0,5 mm mỗi phía.

n_khe = ⌊(L·W + L + W + π/4) / Σ qᵢ·(√Aᵢ + 0,5·√π)²⌋, với Aᵢ và qᵢ là diện tích và số lượng của loại mảnh i trong một bộ.

**Bảng 14. Trần diện tích và trần có tính khe trên 1000 file train.**

| Đại lượng trên 1000 file train | Trần diện tích | Trần có tính khe |
|---|---|---|
| Tổng trần số bộ | 22 508 | 22 259 |
| File hạ trần | không áp dụng | 249 file, mỗi file giảm 1 bộ |
| Cấu hình thi (19 288 bộ) so với trần | 85,69 % | 86,65 % |
| Bước nén tắt ngày 2026-12-17 (18 986 bộ) so với trần | 84,35 % | 85,30 % |
| Số file đạt trần trong từng lượt | 0 | 0 |

Đội tính trần ngày 2026-12-19 (đã kiểm tra trên máy). Công thức vẫn coi mỗi mảnh như hình tròn cùng diện tích.

**B3.9 Website**

**Bảng 15. Bốn màn hình của website (đã chạy thử trên laptop với server thật, 2026-12-19).**

| Màn hình | Đầu vào | Kết quả |
|---|---|---|
| Xếp sơ đồ | Chọn JSON, khổ vải và chế độ nhanh 45 s hoặc thi 110 s | Tiến độ, sơ đồ, bảng kiểm và JSON |
| Kết quả đo | Chọn lượt đo | Tổng hợp, phân bố và số liệu từng file |
| Đơn hàng và tiền vải | Cỡ, rập, số bộ, giá, định mức | Số tấm, mét vải, tiền và chênh lệch |
| Thử khổ vải | Khổ và giá mỗi mét | Tổng tiền và khổ rẻ nhất |

Trên Edge ngày 2026-12-19, set_000700 chạy riêng ở chế độ nhanh được 29 bộ trong 23 đến 24 s. Khi chia luồng, có lần chỉ đạt 28 bộ (đã kiểm tra trên máy).

![Hình 12. set_000700 ở chế độ nhanh, 29 bộ và bảng kiểm (ảnh chụp bản đã có)](assets-2026-12-19/web-solve.png)

Đơn cỡ M và L, mỗi cỡ 240 bộ, bớt 30 m và 1 860 000 đồng so với xếp kệ (đã kiểm tra trên máy).

![Hình 13. Tiền vải hai cỡ so với định mức (ảnh chụp bản đã có)](assets-2026-12-19/web-order.png)

![Hình 14. Phân bố và kết quả từng file trên 1000 file (ảnh chụp bản đã có)](assets-2026-12-19/web-results.png)

![Hình 15. Màn hình xếp sơ đồ trên điện thoại, nền tối (ảnh chụp bản đã có)](assets-2026-12-19/web-solve-390-dark.png)

**B3.10 Các thử nghiệm đã loại**

**Bảng 16. Bảy phương án đã đo.**

| Thử nghiệm | Kết quả | Lý do (tôi đoán) |
|---|---|---|
| Xếp lại cả tấm | 0/50 file tăng | Thiếu thời gian |
| Giải viên 2–3 lần | Thêm 1–2 bộ/25 file | Dao động |
| Nén 90 s | Thiếu 8–16 mm | Sát giới hạn |
| Ngưỡng 3 % | 0/25 file tăng | Thiếu khe |
| Đặt lại mảnh nhỏ | 0/15 file tăng | Mất chỗ |
| Dời mảnh kẹt | 0/17 file tăng | Thiếu hốc |
| Đổi dãy viên | Lệch 0–3 mm | Mật độ tương đương |

### B4. Tài liệu tham khảo

**Hình học, thuật toán và mô phỏng**

1. Bennell, J. A. và Oliveira, J. F. (2008). The geometry of nesting problems: A tutorial. European Journal of Operational Research, 184(2), 397-415. DOI 10.1016/j.ejor.2006.11.038.
2. Leao, A. A. S., Toledo, F. M. B., Oliveira, J. F., Carravilla, M. A. và Alvarez-Valdés, R. (2020). Irregular packing problems: A review of mathematical models. European Journal of Operational Research, 282(3), 803-822. DOI 10.1016/j.ejor.2019.04.045.
3. Imamichi, T., Yagiura, M. và Nagamochi, H. (2009). An iterated local search algorithm based on nonlinear programming for the irregular strip packing problem. Discrete Optimization, 6(4), 345-361. DOI 10.1016/j.disopt.2009.04.002.
4. Gardeyn, J., Vanden Berghe, G. và Wauters, T. (2025). An open-source heuristic to reboot 2D nesting research. arXiv:2509.13329.
5. Costa, M. T., Gomes, A. M. và Oliveira, J. F. (2009). Heuristic approaches to large-scale periodic packing of irregular shapes on a rectangular sheet. European Journal of Operational Research, 192(1), 29-40. DOI 10.1016/j.ejor.2007.09.012.
6. Müller, M., Heidelberger, B., Hennix, M. và Ratcliff, J. (2007). Position based dynamics. Journal of Visual Communication and Image Representation. DOI 10.1016/j.jvcir.2007.01.005.

**Định mức vải, đề thi và cơ sở tính trần**

7. Nguyễn Thị Lệ (2019). Ảnh hưởng của thông số sơ đồ giác tới định mức vải áo T-shirt trong may công nghiệp. Tạp chí Khoa học và Công nghệ, Trường Đại học Công nghiệp Hà Nội, số 50.
8. Ban tổ chức IT Hackathon 2026 (2026). Đề thi vòng loại, thể lệ và bộ 1000 file train.
9. Gardner, R. J. (2002). The Brunn-Minkowski inequality. Bulletin of the American Mathematical Society, 39(3), 355-405. DOI 10.1090/S0273-0979-02-00941-2.

**Nguồn số liệu của đội**

- Đề thi vòng loại, thể lệ và Mẫu S1 của IT Hackathon 2026 (2026-12-18, đã kiểm tra trên máy).
- 1000 file train của BTC (2026-12-04, đã kiểm tra trên máy).
- Ghi chép "Ứng dụng cho doanh nghiệp" của đội: 6 ý tưởng ứng dụng (2026-12-18, tài liệu nội bộ, chưa kiểm với xưởng).
- Dữ liệu set_000000 ghi số lượng/số đỉnh của từng mảnh trong Hình 18 (đã kiểm tra trên máy) — piece0 2/5, piece1 2/74, piece2 1/48, piece3 1/29, piece4 4/53, piece5 2/4.
- 10 file đội chọn, hai lượt và sparrow gốc (2026-12-18, đã kiểm tra trên máy).
- So sánh trên 25 file (2026-12-15 đến 2026-12-18, đã kiểm tra trên máy).
- Bản dự phòng không AVX2 (2026-12-15 đến 2026-12-18, đã kiểm tra trên máy).
- 160 file mẫu, bốn nhóm 40 file trên laptop (2026-12-18, đã kiểm tra trên máy).
- Bảng 3, Bảng 23 và Bảng 24 dùng số đo laptop trên set_000000 và set_000600 (2026-12-18, đã kiểm tra trên máy).
- Hai lượt đo 1000 file và trần tính từ đề (2026-12-19, đã kiểm tra trên máy).
- Web không ghi file ra đĩa ở chế độ mặc định (2026-12-19, đã kiểm tra trên máy).

**Trang tham khảo về thư viện và ngành may**

- Giấy phép các thư viện ở Bảng 4 (2026-12-19, đã kiểm tra trên máy).
- Mục [1], [2], [3], [5], [6], [7], [9] ở B4: thông tin xuất bản và DOI (2026-12-18, located).
- Mục [4]: arXiv 2509.13329, TROUSERS 91,73 % trong 20 phút với 3 luồng (2026-12-04, cited); tài liệu sparrow (2026-12-14, read).
- Giá vải tham khảo trên website từ dongphucnamphuong.com, vaithunthienminh.com, vaiphelieu.com và hoangngocdiep.vn (2026-12-18, located).
- ASTM, [Standard Practice for Sewn Products Pattern Data Interchange-Data Format](https://store.astm.org/d6673-04.html) (D6673) (2026-12-19, theo một nguồn, chưa kiểm; trang cửa hàng ghi bản D6673-10 đã rút năm 2019).
- Textile Learner, [Fabric Marker Layout: Rules for Cutting, Grain & Matching](https://textilelearner.net/?p=28709) (2026-12-19, theo một nguồn, chưa kiểm).

### B5. Kế hoạch và phương pháp nghiên cứu

**B5.1 Mục tiêu**

**Bảng 17. Chỉ tiêu của đề tài trên 1000 file train (đã kiểm tra trên máy).**

| Chỉ tiêu | Bước nén tắt (2026-12-17) | Cấu hình thi (2026-12-18/19) | Mục tiêu đã đặt | Đạt |
|---|---|---|---|---|
| Số bộ so với trần diện tích | 84,35 % | 85,69 % | từ 85,3 % | Đạt |
| Tổng vải thừa | 1 633,46 m² | 1 512,40 m² | dưới 1560 m² | Đạt |
| Output lỗi | 0 | 0 | 0 | Đạt |
| File chậm nhất | 71,6 s | 91,3 s | dưới 110 s | Đạt |
| Thời gian trung bình | 58,1 s | 60,4 s | dưới 65 s | Đạt |

**B5.2 Nội dung**

**Nội dung 1: Engine xếp sơ đồ (viên gạch, lát, nén) - Đã có**

- Mục tiêu nội dung: Xếp được nhiều bộ rập quần nhất có thể trên tấm vải, giữ đủ mảnh trong mỗi bộ và bảo đảm khe cắt.
- Phương pháp: Engine xếp kệ để có ngay sơ đồ hợp lệ, rồi dùng sparrow để xếp khít các bộ rập thành từng “viên gạch”. Engine nhân đôi viên có chiều dài mỗi bộ nhỏ nhất và dùng quy hoạch động để chọn dãy viên lát dọc tấm vải. Khi thử thêm một bộ, engine dịch và xoay các mảnh trên cả tấm để gom khe thừa. Nếu nén không thành công, engine giữ kết quả lát.

**Nội dung 2: Bộ kiểm và bộ đo trên dữ liệu BTC (10, 25, 160, 1000 file) - Đã có**

- Mục tiêu nội dung: Kiểm tra tính hợp lệ của sơ đồ và đo số bộ, lượng vải thừa cùng thời gian chạy trên dữ liệu BTC.
- Phương pháp: Bộ kiểm đọc JSON, kiểm tra loại và số lượng mảnh của từng bộ, vị trí các đỉnh trong tấm và khe giữa các mảnh. Đội so sánh HPFN với xếp kệ và sparrow trên hai tập 10 và 25 file, đồng thời so sánh số bộ trước và sau bước nén trên 160 file. Trên 1000 file, đội đo từ lúc nhận file đến khi kiểm xong và so sánh cấu hình thi với lượt tắt bước nén. Đội đối chiếu kết quả web với từng lượt đo và so tiền vải cùng đơn trên từng khổ.

**Nội dung 3: Website bốn màn hình - Đã có**

- Mục tiêu nội dung: Cho phép người dùng xếp sơ đồ, xem kết quả đo, tính tiền vải theo đơn hàng và so sánh các khổ vải.
- Phương pháp: Màn hình xếp sơ đồ nhận file JSON, khổ vải và chế độ chạy, rồi hiển thị tiến độ, sơ đồ và bảng kiểm. Màn hình kết quả đo hiển thị số liệu tổng hợp và chi tiết từng file theo lượt đo. Màn hình đơn hàng tính số tấm, số mét vải và tiền vải theo cỡ. Màn hình thử khổ vải so sánh tổng tiền để tìm khổ rẻ nhất.

**Nội dung 4: Hướng phát triển ưu tiên 1 (C1, C2, C9, C10, N1)**

- Mục tiêu nội dung: Phát triển HPFN để chia bàn cắt cho đơn nhiều cỡ, tối ưu sơ đồ trước khi cắt, khóa canh sợi trên web, cắt cả đơn theo cuộn và trao đổi rập với hệ CAD.
- Phương pháp: Đội dự kiến giải song song các tổ hợp cỡ rồi dùng quy hoạch nguyên để chọn bàn cắt (C1). Đội sẽ thử kéo dài thời gian chạy engine và đo số bộ tăng thêm (C2). Với C9 và C10, đội dự kiến đưa khóa canh sợi lên web, ghép khối và nén trên cuộn. Với N1, đội dự kiến bổ sung bộ đọc rập và xuất sơ đồ cho máy vẽ, máy cắt.

Mẫu S1 yêu cầu sản phẩm chung kết kế thừa và phát triển sản phẩm vòng loại.

**Bảng 18. Kế hoạch phát triển theo 19 hướng.**

| Hướng | Vấn đề ở xưởng | Dùng lại phần nào của HPFN | Hiện có gì | Trạng thái |
|---|---|---|---|---|
| C1. Chia bàn cắt cho đơn nhiều cỡ | Tốn lượt trải và chỉnh máy | Giải song song 10 đến 15 tổ hợp rồi dùng quy hoạch nguyên chọn bàn | Web tính từng cỡ riêng | Hướng phát triển (ưu tiên 1) |
| C2. Quy trình hai chế độ: nhanh và sản xuất | Báo giá cộng dự phòng 5 % đến 8 % (tôi đoán, cần hỏi xưởng) | Thử chạy engine 15 đến 30 phút hoặc qua đêm, đo số bộ tăng thêm | Web chạy nhanh 45 s, thi 110 s | Hướng phát triển (ưu tiên 1) |
| C3. Thử khổ vải trước khi mua | Vải thừa chiếm 3 % đến 5 % ngân sách vải (ước tính, chưa đo) | So tổng tiền ở khổ 145, 150 và 160 cm | Web so giá theo tấm, chưa có cuộn | Hướng phát triển (ưu tiên 2) |
| C4. Khổ vải hụt và né vùng lỗi vải | Khổ 150 cm có thể chỉ còn 147 cm (theo ghi chép của đội) | Thêm vùng cấm theo máy kiểm vải | Đã đọc khổ thật, khó né lỗi riêng trên 100 lớp | Hướng phát triển (ưu tiên 2) |
| C5. Phân bổ cây vải và tận dụng khúc đầu cây | Cuộn lẻ | Ghép theo chiều dài sơ đồ | Thiếu dữ liệu tồn kho cuộn | Hướng phát triển (ưu tiên 2) |
| C6. Tự động giác theo độ co rút | Co dọc 2 % hoặc 4 % (theo ghi chép của đội) | Chỉnh tọa độ trước khi xếp | Cần độ co từng lô | Hướng phát triển (ưu tiên 2) |
| C7. Bộ điều phối học từ log, phần AI | Mất thời gian nén khi kẹt | Học cách chia thời gian | Có log và số đo ở mục B3.5 và mục B3.6 | Hướng phát triển (ưu tiên 2) |
| C8. Phiếu kiểm chứng sơ đồ và trần chặt hơn | Cần tự kiểm | Thử tính trần theo chu vi thật | Bộ kiểm 64 bit và trần có khe trên 1000 file | Hướng phát triển (ưu tiên 2) |
| C9. Khóa canh sợi trên website, nén chỉ dịch | Giữ chiều sợi khi xếp cuộn | Đưa khóa 0° và 180° lên web, đo trên 50 file | 2 file tốn thêm 0,55 % đến 4,6 % (đã kiểm tra trên máy) | Hướng phát triển (ưu tiên 1) |
| C10. Cắt cả đơn theo cuộn | Tấm cuối dư chỗ | Ghép khối và nén trên cuộn | 120 bộ set_000000 dùng 23,34 m thay 24 m (đã kiểm tra trên máy) | Hướng phát triển (ưu tiên 1) |
| C11. API cho hệ thống xưởng và thử với dữ liệu thật | Tích hợp phần mềm xưởng | Server HTTP | Đọc và ghi JSON | Hướng phát triển (ưu tiên 2) |
| N1. Nhập và xuất file rập chuẩn ngành (DXF-AAMA, ASTM D6673) | Rập CAD đã nhảy cỡ | Thêm bộ đọc và xuất sơ đồ cho máy vẽ, máy cắt | Engine chỉ đọc JSON của đề | Hướng phát triển (ưu tiên 1) |
| N2. Vải kẻ sọc, caro: canh kẻ | Khớp sọc khi ghép | Lát theo lưới kẻ | Có bước lặp | Hướng phát triển (ưu tiên 2) |
| N3. Vải có chiều tuyết hoặc in một chiều | Phải cùng chiều (theo một nguồn, chưa kiểm) | Giữ 0°, bỏ 180° | Khóa canh sợi (Bảng 23) | Hướng phát triển (ưu tiên 2) |
| N4. Trộn nhiều sản phẩm trên một sơ đồ | Quần, áo, váy cùng vải | Gộp nhiều sản phẩm thành một bộ | Viên gạch nhiều bộ | Hướng phát triển (ưu tiên 2) |
| N5. Lấp khe bằng mảnh nhỏ | Tận dụng khe thừa | Chèn túi, đáp, lót của đơn khác sau khi nén | Có nén và kiểm | Hướng phát triển (ưu tiên 2) |
| N6. Thứ tự cắt và cắt chung cạnh | Giảm đường dao | Sắp đường dao, cắt chung khi khe cho phép | Có sơ đồ và bộ kiểm khe | Hướng phát triển (ưu tiên 2) |
| N7. Báo cáo vải thừa cho khách hàng xuất khẩu | Nhãn hàng cần báo cáo | Quy vải thừa ra mét và tiền | Web tính theo đơn | Hướng phát triển (ưu tiên 2) |
| N8. Số hóa rập giấy bằng ảnh chụp | Xưởng thiếu CAD | Dựng biên từ ảnh chụp trên nền kẻ ô rồi xếp | Chỉ hướng mới này dùng AI, phải khai báo theo Điều 10 (mục B6.3) | Hướng phát triển (ưu tiên 2) |

**C1.** Đơn 700 áo (100 S, 300 M, 250 L, 50 XL) dùng bàn dài tối đa 10 m, trải tối đa 100 lớp. Trộn cỡ giảm từ 5 bàn xuống 2 (minh họa, chưa đo). Bàn 1 trải 100 lớp (1 S, 3 M, 2 L). Bàn 2 trải 50 lớp (1 L, 1 XL).

**N1.** ASTM D6673 dùng DXF để trao đổi rập 2D giữa các hệ CAD, kế thừa AAMA-292 (theo một nguồn, chưa kiểm phiên bản hiện hành).

**N2.** Giác vải sọc, caro phải tính cả vị trí khớp kẻ (theo một nguồn, chưa kiểm).

**Bảng 19. Lộ trình phát triển.**

| Giai đoạn | Hạng mục | Điều kiện | Trạng thái |
|---|---|---|---|
| Vòng loại | Engine, bộ đo, web | Đo trên dữ liệu BTC | Đã có |
| Ưu tiên 1 | C1, C2, C9, C10, N1 | Rập nhiều cỡ, mẫu CAD | Hướng phát triển |
| Ưu tiên 2 | C3 đến C8, C11, N2 đến N8 | Nhật ký chạy, dữ liệu và vải mẫu của xưởng | Hướng phát triển |

**Nội dung 5: Hướng phát triển ưu tiên 2 và rủi ro**

- Mục tiêu nội dung: Mở rộng HPFN theo các hướng ưu tiên 2 trong Bảng 18 và giảm rủi ro khi chạy engine và trình diễn website.
- Phương pháp: Đội dự kiến dùng nhật ký chạy, dữ liệu và vải mẫu của xưởng cho các hướng C3 đến C8, C11 và N2 đến N8. Ở C7, đội dự kiến huấn luyện cây quyết định tăng cường trên 4 trong 5 phần của 1000 file. Phần còn lại dùng để đếm lần nén vô ích và lần bỏ lỡ một bộ. Bảng 20 nêu cách xử lý từng rủi ro và phần đội đã chuẩn bị.

**Bảng 20. Rủi ro chính và phần đã chuẩn bị.**

| Rủi ro | Cách xử lý |
|---|---|
| Ít luồng, thiếu AVX2 | Tự chia luồng. Bản không AVX2 đạt 896 bộ/50 file với 70 s giải viên (đã kiểm tra trên máy) |
| Nén kẹt | Dừng nén sau 30 s, trả kết quả trước hạn 110 s |
| Rập lạ | Giữ sơ đồ xếp kệ đến khi có kết quả tốt hơn, hợp lệ |
| Thiếu bộ nhớ | Đo tiếp từ file dở. Laptop từng dừng sau 25 file (đã kiểm tra trên máy) |
| Thư viện thay đổi | Cố định phiên bản, chạy ngoại tuyến |
| Mất mạng | Website có sẵn phông chữ và thư viện trên laptop |
| Lỗi đường dẫn công khai | Lệnh mở đường dẫn tự chuyển từ Cloudflare sang Tailscale |
| Quá tải khi demo | Tối đa 4 yêu cầu đồng thời, đóng đường dẫn ngay sau buổi trình bày |

### B6. Sản phẩm của đề tài

01 engine xếp sơ đồ (Rust, chạy dòng lệnh), 01 website bốn màn hình, 01 bộ đo và kiểm sơ đồ.

**Bảng 21. Sản phẩm đăng ký.**

| Sản phẩm | Nội dung | Trạng thái |
|---|---|---|
| 01 engine Rust | Giải, đo, kiểm, nén, xếp cuộn và vẽ SVG | Đã có |
| 01 website | Bốn màn hình, cài như ứng dụng, mở bằng một lệnh trên laptop | Đã có |
| 01 bộ đo | Kết quả từng file ở B3 | Đã có |
| Cấu hình thi | Viên 35 s, nhân đôi 2 lần, nén 30 s, hạn 110 s | Đã có |
| Xếp cuộn và khóa canh sợi | Đã đo trên 2 file | Đã có (dòng lệnh) |
| Điều phối bằng AI | Chia thời gian | Hướng phát triển (C7) |
| Phiếu kiểm chứng | Kèm chương trình kiểm | Hướng phát triển (C8) |

**B6.1 Ứng dụng cho doanh nghiệp**

**Bảng 22. Sáu cách dùng HPFN ở xưởng may.**

| Cách dùng | Người dùng | Giá trị | Trạng thái |
|---|---|---|---|
| Báo giá nhanh | Kinh doanh | Định mức vải | Đã có (web, 45 s) |
| Tính tiền theo cỡ | Kế toán | Chi phí từng cỡ | Đã có (web) |
| Chọn khổ | Thu mua | Tổng tiền thấp nhất | Đã có (web) |
| Khóa canh sợi | Kỹ thuật | Đúng chiều sợi | Đã có (dòng lệnh) |
| Cắt theo cuộn | Phòng cắt | Chiều dài một khối | Đã có (dòng lệnh) |
| Chia bàn | Kế hoạch | Bớt lượt trải | Hướng phát triển (C1) |

**B6.2 Khóa canh sợi và cắt theo cuộn**

**Bảng 23. Khóa canh sợi (đã kiểm tra trên máy, 2026-12-18).**

| Phép đo | File | Xoay tự do | Khóa 0° và 180° | Chênh lệch |
|---|---|---|---|---|
| Cuộn khổ 1500 mm, 4 bộ, 30 s | set_000000 | 784,8 mm | 821,0 mm | tốn thêm 4,6 % vải |
| Cuộn khổ 1500 mm, 4 bộ, 30 s | set_000600 | 781,3 mm | 785,6 mm | tốn thêm 0,55 % vải |
| Tấm 6 m, cấu hình thi, bước nén tắt | set_000000 | 30 bộ | 29 bộ | mất 1 bộ |
| Tấm 6 m, cấu hình thi, bước nén tắt | set_000600 | 32 bộ | 31 bộ | mất 1 bộ |

![Hình 16. set_000000, 4 bộ trên cuộn: xoay tự do và khóa canh sợi](assets-2026-12-18/industry-strip-000.svg)

Hai file chưa đủ để kết luận cho cả tập dữ liệu.

**Bảng 24. Một đơn 120 bộ set_000000: cắt theo cuộn và cắt theo tấm (đã kiểm tra trên máy).**

| Cách cắt | Vải cần |
|---|---|
| Cuộn khổ 1500 mm: 10 lần viên gạch 12 bộ, bước lặp 2334,0 mm | 23,34 m |
| Tấm 6 m: 4 tấm, mỗi tấm 31 bộ | 24,00 m, dư chỗ cho 4 bộ |

Viên gạch trên cuộn tốn 194,5 mm mỗi bộ, còn tấm đã nén tốn 193,5 mm. Cuộn vẫn dùng ít vải hơn cho cả đơn vì tấm cuối còn dư chỗ cho 4 bộ.

**B6.3 AI có trách nhiệm và tuân thủ**

**Bảng 25. Yêu cầu của thể lệ và cách sản phẩm đáp ứng.**

| Yêu cầu của thể lệ | Cách sản phẩm đáp ứng |
|---|---|
| Dữ liệu (Điều 11) | 1000 file train của BTC chỉ chứa hình học rập |
| Dữ liệu người dùng | Web xử lý file trong bộ nhớ, mặc định không ghi ra đĩa (đã kiểm tra trên máy) |
| Minh bạch (Điều 10) | Bản vòng loại không có mô hình học máy. Phiếu dự kiến ghi các đề xuất của mô hình |
| Giám sát | Người vận hành duyệt sơ đồ và có thể tắt mô hình khi triển khai |
| An toàn | Kiểm trước khi ghi, hạn 110 s |
| Không thiên lệch | Đội báo kết quả theo nhóm trần diện tích (mục B3.6) |
| Quyền riêng tư | Đội không đưa dữ liệu cá nhân của người khác vào AI (Điều 10.4) |
| Giấy phép bên thứ ba | Đội khai báo mọi công nghệ và giấy phép ở Bảng 4 (mục B2.3) |

**Bảng 26. Khai báo công cụ AI theo Điều 10 của thể lệ.**

| Công cụ | Nhà cung cấp | Dùng vào việc gì | Không dùng vào việc gì |
|---|---|---|---|
| Claude Code | Anthropic | Lập kế hoạch, soạn đặc tả, rà soát mã, phân tích số đo, vẽ hình, soạn tài liệu | Không chạy trong sản phẩm; không tạo số đo |
| Codex | OpenAI | Viết mã, test, website và tài liệu theo đặc tả, rà soát mã và hồ sơ | Không chạy trong sản phẩm, không tạo số đo |

**B6.4 Giao diện dự kiến (phác thảo)**

Ba màn hình dưới đây minh họa cách xưởng có thể dùng HPFN. Hai phép đo ở Hình 19 chạy riêng bằng dòng lệnh (mục B6.2).

![Hình 17. Phác thảo, hướng phát triển C1: chia bàn cắt cho đơn nhiều cỡ (minh họa, chưa đo)](assets-2026-12-19/mock-c1-ban-cat.png)

![Hình 18. Phác thảo, hướng phát triển N1: nhập rập từ file CAD và kiểm tra từng mảnh](assets-2026-12-19/mock-n1-nhap-dxf.png)

![Hình 19. Phác thảo, hướng phát triển C9 và C10: khóa canh sợi và cắt theo cuộn trên web](assets-2026-12-19/mock-c9-cuon-canh-soi.png)

Ngày ...... tháng ...... năm ......

Nhóm trưởng

(Họ tên, chữ ký)
