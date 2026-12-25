# HPFN: thuyết minh đề tài vòng loại (Mẫu S1)

2026-12-18 · Line · bản chốt theo Mẫu S1 của BTC
> Mục đích: điền Mẫu S1 "Thuyết minh đề tài tham gia vòng loại IT Hackathon 2026". Tài liệu chỉ mô tả một cấu hình: cấu hình đội nộp thi. Các cách xếp khác chỉ xuất hiện làm mốc so sánh.

## Tóm tắt (TL;DR)

- HPFN không xếp từng mảnh trên cả tấm. Engine giải thật khít một "viên gạch" chứa 1 đến 4 bộ quần, nhân đôi viên gạch, lát kín tấm bằng quy hoạch động, rồi nén mọi mảnh cùng lúc để đặt thêm một bộ.
- Trên 25 file mẫu, HPFN xếp 448 bộ, sparrow xếp cả tấm được 420 bộ, xếp kệ được 351 bộ. So từng file với sparrow, HPFN thắng 19 file, hòa 6 và không thua file nào. Mỗi file mất trung bình 61,5 s, không có output lỗi (đã kiểm tra trên máy).
- Sản phẩm đã có gồm engine Rust, web demo và bộ đo. Ở chung kết, đội thêm bảng định mức và tiền vải cho đơn hàng, chế độ xưởng có khóa canh sợi, và một mô hình nhỏ chia thời gian cho từng file.

### Kết quả chính

Mỗi dòng của Bảng 1 là một tập đo riêng. Số của các tập không cộng lẫn với nhau.

**Bảng 1. Các số đo chính (đã kiểm tra trên máy).**

| Tập đo | Máy | HPFN | Mốc so sánh | Thời gian mỗi file | Output lỗi |
|---|---|---|---|---|---|
| 10 file đội chọn, trần 207 bộ | Laptop | 180 bộ (87,0 % trần); lần chạy thứ hai 179 bộ | sparrow cả tấm 167; xếp kệ 135 | trung bình 60,3 s; chậm nhất 77,0 s | 0 |
| 25 file mẫu, trần 526 bộ | Laptop | 448 bộ (85,2 % trần) | sparrow cả tấm 420; xếp kệ 351 | trung bình 61,5 s; 95 % số file xong trong 79,0 s; chậm nhất 91,2 s | 0 |
| 160 file mẫu | Laptop | Bước nén thêm 39 bộ (+1,32 %), không file nào giảm bộ | Cùng lượt chạy, trước và sau bước nén | trung bình 60,8 s; 95 % số file xong trong 87,7 s; chậm nhất 89,6 s | 0 |
| 1000 file train, bước nén tắt | Máy hỗ trợ | 18 986 bộ (84,35 % trần) | xếp kệ 15 051 bộ | trung bình 58,1 s; 95 % số file xong trong 63,5 s; chậm nhất 71,6 s | 0 |

Tổng vải thừa trên 25 file mẫu là 40,0 m² với HPFN, 50,3 m² với sparrow xếp cả tấm, và 81,0 m² với xếp kệ. Trên 1000 file train với bước nén tắt, tổng vải thừa là 1633,5 m².

### Đóng góp của đề tài

1. **Viên gạch có nhân đôi.** Bài toán 500 đến 1400 mảnh được thu về bài toán vài chục mảnh. Mỗi lần nhân đôi, mép nối giữa hai viên gạch được nén lại.
2. **Lát bằng bước lặp chính xác và quy hoạch động.** Engine đo khoảng dịch nhỏ nhất giữa mọi cặp viên gạch bằng số thực 64 bit, rồi chọn dãy viên gạch có nhiều bộ nhất.
3. **Nén tập thể chính xác.** Mọi mảnh cùng dịch và xoay để gom khe thừa rải khắp tấm. Bước này nhằm đúng mục tiêu của đề: thêm trọn một bộ.
4. **Trần có tính khe 1 mm.** Trần này chặt hơn trần diện tích ở 249 trên 1000 file train.
5. **Bộ kiểm độc lập và bộ đo tái lập.** Mọi output được kiểm lại trước khi ghi. Mọi con số trong tài liệu có lệnh và tệp CSV đi kèm.

### Thuật ngữ

| Từ | Nghĩa trong tài liệu này |
|---|---|
| Bộ | Một chiếc quần: đủ mọi loại mảnh với đúng số lượng đề cho |
| Viên gạch | Khối chứa 1 đến 4 bộ hoàn chỉnh, xếp trong dải cao 1500 mm với chiều dài ngắn nhất |
| Bước lặp | Khoảng dịch ngang nhỏ nhất để đặt một viên gạch sau viên khác mà mọi khe vẫn từ 1 mm |
| Nén tập thể | Đẩy mép phải của sơ đồ vào từng bước; mọi mảnh cùng dịch và xoay nhẹ để nhường chỗ |
| Trần diện tích | Số bộ lớn nhất nếu không có khe: diện tích tấm chia diện tích một bộ, làm tròn xuống |
| Trần có tính khe | Số bộ lớn nhất khi tính cả khe 1 mm giữa các mảnh (mục B3.7) |
| Vải thừa (WA) | Diện tích tấm trừ tổng diện tích các bộ hợp lệ; đề chấm bằng đại lượng này |
| Xếp kệ | Bọc mỗi mảnh trong một hình chữ nhật rồi xếp thành cột; mốc so sánh đơn giản nhất |
| sparrow xếp cả tấm | Bộ giải nesting mã nguồn mở sparrow [4] xếp mọi mảnh của tấm trong 100 s; mốc so sánh mạnh nhất |
| Laptop, máy hỗ trợ | Laptop chạy web lúc chấm; máy hỗ trợ chỉ chạy bộ test lớn (mục B3.1) |

## A. Thông tin chung

### A1. Tên nhóm

`[Line điền tên nhóm]`

### A2. Tên đề tài

- Tên tiếng Việt: HPFN - Xếp bộ rập quần lên tấm vải bằng viên gạch tuần hoàn và nén tập thể chính xác.
- Tên tiếng Anh: HPFN (Hybrid Periodic-to-Free Nesting) - Periodic tiles and exact collective compaction for trouser marker making.

### A3. Nhóm trưởng

| Mục | Nội dung |
|---|---|
| Họ và tên | `[Line điền]` |
| Khoa, Trường | `[Line điền]` |
| Mã số sinh viên | `[Line điền]` |
| Ngày sinh, giới tính | `[Line điền]` |
| Địa chỉ | `[Line điền]` |
| Điện thoại, email | `[Line điền]` |

### A5. Thành viên nhóm

Bảng không gồm nhóm trưởng. Thông tin cá nhân chỉ được điền vào bản nộp cho BTC, không đưa lên bản công khai này.

| TT | Họ và tên | Mã số sinh viên | Khoa | Trường | Email | Số điện thoại |
|---|---|---|---|---|---|---|
| 1 | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` |
| 2 | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` |
| 3 | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` |

## B1. Tổng quan tình hình nghiên cứu trong, ngoài nước

### B1.1 Bài toán của đề

Xưởng may cắt nhiều bộ quần từ một tấm vải 6000 × 1500 mm. Mỗi bộ gồm nhiều mảnh rập có hình bất kỳ, kể cả hình lõm. Các mảnh cách nhau ít nhất 1 mm, được xoay góc bất kỳ, không được lật. Mỗi file có 2 phút.

Cách chấm của vòng loại:

- Mỗi file được tính vải thừa WA = L·W − n·A_bộ, với n là số bộ hợp lệ và A_bộ là diện tích một bộ.
- Đội được xếp hạng theo tổng WA trên mọi file; tổng nhỏ hơn thì xếp trên.
- File sai định dạng, có bộ vi phạm hoặc chạy quá 120 s bị tính WA bằng cả tấm.
- Hai đội có tổng WA chênh nhau dưới 0,01 mm² thì xét tiếp thời gian chạy.

Trong một file, A_bộ cố định, nên thêm một bộ là giảm WA đúng một A_bộ. Vì vậy engine tối đa số bộ hợp lệ trong từng file, và không bao giờ để file quá giờ.

Ba đặc điểm của đề quyết định cách làm của đội:

- **N bộ giống hệt nhau.** Một tấm có trần diện tích từ 6 đến 44 bộ; thực tế đội xếp được 5 đến 39 bộ mỗi file.
- **Điểm chỉ đổi khi thêm trọn một bộ.** Sơ đồ ngắn đi 1 % mà không thêm được bộ nào thì WA không đổi.
- **Khe 1 mm là ràng buộc cứng.** Mỗi khe rộng hơn mức cần là vải mất, và tấm có vài trăm khe nối nhau.

**Bảng 2. Thống kê 1000 file train (đã kiểm tra trên máy).**

| Đại lượng | Giá trị |
|---|---|
| Loại mảnh mỗi bộ | 6 đến 16 |
| Số đỉnh mỗi loại mảnh | trung vị 36, lớn nhất 96 |
| Trần diện tích | nhỏ nhất 6, trung vị 21, lớn nhất 44 bộ |
| Tổng số mảnh trên tấm khi đạt trần diện tích | trung vị 483, lớn nhất 1428 |
| Mật độ cần để đạt trần diện tích | trung vị 0,978 |

![Hình 1. Tám loại mảnh của một bộ quần trong set_000600, vẽ cùng tỉ lệ](assets-2026-12-14/input-600-pieces.svg)

### B1.2 Ngoài nước

Bài toán thuộc lớp xếp hình bất quy tắc (nesting, irregular strip packing). Bennell và Oliveira [1] tổng kết bốn công cụ hình học của lớp này: lưới điểm ảnh, lượng giác trực tiếp, đa giác không chồng (no-fit polygon) và hàm phi. Leao và cộng sự [2] tổng kết các mô hình toán, và cho thấy lời giải tối ưu chỉ đạt được ở cỡ vài chục mảnh.

Với cỡ vài trăm mảnh, hướng mạnh nhất là tìm kiếm cục bộ giảm chồng lấn: cho phép các mảnh chồng lên nhau, rồi dịch từng mảnh để hết chồng. Imamichi, Yagiura và Nagamochi [3] dùng quy hoạch phi tuyến cho bước tách chồng. Gardeyn, Vanden Berghe và Wauters [4] công bố sparrow năm 2025, mã nguồn mở, đạt 91,73 % mật độ trên bộ TROUSERS sau 20 phút với 3 luồng (cited).

Khi mọi mảnh giống nhau, Costa, Gomes và Oliveira [5] xếp theo lưới tuần hoàn thay vì xếp tự do. Trong mô phỏng vật lý, Müller và cộng sự [6] giải ràng buộc trực tiếp trên vị trí vật thể (position based dynamics). Bước nén của đội dùng cùng kiểu chiếu ràng buộc đó cho khe 1 mm.

### B1.3 Trong nước

Nguyễn Thị Lệ [7] khảo sát 30 đơn hàng áo T-shirt với 150 sơ đồ giác tại một xí nghiệp may. Bài báo lập quan hệ thống kê giữa thông số sơ đồ và định mức vải, và kết luận rằng tăng số sản phẩm trên mỗi sơ đồ thì định mức vải giảm. Hướng nghiên cứu này đo ảnh hưởng của sơ đồ, chưa đưa ra thuật toán lập sơ đồ (cited).

### B1.4 Các hướng làm thường gặp và chỗ dừng của từng hướng

Mẫu S1 gợi ý năm tên đề tài. Hai gợi ý nêu thẳng kỹ thuật: Bottom-Left Fill cải tiến và heuristic kết hợp no-fit polygon. Đó là hai hướng đầu của Bảng 3. Bảng này đặt các hướng thường gặp cạnh nhau và ghi số đo của đội cho những hướng đội đã chạy.

**Bảng 3. Năm hướng làm thường gặp và HPFN, trên cùng 25 file mẫu (trần 526 bộ).**

| Hướng | Cách làm | Chỗ dừng trên đề này | Số đo của đội |
|---|---|---|---|
| 1. Xếp tham lam từng mảnh (xếp kệ, Bottom-Left Fill) | Đặt lần lượt từng mảnh vào chỗ trống đầu tiên | Không lồng được mảnh nhỏ vào hốc của mảnh lớn | Xếp kệ: 351 bộ, 66,7 % trần (đã kiểm tra trên máy) |
| 2. No-fit polygon kết hợp heuristic thứ tự | Dựng đa giác không chồng cho từng cặp mảnh, rồi tìm thứ tự đặt | Đa giác không chồng gắn với một góc xoay cố định [1]; đề cho xoay tự do và mảnh có tới 96 đỉnh | Đội chưa chạy hướng này (theo một nguồn, chưa kiểm) |
| 3. Bộ giải nesting hiện đại xếp cả tấm (sparrow) | Cho mọi mảnh chồng nhau rồi tách chồng trên cả 500 đến 1400 mảnh | 2 phút không đủ cho cỡ này; bộ giải không biết khái niệm "bộ" | 420 bộ, 79,8 % trần, 98,6 s mỗi file (đã kiểm tra trên máy) |
| 4. Xếp một bộ rồi lặp lại | Giải thật tốt 1 bộ, sao chép dọc tấm | Một bộ có quá ít mảnh để lồng vào nhau; mép khối bị phí | 418 bộ, 79,5 % trần, tính từ chiều dài và bước lặp đã đo của viên 1 bộ (đã kiểm tra trên máy) |
| 5. Mô hình học máy đặt mảnh hoặc chọn cấu hình | Mô hình quyết định vị trí mảnh hoặc bộ tham số | Đoán sai thì ra sơ đồ kém hoặc lỗi; cần dữ liệu có nhãn | Đội chưa chạy hướng này |
| HPFN | Viên gạch 1 đến 4 bộ, nhân đôi, lát, nén tập thể | Phần còn thiếu nằm bên trong viên gạch (mục B3.9) | 448 bộ, 85,2 % trần, 61,5 s mỗi file (đã kiểm tra trên máy) |

### B1.5 Vấn đề còn tồn tại

**Bảng 4. Bốn vấn đề mà các hướng trên chưa giải quyết cho đề này.**

| Vấn đề | Bằng chứng |
|---|---|
| Các thuật toán tối thiểu chiều dài dải; đề lại cố định cả hai chiều và đếm bộ nguyên | Dải ngắn đi 1 % không đổi WA, trừ khi nhờ đó vừa thêm đúng một bộ |
| sparrow cần 20 phút cho 91,73 %; đề cho 2 phút với 500 đến 1400 mảnh | sparrow xếp cả tấm trong 100 s đạt 79,8 % trần diện tích trên 25 file (đã kiểm tra trên máy) |
| Bộ giải dùng số thực 32 bit và hình nới rộng, nên để lại khe thừa rải khắp tấm | Khe gần nhất của một mảnh có trung vị 1,11 đến 1,15 mm, trong khi đề chỉ cần 1 mm (đã kiểm tra trên máy) |
| Mật độ cần để đạt trần diện tích có trung vị 0,978 | Trần diện tích bỏ qua khe 1 mm, nên không file nào đạt được nó. Đội dựng thêm trần có tính khe (mục B3.7) |

## B2. Ý tưởng khoa học, tính cấp thiết và tính mới

### B2.1 Tính cấp thiết

Vải nằm giữa các mảnh là vải bỏ đi. Thêm được một bộ trên cùng tấm vải là bớt tiền vải cho mỗi sản phẩm. Một sơ đồ cắt được dùng lại cho nhiều lớp vải, nên lợi ích này nhân lên theo sản lượng.

Bảng 5 quy số bộ mỗi tấm ra số tấm, mét vải và tiền vải cho bốn cỡ đơn hàng của set_000000. Số bộ mỗi tấm lấy từ các lần chạy trên laptop ngày 2026-12-18 (đã kiểm tra trên máy). Số tấm bằng số bộ của đơn chia cho số bộ mỗi tấm, làm tròn lên. Tiền vải dùng giá vải kaki 62 000 đồng mỗi mét (Bảng 27).

**Bảng 5. Đơn hàng trên set_000000: số tấm 6 m và tiền vải theo từng cách xếp.**

| Đơn hàng | Xếp kệ, 25 bộ mỗi tấm | sparrow xếp cả tấm, 29 bộ mỗi tấm | HPFN, 31 bộ mỗi tấm | HPFN bớt được so với sparrow |
|---|---|---|---|---|
| 120 bộ | 5 tấm, 30 m | 5 tấm, 30 m | 4 tấm, 24 m | 6 m, 372 000 đồng |
| 121 bộ | 5 tấm, 30 m | 5 tấm, 30 m | 4 tấm, 24 m | 6 m, 372 000 đồng |
| 1 000 bộ | 40 tấm, 240 m | 35 tấm, 210 m | 33 tấm, 198 m | 12 m, 744 000 đồng |
| 10 000 bộ | 400 tấm, 2 400 m | 345 tấm, 2 070 m | 323 tấm, 1 938 m | 132 m, khoảng 8,2 triệu đồng |

Bước nén là bước đưa set_000000 từ 30 lên 31 bộ mỗi tấm. Với đơn 121 bộ, bước nén một mình bớt 1 tấm: 30 bộ mỗi tấm cần 5 tấm, 31 bộ mỗi tấm chỉ cần 4 tấm. Với đơn 120 bộ, cả hai đều cần 4 tấm, nên bước nén không bớt được gì. Số mét đổi theo cỡ rập thật và giá vải thật của xưởng.

### B2.2 Ý tưởng: cấu trúc trước, sức máy sau

Mỗi đặc điểm của đề ở mục B1.1 dẫn tới một quyết định thiết kế:

| Đặc điểm của đề | Quyết định của HPFN | Bước trong engine |
|---|---|---|
| N bộ giống hệt nhau, nên sơ đồ tốt gần tuần hoàn | Không tìm kiếm trên cả tấm. Dồn sức máy vào một khối lặp vài chục mảnh | Giải viên gạch, nhân đôi |
| WA chỉ đổi khi thêm trọn một bộ | Tối ưu số bộ nguyên, không tối ưu mật độ | Quy hoạch động lát; nén chỉ chạy khi còn thiếu dưới 2 % chiều dài |
| Khe 1 mm là ràng buộc cứng | Tính khoảng cách chính xác trên đường biên gốc bằng số thực 64 bit | Bước lặp, nén tập thể, bộ kiểm |

Tên HPFN (Hybrid Periodic-to-Free) mô tả đúng trình tự đó. Engine bắt đầu bằng cấu trúc tuần hoàn để có nhanh một sơ đồ tốt. Sau đó nó thả tự do mọi mảnh trong bước nén để lấy lại phần vải mà cấu trúc tuần hoàn bỏ sót.

### B2.3 Kiến trúc hệ thống

![Hình 2. Kiến trúc HPFN: ba lối vào, sáu bước của engine trên trục thời gian 110 s, thư viện nền và phần làm ở chung kết](assets-2026-12-18/architecture.svg)

Hệ thống có ba lớp. Lớp ngoài là hai lối vào: web cho người dùng và dòng lệnh cho bộ đo. Lớp giữa là engine, một thư viện Rust chạy sáu bước trong hạn 110 s. Lớp dưới là thư viện nền và phần hình học 64 bit do đội viết.

Ba cơ chế chạy xuyên suốt sáu bước:

- **Kho sơ đồ tốt nhất.** Mỗi bước nộp sơ đồ của mình vào kho. Kho chỉ nhận sơ đồ có nhiều bộ hơn và đã qua bộ kiểm, nên số bộ không bao giờ giảm.
- **Đồng hồ canh.** Một luồng riêng đếm tới 110 s. Hết giờ thì mọi bước dừng và engine ghi sơ đồ đang nằm trong kho.
- **Chia luồng theo máy.** Engine đọc số luồng lúc chạy và chia thành các nhóm 2 luồng; mỗi nhóm giải một bài toán con. Laptop 16 luồng có 7 nhóm.

**Bảng 6. Thành phần mã nguồn của sản phẩm (đã kiểm tra trên máy, đếm ngày 2026-12-18).**

| Thành phần | Tệp | Số dòng | Vai trò |
|---|---|---|---|
| Điều phối sáu bước | `src/solve.rs` | 5701 | Nhóm luồng, quỹ thời gian, kho sơ đồ, nhân đôi, gọi bước nén |
| Cầu nối tới sparrow | `src/engine.rs` | 1184 | Chuyển hình 64 bit sang sparrow, nhận lại sơ đồ, dừng mềm khi hết giờ |
| Nén tập thể | `src/squeeze.rs` | 913 | Chiếu ràng buộc khe 1 mm cho mọi mảnh cùng lúc |
| Bước lặp và lát | `src/pitch.rs` | 497 | Bước lặp chính xác, quy hoạch động chọn dãy viên gạch |
| Bộ kiểm và sửa | `src/validate.rs` | 385 | Kiểm output, bỏ bộ vi phạm khi có xung đột |
| Hình học 64 bit và xếp kệ | `src/geom.rs`, `src/shelf.rs` | 314 | Khoảng cách đa giác; sơ đồ an toàn |
| Dòng lệnh và bộ đo | `src/bin/hpfn.rs` | 874 | Các lệnh solve, bench, validate, squeeze, strip, svg |
| Server và giao diện web | `src/bin/hpfn-server.rs`, `web/` | 668 | Nhận file, báo tiến độ, vẽ sơ đồ |

Phần dự thi có khoảng 10 600 dòng do đội viết, kể cả test đặt trong từng tệp. Bộ kiểm thử có 251 test: 250 đạt, 1 được đánh dấu bỏ qua (đã kiểm tra trên máy).

### B2.4 Sáu bước của engine

**Bước 1. Xếp kệ (vài mili giây).**

- Vào: file JSON của đề. Ra: một sơ đồ hợp lệ.
- Kỹ thuật: bọc mỗi mảnh trong một hình chữ nhật, rồi xếp các chữ nhật thành cột.
- Vai trò: sơ đồ an toàn. Dù các bước sau gặp sự cố gì, engine vẫn có output hợp lệ để ghi.
- Số đo: 15 051 bộ trên 1000 file train, tức 66,9 % trần diện tích (đã kiểm tra trên máy).

**Bước 2. Giải viên gạch (35 s).**

- Vào: 1, 2, 3 và 4 bộ mảnh. Ra: bốn viên gạch, mỗi viên xếp trong dải cao 1500 mm với chiều dài ngắn nhất.
- Kỹ thuật: bốn nhóm luồng chạy sparrow song song, mỗi nhóm 2 luồng.
- Vì sao: sparrow rất mạnh ở cỡ vài chục mảnh. Một viên 3 bộ của set_000000 chỉ có 36 mảnh, trong khi cả tấm có 372 mảnh.
- Vì sao cần nhiều cỡ viên: viên 1 bộ thường phí vải ở mép. Ở set_000000, viên 1 bộ cần 239,7 mm mỗi bộ, viên 3 bộ chỉ cần 194,2 mm mỗi bộ.

![Hình 3. Viên gạch 3 bộ của set_000000 đặt trong khung tấm vải: cả bài toán thu về 36 mảnh này](assets-2026-12-18/tile-000.svg)

Hình 3 vẽ một lần giải riêng viên 3 bộ trong 30 s, dài 581,9 mm. Phần trắng bên phải là chỗ các bước 3 và 4 lát bằng bản sao của viên gạch.

**Bước 3. Nhân đôi (2 lần, mỗi lần 10 s).**

- Vào: viên gạch ngắn nhất tính theo mỗi bộ. Ra: viên gạch gấp đôi số bộ, rồi gấp bốn.
- Kỹ thuật: engine đặt 2 bản của viên gạch sát nhau và cho sparrow nén tiếp. Bảy nhóm luồng chạy cùng bài toán với bảy điểm xuất phát ngẫu nhiên khác nhau, engine giữ kết quả ngắn nhất.
- Điều kiện nhận: viên mới phải ngắn hơn hai bản cũ đặt cạnh nhau. Nếu không, engine giữ viên cũ.
- Vì sao: hai viên gạch đặt cạnh nhau có một mép nối chưa được tối ưu. Nhân đôi cho các mảnh ở mép nối đan vào nhau.

**Bước 4. Bước lặp và lát (dưới 1 s).**

- Vào: mọi viên gạch đã có và bản xoay 180° của từng viên. Ở set_000000 là 12 biến thể. Ra: dãy viên gạch có nhiều bộ nhất trong 6000 mm.
- Bước lặp p(u, v) là khoảng dịch ngang nhỏ nhất để đặt biến thể v ngay sau biến thể u mà mọi cặp mảnh của hai viên vẫn cách nhau từ 1 mm. Engine tìm nó bằng loại trừ khoảng: một cặp mảnh cách nhau r < 1 mm loại mọi độ dịch trong bán kính 1 − r quanh điểm thử. Phép tìm dừng khi khoảng còn lại hẹp hơn 0,01 mm, nên bước lặp được làm tròn lên tối đa 0,01 mm.
- Cách tìm này không giả định "dịch xa hơn thì chắc chắn hợp lệ". Với mảnh lõm, hai viên gạch có thể cài răng cưa vào nhau ở một độ dịch nhỏ.
- Quy hoạch động: mỗi trạng thái (n, v) là dãy có n bộ, kết thúc bằng biến thể v. Trạng thái giữ hai số: mép trái của viên cuối, và vạch "clear" là mép phải xa nhất cộng khe 1 mm của mọi viên đứng trước viên cuối. Khi nối thêm v sau u, mép trái mới là mép trái cũ cộng p(u, v), với điều kiện không nhỏ hơn vạch "clear". Nếu nhỏ hơn, viên mới phải đặt sau toàn bộ phần đã xếp. Như vậy chỉ hai viên kề nhau được cài răng cưa; mọi viên cũ hơn phải nằm hẳn bên trái.
- Với mỗi (n, v), engine giữ trạng thái có mép trái nhỏ nhất, hòa thì so vạch "clear". Đáp số là n lớn nhất mà mép trái cộng chiều dài viên cuối không vượt 6000 mm.
- Số đo ở set_000000: bước lặp của viên 3 bộ là 583,3 mm, dài hơn chính viên đó 0,7 mm. Dãy tốt nhất có 30 bộ, dài 5832,0 mm.

**Bước 5. Nén tập thể (tối đa 30 s).**

- Vào: dãy viên gạch cho thêm 1 bộ, dài hơn tấm tối đa 2 %. Ra: sơ đồ có thêm 1 bộ nằm trong 6000 mm, hoặc không có gì.
- Ngưỡng 2 % tính trên chiều dài của chính dãy đó: (chiều dài − 6000) / chiều dài.
- Kỹ thuật: mỗi mảnh là một vật rắn có vị trí và góc xoay. Engine đẩy mép phải vào 0,25 đến 1 mm, rồi quét lặp qua mọi cặp đỉnh và cạnh đang gần nhau hơn 1,002 mm.
- Với một cặp thiếu s mm, engine đẩy hai mảnh ra xa nhau theo pháp tuyến một lượng λ = ω·s / (w_A + w_B). Trọng số w gồm cả quán tính xoay, nên mảnh vừa dịch vừa xoay. Hệ số ω từ 1,8 đến 1,9.
- Một vị trí mép được coi là giải xong khi mọi khe thiếu không quá 0,0001 mm, trong tối đa 3000 lượt quét. Nếu không xong, engine quay về điểm lưu gần nhất và giảm nửa bước đẩy. Bước đẩy xuống dưới 0,02 mm thì nhánh dừng.
- Sáu nhánh chạy song song với bước đẩy và hệ số khác nhau. Nhánh đầu tiên tới 6000 mm và qua bộ kiểm thì được nhận.

**Bước 6. Bộ kiểm và sửa (vài mili giây).**

- Vào: đúng chuỗi JSON sắp ghi. Ra: số bộ hợp lệ, số bộ vi phạm, WA và khe nhỏ nhất.
- Phép kiểm 1 và 2: mỗi bộ đủ loại và số lượng mảnh. Mỗi mảnh là mảnh gốc sau đúng một phép xoay và một phép dời, sai lệch tối đa 1e-7 mm.
- Phép kiểm 3 và 4: mọi đỉnh nằm trong tấm. Mọi cặp mảnh cách nhau từ 1 + 1e-5 mm.
- Sửa: nếu các bộ vi phạm khe với nhau, engine dựng đồ thị xung đột giữa các bộ. Với mỗi nhóm xung đột có tối đa 20 bộ, engine tìm chính xác tập bộ lớn nhất không còn xung đột. Với nhóm lớn hơn, engine bỏ dần bộ có nhiều xung đột nhất, nên số bộ giữ lại có thể chưa phải lớn nhất. Các bộ được giữ vẫn được ghi ra.
- Vì sao: bộ giải bên dưới dùng số thực 32 bit. Bộ kiểm 64 bit độc lập là cửa cuối trước khi ghi file.

### B2.5 Nén tập thể: lấy lại khe thừa rải khắp tấm

Sau bước lát, tấm vải thường còn dư một đoạn ở cuối, nhưng không đủ cho một bộ nữa. Đội đo thấy khe giữa các mảnh có trung vị 1,11 đến 1,15 mm, tức mỗi khe thừa khoảng 0,1 mm. Một tấm có vài trăm khe xếp nối nhau theo chiều dài, nên tổng phần thừa lên tới vài chục mm.

Bước nén gom phần thừa đó lại. Hình 4 là set_000000. Dãy viên gạch cho 31 bộ dài 6033,5 mm, vượt tấm 33,5 mm. Sau 0,38 s nén, cả 31 bộ nằm gọn trong 6000 mm (đã kiểm tra trên máy).

![Hình 4. set_000000 trước và sau bước nén: 31 bộ từ 6033,5 mm về 6000 mm](assets-2026-12-18/squeeze-000.svg)

![Hình 5. Vùng Z ở mép phải, phóng to; vạch đỏ đứt là mép tấm ở 6000 mm](assets-2026-12-18/squeeze-000-zoom.svg)

Bước nén không bao giờ làm mất bộ. Nếu không nhánh nào ép được tới 6000 mm, engine giữ nguyên kết quả của bước lát.

### B2.6 HPFN khác các cách làm thường gặp ở đâu

Chia tấm thành khối lặp là hướng tự nhiên khi mọi bộ giống nhau, nên đội không coi riêng nó là điểm khác biệt. Khác biệt nằm ở cách trả lời bảy câu hỏi thiết kế dưới đây. Cột "thường gặp" lấy từ các tổng quan [1], [2], từ sparrow [4] và từ các tên đề tài mà Mẫu S1 gợi ý.

**Bảng 7. Bảy câu hỏi thiết kế: cách thường gặp và cách của HPFN.**

| Câu hỏi thiết kế | Cách thường gặp | Cách của HPFN | Bằng chứng (đã kiểm tra trên máy) |
|---|---|---|---|
| Tìm kiếm trên bao nhiêu mảnh | Cả tấm, 500 đến 1400 mảnh cùng lúc | Một viên gạch vài chục mảnh; phần còn lại là lặp | 25 file: sparrow cả tấm 420 bộ, HPFN 448 bộ |
| Khối lặp có cố định không | Xếp một khối rồi sao chép nguyên | Nhân đôi nén lại mép nối; quy hoạch động trộn nhiều cỡ viên và bản xoay 180° | 25 file, bật và tắt nhân đôi: thắng 7, hòa 18, thua 0 |
| Tối ưu đại lượng nào | Chiều dài dải hoặc mật độ | Số bộ nguyên; bước nén nhằm đúng "vừa thêm một bộ" | 160 file: +39 bộ, 0 file giảm |
| Giữ khe 1 mm bằng cách nào | Nới rộng mỗi mảnh rồi cho chạm nhau, số thực 32 bit | Khoảng cách chính xác trên đường biên gốc, 64 bit, khe đích 1,002 mm | Khe trung vị 1,11 đến 1,15 mm trước nén; khe nhỏ nhất 1,0019 mm sau nén |
| Khi hết giờ hoặc có lỗi | Có thể không có output, hoặc output chứa bộ lỗi | Sơ đồ an toàn sau vài mili giây, đồng hồ canh 110 s, bộ kiểm bỏ bộ vi phạm | 1000 file: 0 output lỗi, chậm nhất 71,6 s |
| Biết còn cách tối ưu bao xa | Chia diện tích tấm cho diện tích bộ | Thêm trần có tính khe 1 mm | Trần hạ 1 bộ ở 249 trên 1000 file |
| AI nằm ở đâu | Mô hình đặt mảnh hoặc chọn bộ tham số | AI chỉ chia thời gian; hình học vẫn là tính toán chính xác | 160 file: thiếu dưới 70 mm thì nén được 30 trên 31 file; thiếu trên 90 mm thì kẹt 16 trên 18 file |

### B2.7 Tính mới

**Bảng 8. Năm điểm mới, mỗi điểm có số đo.**

| Điểm mới | Nội dung | Số đo |
|---|---|---|
| Nhân đôi viên gạch | Viên gạch không bị cố định sau khi giải; mỗi lần nhân đôi, mép nối được nén lại | 25 file, so với khi tắt nhân đôi: thắng 7, hòa 18, thua 0 |
| Nén tập thể chính xác | Mọi mảnh cùng dịch và xoay trong số thực 64 bit, nhằm đúng mục tiêu "vừa thêm một bộ" | 160 file: +39 bộ, 0 file giảm |
| Chia thời gian theo số đo | Đội ghi thời điểm engine đạt từng mức số bộ, rồi chia lại 2 phút theo log | Thời gian trung bình trên 25 file giảm từ 93,0 s xuống 61,5 s mà số bộ tăng từ 444 lên 448 |
| Bộ kiểm 64 bit độc lập | Kiểm đúng chuỗi JSON sắp ghi; khi có xung đột thì bỏ bộ vi phạm, không bỏ cả file | 0 output lỗi trên mọi lượt đo |
| Trần có tính khe | Mỗi mảnh chiếm thêm một viền 0,5 mm; đội chặn dưới diện tích viền bằng bất đẳng thức Brunn-Minkowski [9] | Hạ trần 1 bộ ở 249 trên 1000 file |

Hướng mới cho chung kết là đưa AI vào đúng một chỗ: quyết định cách tiêu 2 phút cho từng file. Phần hình học và bộ kiểm vẫn là tính toán chính xác. Vì mô hình chỉ chia thời gian, nó đoán sai thì engine chậm hơn chứ không ghi ra sơ đồ lỗi và không mất bộ đã có (mục B5.2, nội dung 7).

## B3. Kết quả nghiên cứu sơ khởi

### B3.1 Máy đo và cách chạy

**Bảng 9. Hai máy đo (đã kiểm tra trên máy).**

| Mục | Laptop | Máy hỗ trợ |
|---|---|---|
| Vai trò | Chạy web lúc chấm; đo 10, 25 và 160 file | Chỉ chạy bộ test lớn: 1000 file |
| CPU | AMD Ryzen 7 7840H, 8 nhân 16 luồng, xung cơ bản 3,8 GHz | Intel Core i9-12900K, 16 nhân 24 luồng |
| RAM | 16 GB DDR5-5600 (15,2 GB dùng được) | 64 GB |
| Hệ điều hành | Windows 11 Pro | Windows |
| Số luồng engine dùng | 16 | 16, để giống laptop |
| GPU | Không dùng | Không dùng |

Cách chạy chung cho mọi lượt đo:

- Bản build: Rust 64 bit, chế độ release, bật tập lệnh vector AVX2 mà cả hai CPU đều có. Mã nguồn sparrow và jagua-rs nằm trong kho mã của đội; bản build không tải gì từ mạng.
- Cấu hình thi, cố định cho mọi file: viên gạch 35 s, nhân đôi 2 lần, nén tối đa 30 s, 16 luồng chia thành nhóm 2 luồng, hạn dừng 110 s.
- Lệnh: `hpfn solve <input> -o <output> --cell-budget 35 --squeeze-secs 30 --strategy ab --pitch true --double 2 --race-secs 0 --threads 16 --lane-workers 2 --deadline 110`. Bộ đo chạy cùng cấu hình bằng `hpfn bench`.
- Thời gian mỗi file tính từ lúc engine nhận file tới khi có sơ đồ đã qua bộ kiểm.
- Mọi output được kiểm lại ở chế độ nghiêm: khe từ 1 + 1e-5 mm, mọi đỉnh nằm trong tấm.
- Mốc so sánh: xếp kệ lấy từ bước 1 của cùng lượt chạy. sparrow xếp cả tấm chạy riêng 100 s mỗi file, cùng 16 luồng.

Các tập file: 10 file do đội chọn để kiểm tra tay; 25 file cách đều 20 bắt đầu từ set_000000; 160 file gồm bốn nhóm 40 file cách đều; và cả 1000 file train.

### B3.2 Demo trên một file: set_000700

set_000700 nằm trong 10 file đội chọn. Mỗi bộ có 6 loại mảnh, tổng 11 mảnh; trần diện tích là 34 bộ. Đội chọn file này làm demo vì ở đây cả sáu bước đều có việc, kể cả bước nén. Các số dưới đây lấy từ log của lần chạy thứ nhất trên laptop ngày 2026-12-18 (đã kiểm tra trên máy).

**Bảng 10. set_000700: mỗi bước làm gì và để lại kết quả gì.**

| Bước | Engine làm gì | Số thật ở set_000700 | Số bộ hợp lệ | Xong ở giây |
|---|---|---|---|---|
| 1. Xếp kệ | Bọc mỗi mảnh trong hình chữ nhật rồi xếp thành cột | 231 mảnh trong các cột | 21 | 0,007 |
| 2. Giải viên gạch | sparrow giải cùng lúc 4 viên 1, 2, 3 và 4 bộ trong 35 s | Viên 1 bộ dài 227,1 mm; viên 2 bộ 410,6 mm, tức 205,3 mm mỗi bộ, ngắn nhất; viên 3 bộ 621,6 mm; viên 4 bộ 841,5 mm | 21 | 35 |
| 3a. Nhân đôi lần 1 | Đặt 2 bản của viên 2 bộ sát nhau, nén tiếp 10 s | Viên 4 bộ dài 819,4 mm, ngắn hơn hai bản cũ đặt cạnh nhau (822,3 mm) | 21 | 45,1 |
| 3b. Nhân đôi lần 2 | Làm lại với viên vừa được | Viên 8 bộ dài 1639,7 mm, gần đúng bằng hai bản viên 4 bộ | 21 | 55,5 |
| 4. Lát | Quy hoạch động chọn dãy trong 12 biến thể viên gạch | 29 bộ, dài 5925,9 mm. Nếu chỉ đặt các viên sát nhau theo hình chữ nhật bao, dãy 29 bộ dài 5955,4 mm | 29 | 56,6 |
| 5. Nén tập thể | Dãy 30 bộ dài 6121,6 mm, vượt tấm 121,6 mm, tức 1,99 %, vừa dưới ngưỡng 2 %. Sáu nhánh nén chạy song song | Một nhánh tới 6000 mm sau 9,6 s. Lúc đó năm nhánh kia mới tới 6009 đến 6023 mm. Dãy 31 bộ vượt 5,3 %, nên engine không thử | 30 | 66,1 |
| 6. Bộ kiểm | Kiểm đủ mảnh, nằm trong vải, khe từ 1 mm | 0 bộ vi phạm, khe nhỏ nhất 1,0020 mm, vải thừa 1,281 m² | 30 | 66,1 |

Vì sao cần nhiều cỡ viên và quy hoạch động: nếu chỉ lặp một loại viên dọc tấm, viên 1 bộ cho 26 bộ và viên 2 bộ cho 28 bộ. Viên 3 bộ cho 27 bộ, viên 4 bộ cho 28 bộ, viên 8 bộ chỉ cho 24 bộ. Quy hoạch động trộn các cỡ viên và bản xoay 180° nên được 29 bộ. Bước nén thêm bộ thứ 30.

Bước nén dồn được 121,6 mm vì tấm có 330 mảnh và vài trăm khe nối nhau theo chiều dài. Mỗi khe chỉ cần bớt chừng vài phần mười milimét. Khe nhỏ nhất sau nén vẫn là 1,0020 mm.

**So với hai mốc trên cùng file.** Xếp kệ đạt 21 bộ, sparrow xếp cả tấm trong 100 s đạt 27 bộ, HPFN đạt 30 bộ. Hình 6 đặt ba sơ đồ cạnh nhau.

Xếp kệ để trống các hốc. sparrow lồng được mảnh nhưng chưa kịp sắp gọn trong 100 s. HPFN có các cột mảnh lặp đều theo chu kỳ của viên gạch.

![Hình 6. Cùng file set_000700, ba cách xếp: xếp kệ 21 bộ, sparrow xếp cả tấm 27 bộ, HPFN 30 bộ](assets-2026-12-18/demo-700-compare.svg)

Hình 7 vẽ riêng sơ đồ 30 bộ của HPFN. Hình trên tô màu theo loại mảnh: các cột mảnh lớn lặp lại theo chu kỳ của viên gạch. Hình dưới tô màu theo bộ: các bộ đan vào nhau, vì đề chỉ đếm đủ mảnh cho mỗi bộ, không bắt các mảnh của một bộ nằm cạnh nhau.

![Hình 7. set_000700, HPFN: 30 bộ, tô theo loại mảnh và theo bộ](assets-2026-12-18/demo-700-final.svg)

Ba lát cắt A, B, C phóng to ba vùng trong khung đỏ. Mảnh nhỏ nằm trong hốc cong của mảnh lớn, và mọi khe trắng đều từ 1 mm trở lên:

![Hình 8. Ba lát cắt A, B, C của sơ đồ set_000700](assets-2026-12-18/demo-700-slices.svg)

### B3.3 Mười file đội chọn

Đội chọn tay 10 file trải từ file nhỏ (trần 9 bộ) tới file lớn (trần 39 bộ). Cấu hình thi chạy hai lần liền nhau trên laptop ngày 2026-12-18; sparrow xếp cả tấm chạy một lần, 100 s mỗi file. Xếp kệ lấy từ bước 1 của lần chạy thứ nhất (đã kiểm tra trên máy).

**Bảng 11. Mười file đội chọn: số bộ hợp lệ của từng cách xếp.**

| File | Trần diện tích | Xếp kệ | sparrow xếp cả tấm | HPFN lần 1 | HPFN lần 2 | Thời gian HPFN lần 1 và lần 2 |
|---|---|---|---|---|---|---|
| set_000033 | 9 | 6 | 7 | 8 | 8 | 60,7 s và 58,5 s |
| set_000238 | 11 | 7 | 9 | 9 | 9 | 77,0 s và 72,0 s |
| set_000029 | 13 | 8 | 10 | 11 | 11 | 57,5 s và 58,0 s |
| set_000079 | 16 | 11 | 13 | 14 | 14 | 56,5 s và 58,4 s |
| set_000055 | 18 | 12 | 15 | 16 | 16 | 56,4 s và 57,3 s |
| set_000650 | 18 | 13 | 15 | 16 | 16 | 56,3 s và 57,3 s |
| set_000058 | 21 | 14 | 17 | 18 | 18 | 56,4 s và 57,0 s |
| set_000023 | 28 | 18 | 23 | 25 | 25 | 59,5 s và 58,9 s |
| set_000700 | 34 | 21 | 27 | 30 | 29 | 66,1 s và 57,3 s |
| set_000870 | 39 | 25 | 31 | 33 | 33 | 56,2 s và 56,6 s |
| Tổng | 207 | 135 | 167 | 180 | 179 | |

**Bảng 12. Mười file đội chọn: tổng hợp.**

| Đại lượng | Xếp kệ | sparrow xếp cả tấm | HPFN lần 1 | HPFN lần 2 |
|---|---|---|---|---|
| Tổng số bộ, trần 207 | 135 (65,2 %) | 167 (80,7 %) | 180 (87,0 %) | 179 (86,5 %) |
| Tổng vải thừa | 33,05 m² | 20,00 m² | 14,62 m² | 14,87 m² |
| Tỉ lệ dùng vải | 63,3 % | 77,8 % | 83,8 % | 83,5 % |
| Thời gian mỗi file | dưới 0,1 s | trung bình 98,7 s | trung bình 60,3 s, trung vị 57,0 s, chậm nhất 77,0 s | trung bình 59,1 s, trung vị 57,7 s, chậm nhất 72,0 s |
| File bước nén thêm được 1 bộ | không áp dụng | không áp dụng | 3 file: 023, 029, 700 | 2 file: 023, 029 |
| Output lỗi | 0 | 0 | 0 | 0 |

![Hình 9. Mười file đội chọn: số bộ của xếp kệ, sparrow xếp cả tấm và HPFN; vạch đỏ là trần diện tích của từng file](assets-2026-12-18/chart-pick10.svg)

- So từng file với sparrow xếp cả tấm, mỗi lần chạy của HPFN đều thắng 9 file, hòa 1 (set_000238) và không thua file nào. HPFN dùng ít hơn sparrow khoảng 39 s mỗi file.
- Hai lần chạy cho cùng số bộ ở 9 trên 10 file. Chênh lệch giữa hai lần chạy là 1 bộ ở set_000700.
- Lý do của chênh lệch đó: sparrow giải viên gạch có yếu tố ngẫu nhiên. Ở lần 2, viên 2 bộ dài 413,3 mm thay vì 410,6 mm. Dãy 30 bộ vì thế vượt tấm 2,20 %, quá ngưỡng 2 %, nên engine không thử nén và giữ 29 bộ. Ở lần 1, dãy chỉ vượt 1,99 % và bước nén thêm được bộ thứ 30.
- File chậm nhất là set_000238 (77,0 s), vì bước nén thử rồi kẹt và dùng hết quỹ 30 s. Mọi file đều xong trước hạn 110 s.

### B3.4 25 file mẫu: HPFN so với ba cách xếp đơn giản

Cả bốn cách chạy trên cùng 25 file, trên laptop (đã kiểm tra trên máy).

**Bảng 13. 25 file mẫu, trần diện tích 526 bộ.**

| Cách xếp | Số bộ | Tỉ lệ so với trần | Tổng vải thừa | Thời gian mỗi file |
|---|---|---|---|---|
| Xếp kệ | 351 | 66,7 % | 81,0 m² | dưới 0,1 s |
| Xếp một bộ rồi lặp lại | 418 | 79,5 % | không tính | tính từ viên 1 bộ, không chạy riêng |
| sparrow xếp cả tấm | 420 | 79,8 % | 50,3 m² | trung bình 98,6 s |
| HPFN | 448 | 85,2 % | 40,0 m² | trung bình 61,5 s, trung vị 60,1 s, 95 % số file xong trong 79,0 s, chậm nhất 91,2 s |

![Hình 10. 25 file mẫu: số bộ của HPFN và ba cách xếp đơn giản](assets-2026-12-18/chart-compare25.svg)

- So từng file với sparrow xếp cả tấm: HPFN thắng 19 file, hòa 6, không thua file nào. So với xếp kệ: thắng cả 25 file.
- Bước nén thêm bộ ở 5 trên 25 file. Trước bước nén, cùng lượt chạy có 443 bộ.
- Không file nào có output lỗi. Không file nào chạm hạn 110 s.

**Bảng 14. Thời gian của từng phần trong lượt chạy 25 file.**

| Phần | Số file | Thời gian |
|---|---|---|
| Xếp kệ, viên gạch, nhân đôi và lát | 25 | xong ở giây 59,4 trung bình; sớm nhất 56,2, muộn nhất 62,2 |
| Nén, file thêm được một bộ | 5 | 4,4 s trung bình, lâu nhất 18,7 s |
| Nén, file thử nhưng kẹt | 1 | hết quỹ 30 s |
| Nén, file không thử | 19 | 0 s |
| Cả file | 25 | 61,5 s trung bình, chậm nhất 91,2 s |

**Bảng 15. Bốn kiểu kết cục của bước nén, lấy từ cùng lượt chạy.**

| File | Dãy có thêm 1 bộ vượt tấm | Kết cục | Số bộ | Tổng thời gian |
|---|---|---|---|---|
| set_000400 | 2,5 mm | Nén được gần như ngay | 31 lên 32 | 58,8 s |
| set_000240 | 63,4 mm | Nén được sau 18,7 s | 36 lên 37 | 79,0 s |
| set_000200 | 95,1 mm | Kẹt khi còn thừa 9,8 mm, giữ kết quả cũ | 20 | 91,2 s |
| set_000020 | 2,04 % chiều dài, quá ngưỡng 2 % | Không thử | 35 | 61,4 s |

### B3.5 Bước nén trên 160 file mẫu

Đội chạy cấu hình thi trên 160 file mẫu bằng laptop ngày 2026-12-18, lúc máy rảnh. Bảng 16 so số bộ ngay trước và ngay sau bước nén trong cùng lượt chạy (đã kiểm tra trên máy).

**Bảng 16. 160 file mẫu trước và sau bước nén.**

| Đại lượng | Trước bước nén | Sau bước nén |
|---|---|---|
| Số bộ trên 160 file | 2947 | 2986 (+39, +1,32 %) |
| Tỉ lệ so với trần diện tích (3500 bộ) | 84,20 % | 85,31 % |
| Tỉ lệ dùng vải | 81,71 % | 82,74 % |
| File giảm bộ | không áp dụng | 0 |
| Output lỗi | 0 | 0 |
| Khe nhỏ nhất | từ 1,010 mm | từ 1,0019 mm |
| Thời gian mỗi file | không áp dụng | trung bình 60,8 s, trung vị 57,5 s, 95 % số file xong trong 87,7 s, chậm nhất 89,6 s |

![Hình 11. Bước nén trên 160 file: kết quả và thời gian của từng file](assets-2026-12-18/chart-squeeze160.svg)

- Engine thử nén ở 63 file và thêm được một bộ ở 39 file. Ở 97 file còn lại, dãy có thêm 1 bộ dài hơn tấm quá 2 %, nên engine không thử.
- File không thử nén xong sau 57,1 s. File nén được xong sau 59,5 s. File thử nhưng kẹt mất 77,8 s, chậm nhất 89,6 s.
- Mọi lần thắng đều đến trong 17 s đầu của bước nén. Vì vậy đội đặt quỹ nén 30 s.
- Chạy lại 40 file bằng hai bản build liền nhau: số bộ trước bước nén giống nhau ở cả 40 file.

### B3.6 1000 file train, bước nén tắt

Máy hỗ trợ chạy cả 1000 file ngày 2026-12-17 với cấu hình thi nhưng tắt bước nén (đã kiểm tra trên máy). Lượt chạy có bước nén trên 1000 file đang chạy trên máy hỗ trợ. Đội chỉ ghi số của lượt đó khi nó chạy xong.

**Bảng 17. Kết quả trên 1000 file train, bước nén tắt.**

| Đại lượng | Giá trị |
|---|---|
| Số bộ sau bước xếp kệ | 15 051 trên trần diện tích 22 508 (66,87 %) |
| Số bộ cuối | 18 986 trên trần diện tích 22 508 (84,35 %) |
| Tổng vải thừa | 1633,5 m² trên 1000 tấm |
| Tỉ lệ dùng vải | 81,85 % diện tích 1000 tấm |
| Output lỗi | 0 |
| Thời gian mỗi file | trung bình 58,1 s, trung vị 57,9 s, 95 % số file xong trong 63,5 s, chậm nhất 71,6 s |
| File vượt 110 s | 0 |

Không file nào đạt trần diện tích. Có 28 file thiếu 1 bộ, 244 file thiếu 2 bộ, và đa số thiếu 2 đến 4 bộ:

![Hình 12. 1000 file train: số bộ còn thiếu so với trần diện tích và thời gian mỗi file](assets-2026-12-18/chart-train1000.svg)

### B3.7 Trần có tính khe 1 mm

Trần diện tích chỉ chia diện tích tấm cho diện tích một bộ, nên nó coi như các mảnh được chạm nhau. Đề bắt các mảnh cách nhau 1 mm. Vì vậy mỗi mảnh chiếm thêm một viền rộng 0,5 mm quanh nó, và viền của hai mảnh không được chồng lên nhau.

Bất đẳng thức Brunn-Minkowski [9] cho biết: với mọi hình có diện tích A, hình đó cộng viền 0,5 mm có diện tích ít nhất (√A + 0,5·√π)². Mọi viền đều nằm trong tấm vải nới ra 0,5 mm mỗi phía. Từ đó đội có trần có tính khe, đúng cho mọi hình dạng mảnh:

n_khe = ⌊(L·W + L + W + π/4) / Σ qᵢ·(√Aᵢ + 0,5·√π)²⌋, với Aᵢ và qᵢ là diện tích và số lượng của loại mảnh i trong một bộ.

**Bảng 18. Trần diện tích và trần có tính khe trên 1000 file train.**

| Đại lượng trên 1000 file train | Trần diện tích | Trần có tính khe |
|---|---|---|
| Tổng trần số bộ | 22 508 | 22 259 |
| Số file có trần thấp hơn trần diện tích | không áp dụng | 249 file, mỗi file thấp hơn 1 bộ |
| Lượt bước nén tắt (18 986 bộ) so với trần | 84,35 % | 85,30 % |
| Số file đạt trần | 0 | 0 |

Đội tính bảng này ngày 2026-12-18 bằng `tools/gap_bound.py` trên đúng 1000 file train (đã kiểm tra trên máy). Trần này vẫn còn lỏng vì nó coi mỗi mảnh như một hình tròn. Việc siết thêm bằng chu vi thật của mảnh là một phần của nội dung 8.

### B3.8 Web demo

Web chạy trên laptop của đội. Người dùng chọn file JSON, bấm Gửi, theo dõi bước đang chạy và số bộ, rồi xem sơ đồ, bảng kiểm tra và tải JSON. Ảnh dưới chụp từ một lần chạy set_000000 qua web ngày 2026-12-18 (đã kiểm tra trên máy).

![Hình 13. Web lúc đang chạy: bước hiện tại, đồng hồ và số bộ hiện tại](assets-2026-12-18/web-running.jpg)

![Hình 14. Web khi xong: sơ đồ cắt, bảng kiểm tra và nút tải JSON](assets-2026-12-18/web-done.jpg)

### B3.9 Những ý đã đo nhưng không giúp

**Bảng 19. Bảy ý đội đã đo và đã loại.**

| Ý | Kết quả đo | Lý do (tôi đoán) |
|---|---|---|
| Cho sparrow xếp lại cả tấm với thêm 1 bộ sau khi lát | 0 file thêm bộ trên 50 file | 110 s không đủ để sparrow xếp vài trăm mảnh |
| Giải mỗi viên gạch 2 đến 3 lần với điểm xuất phát khác | +1 đến +2 bộ trên 25 file, trong mức chênh giữa hai lần chạy | Viên gạch đã gần tốt nhất |
| Nén lâu hơn: 90 s thay vì 30 s | Các file kẹt vẫn kẹt, thiếu 8 đến 16 mm | Chỗ kẹt là giới hạn mật độ thật |
| Nới ngưỡng thử nén từ 2 % lên 3 % | 0 file thắng trên 25 file | Thiếu trên 2 % thì khe thừa không đủ bù |
| Nhấc mảnh nhỏ ra, nén mảnh lớn, rồi đặt lại mảnh nhỏ | 0 file thắng trên 15 file kẹt | 30 đến 80 % mảnh nhỏ không còn chỗ vừa |
| Dời mảnh bị kẹt sang hốc trống khác | 0 file thắng trên 17 file kẹt | Hiếm khi còn hốc trống đủ lớn |
| Đổi sang dãy viên gạch khác cho thêm 1 bộ | Chỗ kẹt lệch 0 đến 3 mm, 0 file thắng | Các dãy có mật độ gần như nhau |

Đội giữ bảng này vì nó cho biết đâu là giới hạn thật của cách làm. Phần còn thiếu so với trần nằm bên trong viên gạch, không nằm ở cuối tấm.

## B4. Tài liệu tham khảo

1. Bennell, J. A. và Oliveira, J. F. (2008). The geometry of nesting problems: A tutorial. European Journal of Operational Research, 184(2), 397-415. DOI 10.1016/j.ejor.2006.11.038.
2. Leao, A. A. S., Toledo, F. M. B., Oliveira, J. F., Carravilla, M. A. và Alvarez-Valdés, R. (2020). Irregular packing problems: A review of mathematical models. European Journal of Operational Research, 282(3), 803-822. DOI 10.1016/j.ejor.2019.04.045.
3. Imamichi, T., Yagiura, M. và Nagamochi, H. (2009). An iterated local search algorithm based on nonlinear programming for the irregular strip packing problem. Discrete Optimization, 6(4), 345-361. DOI 10.1016/j.disopt.2009.04.002.
4. Gardeyn, J., Vanden Berghe, G. và Wauters, T. (2025). An open-source heuristic to reboot 2D nesting research. arXiv:2509.13329. Mã nguồn: github.com/JeroenGar/sparrow và github.com/JeroenGar/jagua-rs.
5. Costa, M. T., Gomes, A. M. và Oliveira, J. F. (2009). Heuristic approaches to large-scale periodic packing of irregular shapes on a rectangular sheet. European Journal of Operational Research, 192(1), 29-40. DOI 10.1016/j.ejor.2007.09.012.
6. Müller, M., Heidelberger, B., Hennix, M. và Ratcliff, J. (2007). Position based dynamics. Journal of Visual Communication and Image Representation. DOI 10.1016/j.jvcir.2007.01.005.
7. Nguyễn Thị Lệ (2019). Ảnh hưởng của thông số sơ đồ giác tới định mức vải áo T-shirt trong may công nghiệp. Tạp chí Khoa học và Công nghệ, Trường Đại học Công nghiệp Hà Nội, số 50.

Đề thi và toán nền:

8. Ban tổ chức IT Hackathon 2026 (2026). Đề thi vòng loại, thể lệ và bộ 1000 file train tại github.com/miqua2308/ITHackathon.
9. Gardner, R. J. (2002). The Brunn-Minkowski inequality. Bulletin of the American Mathematical Society, 39(3), 355-405. DOI 10.1090/S0273-0979-02-00941-2.

## B5. Kế hoạch và phương pháp nghiên cứu

### B5.1 Mục tiêu

Mục tiêu khoa học là xếp được nhiều bộ hợp lệ nhất trên tấm vải cố định trong 2 phút, và không bao giờ ghi ra bộ lỗi. Trong một file, thêm một bộ là giảm WA một lượng A_bộ, nên mục tiêu này chính là giảm tổng WA mà BTC dùng để xếp hạng.

**Bảng 20. Chỉ tiêu của đề tài trên 1000 file train.**

| Chỉ tiêu | Mức hiện có (bước nén tắt) | Mức hướng tới (cấu hình thi) |
|---|---|---|
| Số bộ so với trần diện tích | 84,35 % | từ 85,3 %, theo mức tăng đo được trên 160 file |
| Tổng vải thừa | 1633,5 m² | dưới 1560 m² |
| Output lỗi | 0 | 0 |
| File chậm nhất | 71,6 s | dưới 110 s |
| Thời gian trung bình | 58,1 s | dưới 65 s |

Mức hướng tới là chỉ tiêu, không phải kết quả đo. Đội chỉ dùng thời gian để so khi tổng WA của hai cách bằng nhau, đúng như cách chấm.

### B5.2 Nội dung

**Nội dung 1: mô hình bài toán và bộ kiểm.**

- Mục tiêu: output nào ghi ra cũng hợp lệ theo đúng cách chấm của đề.
- Phương pháp: bộ kiểm đọc lại chính chuỗi JSON sắp ghi. Nó đếm đủ loại và số lượng mảnh của từng bộ. Nó kiểm mỗi mảnh là mảnh gốc sau đúng một phép xoay và một phép dời, sai lệch tối đa 1e-7 mm. Nó kiểm mọi đỉnh nằm trong tấm và mọi cặp mảnh cách nhau từ 1 + 1e-5 mm.
- Lý do chọn: bộ giải bên dưới dùng số thực 32 bit. Một bộ kiểm 64 bit độc lập là cửa cuối, và nó bỏ bộ vi phạm thay vì bỏ cả file.

**Nội dung 2: viên gạch, nhân đôi và lát.**

- Mục tiêu: thu bài toán cả tấm về bài toán vài chục mảnh mà sparrow giải tốt trong 35 s.
- Phương pháp: engine giải song song 4 viên gạch 1 đến 4 bộ. Nó nhân đôi viên ngắn nhất tính theo mỗi bộ, 2 lần, mỗi lần 10 s. Nó đo bước lặp của từng viên và bản xoay 180° của viên đó. Quy hoạch động chọn dãy viên gạch nhiều bộ nhất trong 6000 mm.
- Lý do chọn: trên 25 file, cách này thắng sparrow xếp cả tấm ở 19 file, hòa 6, không thua file nào (đã kiểm tra trên máy).

**Nội dung 3: nén tập thể.**

- Mục tiêu: đặt thêm đúng một bộ khi dãy viên gạch có thêm 1 bộ chỉ dài hơn tấm tối đa 2 %.
- Phương pháp: mỗi mảnh là một vật rắn có vị trí và góc xoay. Engine đẩy mép phải vào từng bước, rồi quét lặp qua các cặp mảnh gần nhau và sửa vị trí để khe đạt 1,002 mm, theo kiểu chiếu ràng buộc trên vị trí [6]. Khoảng cách tính chính xác giữa đỉnh và cạnh bằng số thực 64 bit. Sáu nhánh chạy song song; nhánh đầu tiên tới 6000 mm và qua bộ kiểm được nhận.
- Lý do chọn: nó nhằm đúng điều đề chấm, tức số bộ nguyên. Nó cũng an toàn: không tới đích thì kết quả cũ được giữ.

**Nội dung 4: chia thời gian và song song.**

- Mục tiêu: dùng 2 phút cho đúng chỗ trên máy chấm.
- Phương pháp: engine đọc số luồng lúc chạy và chia các viên gạch vào các nhóm 2 luồng. Cấu hình thi dùng viên gạch 35 s, nén tối đa 30 s, hạn dừng 110 s tính từ lúc nhận file. Trên máy không có AVX2, cùng mã nguồn được build không có AVX2 và tăng viên gạch lên 70 s; bản này đạt 896 bộ trên 50 file mẫu (đã kiểm tra trên máy).
- Lý do chọn: đội chỉ giữ một cấu hình thi, chọn bằng số đo. Bản dự phòng dùng cùng mã nguồn và chỉ dùng khi máy chấm thiếu tập lệnh.

**Nội dung 5: web và bộ đo.**

- Mục tiêu: người dùng chạy được engine qua trình duyệt, và mọi con số trong thuyết minh đều tái lập được.
- Phương pháp: server Rust nhận file, trả mã job ngay, trình duyệt hỏi tiến độ mỗi 0,5 s rồi vẽ sơ đồ và bảng kiểm tra. Bộ đo chạy cả thư mục file, ghi CSV từng file gồm số bộ ở từng bước và thời điểm đạt, và chạy tiếp được khi bị ngắt.
- Lý do chọn: không có request nào bị giữ tới 100 s, nên mạng chập chờn không làm hỏng một lượt chạy. Engine cũng chạy độc lập bằng dòng lệnh từ file JSON, không cần web.

**Nội dung 6: chế độ xưởng và bảng định mức vải, phần phát triển thêm.**

- Mục tiêu: dùng lại engine cho nhu cầu của xưởng may (mục B6, Bảng 24 đến 27).
- Phương pháp: thêm công tắc "Thi đấu" và "Xưởng" trên web. Ở chế độ xưởng, người dùng chọn loại vải, sửa giá mỗi mét, nhập số bộ của đơn hàng, và bật khóa canh sợi nếu cần. Web quy số bộ mỗi tấm ra số tấm, mét vải và tiền vải, đặt cạnh mốc xếp kệ.
- Lý do chọn: bộ phận kinh doanh của xưởng cần định mức vải để báo giá trong vài phút, không phải chờ phòng kỹ thuật.

**Nội dung 7: bộ điều phối học từ log, thành phần AI làm ở chung kết.**

- Mục tiêu: một mô hình nhỏ quyết định cách tiêu 2 phút cho từng file, thay cho các ngưỡng đặt tay. Mô hình không đặt mảnh và không sửa sơ đồ.
- Dữ liệu: bộ đo đã ghi cho từng file số bộ ở từng bước và thời điểm đạt. Ở chung kết, đội ghi thêm chiều dài từng viên gạch, phần vượt của dãy có thêm 1 bộ, và kết cục của bước nén. Sau đó đội chạy lại 1000 file train để có dữ liệu học. Dữ liệu chỉ chứa hình học rập do BTC cấp, không có dữ liệu cá nhân.
- Phương pháp: mô hình là cây quyết định tăng cường cỡ nhỏ, đầu vào là đặc trưng hình học của bộ rập và số đo của các bước đầu. Nó trả lời ba câu: có nên thử nén không, nén trong bao lâu, và viên gạch cỡ nào đáng được thêm luồng.
- Cách đánh giá: đội chia 1000 file thành 5 phần, học trên 4 phần và đo trên phần còn lại. Đội báo riêng hai loại sai: bỏ qua một file lẽ ra thêm được bộ, và thử một file sẽ kẹt. Loại sai thứ nhất mất một bộ, nên ngưỡng quyết định được đặt để nó không xảy ra trên phần chưa học. Mô hình chỉ được bật khi số đo cho thấy nó không làm mất bộ nào và có rút thời gian.
- Lý do chọn: trên 160 file mẫu, 24 file thử nén rồi kẹt, mỗi file tốn thêm khoảng 21 s so với file không thử (đã kiểm tra trên máy). Nếu đoán đúng cả 24 file, thời gian trung bình giảm khoảng 3 s mỗi file; đây là mức trần của lợi ích. Hình 11 cho thấy tín hiệu có thật: file thiếu dưới 70 mm gần như luôn nén được, file thiếu trên 90 mm gần như luôn kẹt.
- An toàn: mô hình đoán sai thì engine chỉ mất thời gian. Sơ đồ an toàn, quy tắc giữ kết quả tốt nhất và bộ kiểm vẫn chạy như cũ, và người dùng tắt được mô hình bằng một công tắc.

**Nội dung 8: phiếu kiểm chứng sơ đồ và trần chặt hơn.**

- Mục tiêu: người nhận sơ đồ tự kiểm lại được kết quả mà không cần tin engine, và biết sơ đồ còn cách trần bao xa.
- Phương pháp: với mỗi output, engine xuất kèm một phiếu. Phiếu ghi mã băm của input và output, số bộ, khe nhỏ nhất, trần có tính khe, thời gian chạy, phiên bản engine, và những quyết định do mô hình đề xuất. Một chương trình kiểm độc lập đọc phiếu cùng output rồi tính lại mọi con số. Trên web, phiếu hiện cạnh sơ đồ.
- Trần: đội siết trần có tính khe bằng chu vi thật của từng mảnh, thay cho chu vi hình tròn cùng diện tích. Đội chứng minh điều kiện để cách tính đó đúng với mảnh lõm.
- Lý do chọn: bộ kiểm đã có sẵn, phiếu là cách đưa nó tới tay người dùng. Phiếu cũng là nơi ghi nhãn "do mô hình đề xuất" mà quy định về minh bạch AI yêu cầu.

### B5.3 Rủi ro và cách xử lý

**Bảng 21. Năm rủi ro chính và phần đã chuẩn bị.**

| Rủi ro | Hậu quả nếu xảy ra | Phần đã chuẩn bị |
|---|---|---|
| Máy chấm ít luồng hơn hoặc không có AVX2 | Viên gạch kém hơn trong cùng thời gian | Engine tự chia nhóm luồng theo số luồng. Bản dự phòng không AVX2, viên gạch 70 s, đạt 896 bộ trên 50 file (đã kiểm tra trên máy) |
| Bước nén kẹt và tốn thời gian | File chậm thêm khoảng 21 s | Quỹ nén dừng ở 30 s, hạn cứng 110 s. Nội dung 7 học cách bỏ qua các file sẽ kẹt |
| File có bộ rập khác xa bộ train | Viên gạch xếp kém hoặc không kịp | Sơ đồ xếp kệ luôn có sau vài mili giây; kho chỉ nhận sơ đồ đã qua bộ kiểm |
| Máy thiếu bộ nhớ khi chạy dài | Tiến trình bị hệ điều hành dừng giữa chừng | Mỗi file được giải độc lập; bộ đo chạy tiếp từ file dở. Một lượt đo trên laptop từng dừng sau 25 file vì thiếu bộ nhớ (đã kiểm tra trên máy) |
| Thư viện bên thứ ba thay đổi | Bản build khác đi, số đo lệch | sparrow nằm trong kho mã của đội; mọi bản build dùng chế độ không tải thư viện từ mạng |

## B6. Sản phẩm của đề tài

**Bảng 22. Sản phẩm đăng ký.**

| Sản phẩm | Nội dung | Trạng thái |
|---|---|---|
| 01 engine HPFN | Chương trình dòng lệnh viết bằng Rust: giải một file, đo cả thư mục, kiểm output, nén sơ đồ, xếp cuộn, vẽ SVG | DONE |
| 01 website | Gửi file JSON, theo dõi tiến độ, xem sơ đồ và bảng kiểm tra, tải kết quả | DONE |
| 01 bộ đo và số liệu | CSV từng file cho mọi lượt đo nêu trong mục B3 | DONE |
| Cấu hình thi | Viên gạch 35 s, nhân đôi 2 lần, nén 30 s, hạn 110 s | DONE |
| Chế độ xưởng | Xếp cuộn và khóa canh sợi đã chạy ở dòng lệnh; công tắc và bảng định mức trên web làm ở chung kết | Lõi DONE, giao diện OPEN |
| Bộ điều phối học từ log | Thành phần AI chia thời gian cho từng file (nội dung 7) | OPEN, làm ở chung kết |
| Phiếu kiểm chứng sơ đồ | Phiếu và chương trình kiểm độc lập (nội dung 8) | OPEN, làm ở chung kết |

Bản dự thi vòng loại không chứa mô hình học máy. Phần xếp hình dùng sparrow 0.3.0 (MIT) và jagua-rs 2.0.0 (MPL-2.0). Viên gạch, nhân đôi, lát, nén tập thể, bộ kiểm, web và bộ đo do đội thiết kế và viết, có dùng trợ lý AI theo Bảng 30.

### Ứng dụng cho doanh nghiệp

Tiền vải thường là phần lớn nhất trong giá thành một đơn hàng may. HPFN đưa ra hai con số mà xưởng cần ngay: mỗi tấm vải cắt được bao nhiêu bộ, và cả đơn hàng tốn bao nhiêu mét vải. Bảng 23 nêu năm cách dùng, tách rõ phần đã chạy và phần làm sau.

**Bảng 23. Năm cách dùng HPFN ở xưởng may.**

| Cách dùng | Ai dùng | HPFN làm gì | Trạng thái |
|---|---|---|---|
| Báo giá nhanh định mức vải | Bộ phận kinh doanh | Giải sơ đồ trong 2 phút trên web, quy ra mét vải và tiền vải cho đơn hàng | Engine và web DONE; bảng định mức OPEN, làm ở chung kết |
| Khóa canh sợi | Phòng kỹ thuật | Chỉ cho xoay 0° và 180° để mảnh đi đúng chiều sợi vải | DONE ở dòng lệnh, đã đo trên 2 file (Bảng 25) |
| Cắt theo cuộn vải | Phòng cắt | Xếp đơn hàng lên cuộn có khổ cố định, tìm chiều dài ngắn nhất | Xếp một viên gạch DONE; ghép cả đơn hàng OPEN |
| Đơn hàng nhiều cỡ | Phòng kế hoạch | Một viên gạch chứa một tỉ lệ cỡ, ví dụ 1 cỡ S, 2 cỡ M và 1 cỡ L | OPEN, làm ở chung kết |
| Chọn khổ vải trước khi mua | Phòng thu mua | Giải cùng bộ rập với nhiều khổ vải, nhân số mét với giá của từng khổ | Engine đã đọc khổ vải từ file JSON; chưa đo, OPEN |

Hai hướng khác cần thêm phần cứng hoặc dữ liệu của xưởng, nên đội để sau chung kết: né vùng lỗi trên vải, và co giãn rập theo độ co rút của từng lô vải.

**Bảng 24. Sản phẩm được dùng như thế nào.**

| Câu hỏi | Trả lời |
|---|---|
| Ai dùng | Người lập sơ đồ cắt ở phòng kỹ thuật, và bộ phận kinh doanh khi báo giá |
| Chạy ở đâu | Trên một laptop hoặc máy trạm đặt tại xưởng. Bộ rập của khách hàng không rời khỏi máy đó |
| Đầu vào và đầu ra | Vào: bộ rập dạng JSON. Ra: sơ đồ JSON, hình SVG, và ở chung kết thêm phiếu định mức |
| Ai quyết định | Người vận hành xem sơ đồ rồi mới cho cắt. Engine chỉ đề xuất |
| Năng lực | Khoảng 60 sơ đồ mỗi giờ trên một máy 16 luồng, không cần GPU, tính từ thời gian trung bình 58 đến 62 s mỗi file |
| Chi phí hạ tầng | 0 đồng: không thuê máy chủ, không dùng dịch vụ trả phí |
| Mở rộng | Mỗi file được giải độc lập, nên thêm máy là thêm năng lực theo tỉ lệ |

**Bảng 25. Khóa canh sợi: số đo đã có (đã kiểm tra trên máy, 2026-12-18).**

| Phép đo | File | Xoay tự do | Khóa 0° và 180° | Chênh lệch |
|---|---|---|---|---|
| Cuộn khổ 1500 mm, 4 bộ, 30 s | set_000000 | 784,8 mm | 821,0 mm | tốn thêm 4,6 % vải |
| Cuộn khổ 1500 mm, 4 bộ, 30 s | set_000600 | 781,3 mm | 785,6 mm | tốn thêm 0,55 % vải |
| Tấm 6 m, cấu hình thi, bước nén tắt | set_000000 | 30 bộ | 29 bộ | mất 1 bộ |
| Tấm 6 m, cấu hình thi, bước nén tắt | set_000600 | 32 bộ | 31 bộ | mất 1 bộ |

Hai file chưa đủ để kết luận cho cả tập dữ liệu. Ở chung kết, đội đo khóa canh sợi trên 50 file và đưa bước nén vào chế độ này; khi khóa canh sợi, bước nén chỉ được dịch mảnh, không được xoay.

**Bảng 26. Một đơn 120 bộ set_000000: cắt theo cuộn và cắt theo tấm (đã kiểm tra trên máy).**

| Cách cắt | Vải cần |
|---|---|
| Cuộn khổ 1500 mm: 10 lần viên gạch 12 bộ, bước lặp 2334,0 mm | 23,34 m |
| Tấm 6 m: 4 tấm, mỗi tấm 31 bộ | 24,00 m, dư chỗ cho 4 bộ |

Tính theo mỗi bộ, viên gạch trên cuộn tốn 194,5 mm vải, còn tấm đã nén tốn 193,5 mm. Bước nén vì vậy cũng có ích cho cuộn vải, và đó là một việc của chung kết.

Giao diện chế độ xưởng ở Hình 15 là bản phác cho chung kết. Người dùng chọn loại vải trong danh sách; mỗi loại có sẵn một giá mặc định lấy từ Bảng 27, và xưởng sửa lại theo giá nhập thật của mình.

![Hình 15. Phác thảo giao diện chế độ xưởng: định mức và tiền vải cho đơn 121 bộ set_000000](assets-2026-12-18/ui-fabric-cost.svg)

**Bảng 27. Giá vải tham khảo cho ô chọn loại vải (giá bán theo mét, khổ khoảng 1,5 m, tra ngày 2026-12-18).**

| Loại vải | Dùng cho | Khoảng giá mỗi mét | Giá mặc định trên web | Nguồn |
|---|---|---|---|---|
| Kaki 83/17 (83 % cotton, 17 % polyester) | Quần kaki, quần công sở | 55 000 đến 68 000 đồng | 62 000 đồng | Bảng giá của một xưởng đồng phục (located) |
| Kaki thun | Quần tây co giãn | 50 000 đến 65 000 đồng | 58 000 đồng | Bảng giá của hai cửa hàng vải (located) |
| Jean phổ thông | Quần jean | 60 000 đến 120 000 đồng | 90 000 đồng | Bài viết về vải denim của một cửa hàng (located) |
| Jean co giãn 4 chiều | Quần jean ôm | 120 000 đến 250 000 đồng | 185 000 đồng | Cùng nguồn với dòng trên (located) |

Giá mặc định là điểm giữa của khoảng giá. Đây là giá bán lẻ hoặc bán sỉ nhỏ, không phải giá hợp đồng của xưởng, nên web luôn cho người dùng sửa giá.

### AI có trách nhiệm và tuân thủ

**Bảng 28. Yêu cầu của thể lệ và cách sản phẩm đáp ứng.**

| Yêu cầu của thể lệ | Cách sản phẩm đáp ứng |
|---|---|
| Dữ liệu hợp pháp (Điều 11) | Đội chỉ dùng 1000 file train do BTC cấp. Dữ liệu là hình học rập, không có dữ liệu cá nhân |
| Dữ liệu người dùng | Web không có tài khoản và không thu thông tin người dùng. File gửi lên được xử lý trong bộ nhớ và không ghi ra đĩa ở chế độ mặc định (đã kiểm tra trên máy) |
| Minh bạch AI (Điều 10) | Bản vòng loại không có mô hình học máy. Ở chung kết, phiếu kiểm chứng ghi rõ quyết định nào do mô hình đề xuất |
| Giám sát của con người | Người vận hành tắt được mô hình, và là người duyệt sơ đồ trước khi cắt |
| An toàn | Bộ kiểm chặn mọi bộ vi phạm trước khi ghi. Engine luôn có sơ đồ an toàn và dừng trước 110 s |
| Không thiên lệch | Sản phẩm không ra quyết định về con người. Đội báo số đo của mô hình theo từng nhóm file, để nó không bỏ rơi nhóm bộ rập nào |
| Dữ liệu của đội khác | Đội không đưa dữ liệu cá nhân của người khác vào công cụ AI (Điều 10.4) |

**Bảng 29. Mã nguồn có sẵn và giấy phép (Điều 9).**

| Thành phần | Nguồn gốc | Giấy phép | Cách dùng |
|---|---|---|---|
| Engine HPFN, web, bộ đo | Đội viết trước chung kết | Giấy phép mã nguồn mở của đội, ghi trong kho mã | Công khai tại github.com/LineLuLan/Hybrid-Periodic-to-Free-Nesting trước ngày 2026-12-26, khai báo theo Điều 9.2; phần làm trong 24 giờ nằm ở kho mã mới |
| sparrow 0.3.0 | github.com/JeroenGar/sparrow | MIT | Nằm trong kho mã của đội kèm tệp LICENSE gốc; mọi chỗ đội sửa ghi trong `vendor/sparrow/VENDORED.md` |
| jagua-rs 2.0.0 | github.com/JeroenGar/jagua-rs | MPL-2.0 | Dùng nguyên bản, không sửa |
| 166 thư viện Rust khác | crates.io | MIT, Apache-2.0, BSD, Zlib hoặc Unicode | Liệt kê trong `THIRD-PARTY-NOTICES.md` (đã kiểm tra trên máy) |

**Bảng 30. Khai báo công cụ AI theo Điều 10 của thể lệ.**

| Công cụ | Nhà cung cấp | Dùng vào việc gì | Không dùng vào việc gì |
|---|---|---|---|
| Claude Code | Anthropic | Lập kế hoạch, soạn đặc tả, rà soát mã, phân tích số đo, vẽ hình, soạn tài liệu | Không chạy trong sản phẩm; không tạo số đo |
| Codex | OpenAI | Viết mã và test theo đặc tả của đội; rà soát độc lập mã nguồn và bản thuyết minh | Không chạy trong sản phẩm; không tạo số đo |

Mọi số đo trong tài liệu do engine của đội tạo ra trên hai máy ở Bảng 9, không do công cụ AI viết ra. Mọi thay đổi do công cụ AI viết đều phải qua bộ kiểm thử và lượt đo trên file thật trước khi đội giữ lại. Thành viên phụ trách từng phần đọc và giải thích được mã của phần đó.

Ngày ...... tháng ...... năm ......

Nhóm trưởng (họ tên, chữ ký): `[Line điền]`

## Nguồn

### Đề và dữ liệu

- Đề thi vòng loại, thể lệ và Mẫu S1 của IT Hackathon 2026 (2026-12-18, đã kiểm tra trên máy).
- Dataset github.com/miqua2308/ITHackathon, 1000 file train (2026-12-04, đã kiểm tra trên máy).

### Số đo của đội

Mỗi bảng số đều có tệp CSV hoặc log đi kèm:

- Bảng 1, 10 đến 12, Hình 7 đến 8: 10 file đội chọn, laptop, `results/pick10_run1.csv`, `results/pick10_run2.csv`, `results/pick10_sparrow.csv` (2026-12-18, đã kiểm tra trên máy).
- Bảng 1, 3, 13 đến 15, Hình 10: 25 file, laptop, `results/main25_fast35sq30.csv` cho HPFN và xếp kệ; `results/f3_b1_sparrow.csv` cho sparrow xếp cả tấm (2026-12-15 và 2026-12-18, đã kiểm tra trên máy).
- Bảng 7 và 8, dòng nhân đôi: 25 file, laptop, bật và tắt nhân đôi (2026-12-15, đã kiểm tra trên máy).
- Bảng 1 và 16, Hình 11: 160 file mẫu, laptop, bốn nhóm 40 file cách đều (2026-12-18, đã kiểm tra trên máy).
- Bảng 1, 17 và 18, Hình 12: 1000 file train, máy hỗ trợ, `results/train1000_fast35.csv` (2026-12-17, đã kiểm tra trên máy).
- Bảng 5, 25 và 26, Hình 3 đến 5: các lần chạy set_000000 và set_000600 trên laptop (2026-12-18, đã kiểm tra trên máy).
- Nội dung 4 và Bảng 21, bản dự phòng: 50 file, laptop, `results/f4_contest_t16_b70.csv` (2026-12-15, đã kiểm tra trên máy).

### Phép tính từ số đo

- Trần có tính khe: `python tools/gap_bound.py data/train results/train1000_fast35.csv` (2026-12-18, đã kiểm tra trên máy).
- Tổng vải thừa và thời gian theo phân vị: tính từ các CSV trên, phân vị 95 % lấy theo hạng gần nhất (2026-12-18, đã kiểm tra trên máy).

### Mã nguồn và giấy phép

- Bộ kiểm thử: `cargo test --release --offline`, 250 đạt, 1 bỏ qua (2026-12-18, đã kiểm tra trên máy).
- Số dòng mã ở Bảng 6: đếm trên các tệp trong `src/` và `web/` (2026-12-18, đã kiểm tra trên máy).
- Giấy phép thư viện: `cargo metadata --offline`, 168 gói (2026-12-18, đã kiểm tra trên máy).
- Web không ghi file ra đĩa ở chế độ mặc định: đọc `src/bin/hpfn-server.rs` (2026-12-18, đã kiểm tra trên máy).
- Quy hoạch động lát: `src/pitch.rs`, hàm `best_plan` và kiểu `Frontier`; phép tìm bước lặp dừng ở 0,01 mm (2026-12-18, đã kiểm tra trên máy).
- Bộ kiểm và sửa: `src/validate.rs`, tìm chính xác khi nhóm xung đột có tối đa 20 bộ (2026-12-18, đã kiểm tra trên máy).

### Bài báo và thư viện

- Mục [1], [2], [3], [5], [6]: thông tin xuất bản và DOI (2026-12-18, located).
- Mục [4]: arXiv 2509.13329, TROUSERS 91,73 % trong 20 phút với 3 luồng (2026-12-04, cited); README của sparrow (2026-12-14, read).
- Mục [7]: trang bài báo trên vjol.info.vn (2026-12-18, located).
- Mục [9]: trang bài báo trên ams.org, tập 39 số 3, trang 355-405 (2026-12-18, located).
- Thể lệ IT Hackathon 2026, Điều 8, 9, 10, 11, 15 và 32 (2026-12-18, đã kiểm tra trên máy).

### Giá vải (Bảng 27)

- Kaki 83/17, 55 000 đến 68 000 đồng mỗi mét: dongphucnamphuong.com, bài "Vải kaki Thành Công" (2026-12-18, located).
- Kaki thun, khoảng 50 000 đến 65 000 đồng mỗi mét: vaithunthienminh.com và vaiphelieu.com (2026-12-18, located).
- Jean phổ thông 60 000 đến 120 000 đồng, jean co giãn 4 chiều 120 000 đến 250 000 đồng mỗi mét: hoangngocdiep.vn, bài "Vải denim là gì" (2026-12-18, located).
- Đội mới đọc các khoảng giá này trong kết quả tìm kiếm, chưa mở từng trang để đối chiếu. Trước khi nộp bản chung kết, đội mở lại từng trang và cập nhật giá.
