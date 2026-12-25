# HPFN: Hồ Sơ Đăng Ký vòng loại IT Hackathon 2026

2026-12-19 · Line · Hồ Sơ Đăng Ký theo khung Mẫu S1, bản đầy đủ
> Mục đích: Hồ Sơ Đăng Ký của đội cho vòng loại IT Hackathon 2026. Phần A và B theo đúng thứ tự Mẫu S1; phần C nêu hướng phát triển; các phụ lục chứa số liệu từng file, nghiên cứu bên lề và bằng chứng để tự kiểm lại. Hồ sơ chỉ mô tả cấu hình đội nộp thi; các cách xếp khác chỉ là mốc so sánh.

## Tóm tắt (TL;DR)

- HPFN không xếp từng mảnh trên cả tấm. Engine giải thật khít một "viên gạch" chứa 1 đến 4 bộ quần, nhân đôi viên gạch, lát kín tấm bằng quy hoạch động, rồi nén mọi mảnh cùng lúc để đặt thêm một bộ.
- Trên 25 file mẫu, HPFN xếp 448 bộ; sparrow xếp cả tấm được 420 bộ; xếp kệ được 351 bộ. So từng file với sparrow, HPFN thắng 19 file, hòa 6, không thua file nào. Mỗi file mất trung bình 61,5 s, không có output lỗi (đã kiểm tra trên máy).
- Sản phẩm gồm engine Rust, website bốn màn hình (xếp sơ đồ, kết quả đo, đơn hàng và tiền vải, thử khổ vải) và bộ đo tái lập. Cùng một engine vừa dự thi vừa tính mét vải và tiền vải cho xưởng may.

## Bản đồ hồ sơ

| Phần | Trả lời câu hỏi |
|---|---|
| Kết quả chính, đóng góp, thuật ngữ | HPFN đạt được gì, mới ở đâu, từ ngữ nghĩa là gì |
| A. Thông tin chung | Đội là ai, đề tài tên gì |
| B1. Tổng quan | Bài toán là gì, thế giới và trong nước đã làm tới đâu, còn thiếu gì |
| B2. Ý tưởng, cấp thiết, tính mới | Vì sao cần làm, HPFN làm thế nào, khác các cách khác ở đâu |
| B3. Kết quả sơ khởi | Số đo trên 10, 25, 160 và 1000 file, demo một file, độ ổn định |
| B4. Tài liệu tham khảo | Bài báo và mã nguồn đội dựa vào |
| B5. Kế hoạch và phương pháp | Mục tiêu, tám nội dung, rủi ro |
| B6. Sản phẩm | Engine, website, ứng dụng cho xưởng, tuân thủ thể lệ |
| C. Hướng phát triển | Mười một hướng phát triển, sáu hướng trong đó từ ghi chép "Ứng dụng cho doanh nghiệp" của đội |
| Phụ lục A đến D | Số liệu từng file, nghiên cứu engine, nghiên cứu ngành may, cấu hình máy và bằng chứng |

### Kết quả chính

> Mục này: các con số chính, mỗi dòng một tập đo riêng. Số của các tập không cộng lẫn với nhau.

**Bảng 1. Các số đo chính (đã kiểm tra trên máy).**

| Tập đo | Máy | HPFN | Mốc so sánh | Thời gian mỗi file | Output lỗi |
|---|---|---|---|---|---|
| 10 file đội chọn, trần 207 bộ | Laptop | 180 bộ (87,0 % trần); lần chạy thứ hai 179 bộ | sparrow cả tấm 167; xếp kệ 135 | trung bình 60,3 s; chậm nhất 77,0 s | 0 |
| 25 file mẫu, trần 526 bộ | Laptop | 448 bộ (85,2 % trần) | sparrow cả tấm 420; xếp kệ 351 | trung bình 61,5 s; 95 % số file xong trong 79,0 s; chậm nhất 91,2 s | 0 |
| 160 file mẫu | Laptop | Bước nén thêm 39 bộ (+1,32 %), không file nào giảm bộ | Cùng lượt chạy, trước và sau bước nén | trung bình 60,8 s; 95 % số file xong trong 87,7 s; chậm nhất 89,6 s | 0 |
| 1000 file train, cấu hình thi | Máy hỗ trợ | 19 288 bộ (85,69 % trần) | trước bước nén 19 062; lượt tắt bước nén ngày 2026-12-17: 18 986; xếp kệ 15 051 | trung bình 60,4 s; trung vị 57,2 s; 95 % số file xong trong 86,0 s; chậm nhất 91,3 s | 0 |

Tổng vải thừa trên 25 file mẫu là 40,03 m² với HPFN, 50,32 m² với sparrow xếp cả tấm, và 80,97 m² với xếp kệ. Trên 1000 file train với cấu hình thi, tổng vải thừa là 1 512,40 m². HPFN dùng 83,20 % diện tích vải (đã kiểm tra trên máy). Mọi file chạy xong trước hạn 110 s mà đội tự đặt, thấp hơn giới hạn 120 s của đề.

### Đóng góp của đề tài

> Mục này: năm điều đội làm ra, mỗi điều có số đo ở mục B3 hoặc phụ lục.

1. **Viên gạch có nhân đôi.** Bài toán 500 đến 1400 mảnh được thu về bài toán vài chục mảnh. Mỗi lần nhân đôi, mép nối giữa hai viên gạch được nén lại.
2. **Lát bằng bước lặp chính xác và quy hoạch động.** Engine đo khoảng dịch nhỏ nhất giữa mọi cặp viên gạch bằng số thực 64 bit, rồi chọn dãy viên gạch có nhiều bộ nhất.
3. **Nén tập thể chính xác.** Mọi mảnh cùng dịch và xoay để gom khe thừa rải khắp tấm. Bước này nhắm đúng mục tiêu của đề: thêm trọn một bộ.
4. **Trần có tính khe 1 mm.** Trần này chặt hơn trần diện tích ở 249 trên 1000 file train.
5. **Bộ kiểm độc lập, bộ đo tái lập và website cho xưởng.** Mọi output được kiểm lại trước khi ghi. Mọi con số trong hồ sơ có lệnh và tệp CSV đi kèm. Website quy kết quả ra số tấm, mét vải và tiền vải.

### Thuật ngữ

| Từ | Nghĩa trong hồ sơ này |
|---|---|
| Bộ | Một chiếc quần: đủ mọi loại mảnh với đúng số lượng đề cho |
| Viên gạch | Khối chứa 1 đến 4 bộ hoàn chỉnh, xếp trong dải cao 1500 mm với chiều dài ngắn nhất |
| Bước lặp | Khoảng dịch ngang nhỏ nhất để đặt một viên gạch sau viên khác mà mọi khe vẫn từ 1 mm |
| Nén tập thể | Đẩy mép phải của sơ đồ vào từng bước; mọi mảnh cùng dịch và xoay nhẹ để nhường chỗ |
| Trần diện tích | Số bộ lớn nhất nếu không có khe: diện tích tấm chia diện tích một bộ, làm tròn xuống |
| Trần có tính khe | Số bộ lớn nhất khi tính cả khe 1 mm giữa các mảnh (mục B3.8) |
| Vải thừa (WA) | Diện tích tấm trừ tổng diện tích các bộ hợp lệ; đề chấm bằng đại lượng này |
| Tỉ lệ dùng vải | Tổng diện tích các bộ hợp lệ chia diện tích tấm; ngành may gọi là hiệu suất sơ đồ |
| Xếp kệ | Bọc mỗi mảnh trong một hình chữ nhật rồi xếp thành cột; mốc so sánh đơn giản nhất |
| sparrow xếp cả tấm | Bộ giải nesting mã nguồn mở sparrow [4] xếp mọi mảnh của tấm trong 100 s; mốc so sánh mạnh nhất |
| Chế độ nhanh, chế độ thi | Hai mức thời gian trên website: 45 s để báo giá và thử khổ vải, 110 s là cấu hình thi |
| Laptop, máy hỗ trợ | Laptop chạy web lúc chấm; máy hỗ trợ chỉ chạy bộ test lớn (Phụ lục D) |

## A. Thông tin chung

> Mục này: thông tin đội theo Mẫu S1. Thông tin cá nhân chỉ điền vào bản nộp cho BTC, không đưa lên bản công khai này.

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

Bảng không gồm nhóm trưởng.

| TT | Họ và tên | Mã số sinh viên | Khoa | Trường | Email | Số điện thoại |
|---|---|---|---|---|---|---|
| 1 | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` |
| 2 | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` |
| 3 | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` | `[điền]` |

## B1. Tổng quan tình hình nghiên cứu trong, ngoài nước

> Mục này: bài toán của đề, các hướng làm đã có trên thế giới và trong nước, và chỗ các hướng đó dừng lại trên đề này.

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

Ngành dệt may Việt Nam ước xuất khẩu khoảng 46 tỷ USD năm 2025, đứng thứ ba thế giới sau Trung Quốc và Bangladesh (located, Phụ lục C1). Phần lớn là gia công, nơi tiền vải và định mức vải quyết định biên lợi nhuận. Đội chưa tìm thấy công bố trong nước về thuật toán giác sơ đồ tự động cho bộ rập quần.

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
| HPFN | Viên gạch 1 đến 4 bộ, nhân đôi, lát, nén tập thể | Phần còn thiếu nằm bên trong viên gạch (Phụ lục B6) | 448 bộ, 85,2 % trần, 61,5 s mỗi file (đã kiểm tra trên máy) |

### B1.5 Vấn đề còn tồn tại

**Bảng 4. Bốn vấn đề mà các hướng trên chưa giải quyết cho đề này.**

| Vấn đề | Bằng chứng |
|---|---|
| Các thuật toán tối thiểu chiều dài dải; đề lại cố định cả hai chiều và đếm bộ nguyên | Dải ngắn đi 1 % không đổi WA, trừ khi nhờ đó vừa thêm đúng một bộ |
| sparrow cần 20 phút cho 91,73 %; đề cho 2 phút với 500 đến 1400 mảnh | sparrow xếp cả tấm trong 100 s đạt 79,8 % trần diện tích trên 25 file (đã kiểm tra trên máy) |
| Bộ giải dùng số thực 32 bit và hình nới rộng, nên để lại khe thừa rải khắp tấm | Khe gần nhất của một mảnh có trung vị 1,11 đến 1,15 mm, trong khi đề chỉ cần 1 mm (đã kiểm tra trên máy) |
| Mật độ cần để đạt trần diện tích có trung vị 0,978 | Trần diện tích bỏ qua khe 1 mm, nên không file nào đạt được nó. Đội dựng thêm trần có tính khe (mục B3.8) |


## B2. Ý tưởng khoa học, tính cấp thiết và tính mới

> Mục này: vì sao bài toán đáng làm, ý tưởng cốt lõi của HPFN, kiến trúc, sáu bước của engine, và chỗ HPFN khác các cách thường gặp.

### B2.1 Tính cấp thiết

Vải nằm giữa các mảnh là vải bỏ đi. Thêm được một bộ trên cùng tấm vải là bớt tiền vải cho mỗi sản phẩm. Một sơ đồ cắt được trải cho nhiều lớp vải, nên lợi ích này nhân lên theo sản lượng. Các nguồn của người làm nghề ước tiền vải chiếm khoảng 40 % đến 70 % giá thành một sản phẩm may (located, Phụ lục C2).

Bảng 5 quy số bộ mỗi tấm ra số tấm, mét vải và tiền vải cho bốn cỡ đơn hàng của set_000000. Số bộ mỗi tấm lấy từ các lần chạy trên laptop ngày 2026-12-18 (đã kiểm tra trên máy). Số tấm bằng số bộ của đơn chia cho số bộ mỗi tấm, làm tròn lên. Tiền vải dùng giá vải kaki 62 000 đồng mỗi mét (Bảng 31).

**Bảng 5. Đơn hàng trên set_000000: số tấm 6 m và tiền vải theo từng cách xếp.**

| Đơn hàng | Xếp kệ, 25 bộ mỗi tấm | sparrow xếp cả tấm, 29 bộ mỗi tấm | HPFN, 31 bộ mỗi tấm | HPFN bớt được so với sparrow |
|---|---|---|---|---|
| 120 bộ | 5 tấm, 30 m | 5 tấm, 30 m | 4 tấm, 24 m | 6 m, 372 000 đồng |
| 121 bộ | 5 tấm, 30 m | 5 tấm, 30 m | 4 tấm, 24 m | 6 m, 372 000 đồng |
| 1 000 bộ | 40 tấm, 240 m | 35 tấm, 210 m | 33 tấm, 198 m | 12 m, 744 000 đồng |
| 10 000 bộ | 400 tấm, 2 400 m | 345 tấm, 2 070 m | 323 tấm, 1 938 m | 132 m, khoảng 8,2 triệu đồng |

Bước nén là bước đưa set_000000 từ 30 lên 31 bộ mỗi tấm. Với đơn 121 bộ, bước nén một mình bớt 1 tấm: 30 bộ mỗi tấm cần 5 tấm, 31 bộ mỗi tấm chỉ cần 4 tấm. Với đơn 120 bộ, cả hai đều cần 4 tấm, nên bước nén không bớt được gì. Số mét đổi theo cỡ rập thật và giá vải thật của xưởng; màn hình "Đơn hàng và tiền vải" của website làm đúng phép tính này cho bộ rập và giá của người dùng (mục B3.9).

### B2.2 Ý tưởng: cấu trúc trước, sức máy sau

Mỗi đặc điểm của đề ở mục B1.1 dẫn tới một quyết định thiết kế:

| Đặc điểm của đề | Quyết định của HPFN | Bước trong engine |
|---|---|---|
| N bộ giống hệt nhau, nên sơ đồ tốt gần tuần hoàn | Không tìm kiếm trên cả tấm. Dồn sức máy vào một khối lặp vài chục mảnh | Giải viên gạch, nhân đôi |
| WA chỉ đổi khi thêm trọn một bộ | Tối ưu số bộ nguyên, không tối ưu mật độ | Quy hoạch động lát; nén chỉ chạy khi còn thiếu dưới 2 % chiều dài |
| Khe 1 mm là ràng buộc cứng | Tính khoảng cách chính xác trên đường biên gốc bằng số thực 64 bit | Bước lặp, nén tập thể, bộ kiểm |

Tên HPFN (Hybrid Periodic-to-Free) mô tả đúng trình tự đó. Engine bắt đầu bằng cấu trúc tuần hoàn để có nhanh một sơ đồ tốt. Sau đó nó thả tự do mọi mảnh trong bước nén để lấy lại phần vải mà cấu trúc tuần hoàn bỏ sót.

### B2.3 Kiến trúc hệ thống

![Hình 2. Kiến trúc HPFN: lối vào, sáu bước của engine trên trục thời gian 110 s, thư viện nền](assets-2026-12-18/architecture.svg)

Hệ thống có ba lớp. Lớp ngoài là hai lối vào: website cho người dùng và dòng lệnh cho bộ đo. Lớp giữa là engine, một thư viện Rust chạy sáu bước trong hạn 110 s. Lớp dưới là thư viện nền và phần hình học 64 bit do đội viết.

Ba cơ chế chạy xuyên suốt sáu bước:

- **Kho sơ đồ tốt nhất.** Mỗi bước nộp sơ đồ của mình vào kho. Kho chỉ nhận sơ đồ có nhiều bộ hơn và đã qua bộ kiểm, nên số bộ không bao giờ giảm.
- **Đồng hồ canh.** Một luồng riêng đếm tới 110 s. Hết giờ thì mọi bước dừng và engine ghi sơ đồ đang nằm trong kho.
- **Chia luồng theo máy.** Engine đọc số luồng lúc chạy và chia thành các nhóm 2 luồng; mỗi nhóm giải một bài toán con. Laptop 16 luồng có 7 nhóm.

```mermaid
flowchart LR
  A[File JSON] --> B[Xếp kệ]
  B --> C[Giải viên gạch]
  C --> D[Nhân đôi]
  D --> E[Bước lặp và lát]
  E --> F[Nén tập thể]
  F --> G[Bộ kiểm 64 bit]
  G --> H[Sơ đồ JSON]
  H --> I[Website và tiền vải]
```

**Bảng 6. Thành phần mã nguồn của sản phẩm (đã kiểm tra trên máy, đếm số dòng ngày 2026-12-19).**

| Thành phần | Tệp | Số dòng | Vai trò |
|---|---|---|---|
| Điều phối sáu bước | `src/solve.rs` | 5964 | Nhóm luồng, quỹ thời gian, kho sơ đồ, nhân đôi, gọi bước nén |
| Cầu nối tới sparrow | `src/engine.rs` | 1236 | Chuyển hình 64 bit sang sparrow, nhận lại sơ đồ, dừng mềm khi hết giờ |
| Nén tập thể | `src/squeeze.rs` | 982 | Chiếu ràng buộc khe 1 mm cho mọi mảnh cùng lúc |
| Bước lặp và lát | `src/pitch.rs` | 523 | Bước lặp chính xác, quy hoạch động chọn dãy viên gạch |
| Bộ kiểm và sửa | `src/validate.rs` | 404 | Kiểm output, bỏ bộ vi phạm khi có xung đột |
| Hình học 64 bit, xếp kệ, đọc ghi | `src/geom.rs`, `src/shelf.rs`, `src/io.rs`, `src/types.rs` | 476 | Khoảng cách đa giác; sơ đồ an toàn; định dạng JSON của đề |
| Lưới theo loại mảnh | `src/lattice.rs` | 1319 | Thí nghiệm, không nằm trong cấu hình thi (Phụ lục B6) |
| Dòng lệnh và bộ đo | `src/bin/hpfn.rs` | 906 | Các lệnh solve, bench, validate, squeeze, strip, svg |
| Server | `src/bin/hpfn-server.rs` | 474 | Nhận file, chế độ nhanh và thi, danh sách 1000 file, báo tiến độ |
| Website | `dashboard/src/` | 1067 (16 tệp, không tính CSS) và service worker 55 dòng, thêm 625 dòng kiểm thử | Bốn màn hình React, ứng dụng web cài được (PWA), build ra thư mục `web/` |

Bộ kiểm thử Rust có 263 bài, tất cả đạt, 1 bài chạy lâu được tắt mặc định (đã kiểm tra trên máy, 2026-12-19). Website có 111 bài kiểm thử, tất cả đạt (đã kiểm tra trên máy). Các bài này kiểm thanh tiến độ, phần tính tiền, chọn khổ theo số tiền làm tròn đến đồng, diện tích bộ và hàng đợi job. Chúng còn kiểm cách thử lại khi mất kết nối, các con số của màn hình "Kết quả đo" và bộ nhớ đệm của service worker.

### B2.4 Sáu bước của engine

**Bước 1. Xếp kệ (vài mili giây).**

- Vào: file JSON của đề. Ra: một sơ đồ hợp lệ.
- Kỹ thuật: bọc mỗi mảnh trong một hình chữ nhật, rồi xếp các chữ nhật thành cột.
- Vai trò: sơ đồ an toàn. Dù các bước sau gặp sự cố gì, engine vẫn có output hợp lệ để ghi.
- Trên 1000 file train, bước xếp kệ của cấu hình thi cho 15 051 bộ, bằng 66,87 % trần diện tích (đã kiểm tra trên máy).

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
- Vì sao: hai viên gạch đặt cạnh nhau có một mép nối chưa được tối ưu. Nhân đôi cho các mảnh ở mép nối đan vào nhau. Ở set_000700, viên 4 bộ sau nhân đôi dài 819,4 mm, ngắn hơn hai viên 2 bộ đặt cạnh nhau (822,3 mm).

**Bước 4. Bước lặp và lát (dưới 1 s).**

- Vào: mọi viên gạch đã có và bản xoay 180° của từng viên. Ở set_000000 là 12 biến thể. Ra: dãy viên gạch có nhiều bộ nhất trong 6000 mm.
- Bước lặp p(u, v) là khoảng dịch ngang nhỏ nhất để đặt biến thể v ngay sau biến thể u mà mọi cặp mảnh của hai viên vẫn cách nhau từ 1 mm. Engine tìm nó bằng loại trừ khoảng: một cặp mảnh cách nhau r < 1 mm loại mọi độ dịch trong bán kính 1 − r quanh điểm thử. Phép tìm dừng khi khoảng còn lại hẹp hơn 0,01 mm, nên bước lặp được làm tròn lên tối đa 0,01 mm.
- Cách tìm này không giả định "dịch xa hơn thì chắc chắn hợp lệ". Với mảnh lõm, hai viên gạch có thể cài răng cưa vào nhau ở một độ dịch nhỏ.
- Quy hoạch động: mỗi trạng thái (n, v) là dãy có n bộ, kết thúc bằng biến thể v. Trạng thái giữ hai số: mép trái của viên cuối, và vạch "clear" là mép phải xa nhất cộng khe 1 mm của mọi viên đứng trước viên cuối. Khi nối thêm v sau u, mép trái mới là mép trái cũ cộng p(u, v), với điều kiện không nhỏ hơn vạch "clear". Như vậy chỉ hai viên kề nhau được cài răng cưa; mọi viên cũ hơn phải nằm hẳn bên trái.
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
| Khối lặp có cố định không | Xếp một khối rồi sao chép nguyên | Nhân đôi nén lại mép nối; quy hoạch động trộn nhiều cỡ viên và bản xoay 180° | set_000700: lặp riêng từng cỡ viên cho 24 đến 28 bộ; trộn bằng quy hoạch động cho 29 bộ |
| Tối ưu đại lượng nào | Chiều dài dải hoặc mật độ | Số bộ nguyên; bước nén nhắm đúng "vừa thêm một bộ" | 160 file: +39 bộ, 0 file giảm |
| Giữ khe 1 mm bằng cách nào | Nới rộng mỗi mảnh rồi cho chạm nhau, số thực 32 bit | Khoảng cách chính xác trên đường biên gốc, 64 bit, khe đích 1,002 mm | Khe trung vị 1,11 đến 1,15 mm trước nén; khe nhỏ nhất 1,0019 mm sau nén |
| Khi hết giờ hoặc có lỗi | Có thể không có output, hoặc output chứa bộ lỗi | Sơ đồ an toàn sau vài mili giây, đồng hồ canh 110 s, bộ kiểm bỏ bộ vi phạm | 1000 file với cấu hình thi, 0 output lỗi, chậm nhất 91,3 s |
| Biết còn cách tối ưu bao xa | Chia diện tích tấm cho diện tích bộ | Thêm trần có tính khe 1 mm | Trần hạ 1 bộ ở 249 trên 1000 file |
| AI nằm ở đâu | Mô hình đặt mảnh hoặc chọn bộ tham số | AI chỉ chia thời gian (hướng phát triển C7); hình học vẫn là tính toán chính xác | 160 file: thiếu dưới 70 mm thì nén được 30 trên 31 file; thiếu trên 90 mm thì kẹt 16 trên 18 file |

### B2.7 Tính mới

**Bảng 8. Năm điểm mới, mỗi điểm có số đo.**

| Điểm mới | Nội dung | Số đo (đã kiểm tra trên máy) |
|---|---|---|
| Nhân đôi viên gạch và lát trộn cỡ | Viên gạch không bị cố định sau khi giải; mép nối được nén lại; quy hoạch động trộn các cỡ viên | set_000700: viên 4 bộ 819,4 mm so với 822,3 mm của hai viên 2 bộ; lát trộn cỡ cho 29 bộ so với tối đa 28 bộ khi lặp một cỡ |
| Nén tập thể chính xác | Mọi mảnh cùng dịch và xoay trong số thực 64 bit, nhắm đúng mục tiêu "vừa thêm một bộ" | 160 file: +39 bộ, 0 file giảm |
| Chia thời gian theo số đo | Đội ghi thời điểm engine đạt từng mức số bộ, rồi chia lại 2 phút theo log | Thời gian trung bình trên 25 file giảm từ 93,0 s xuống 61,5 s mà số bộ tăng từ 444 lên 448 |
| Bộ kiểm 64 bit độc lập | Kiểm đúng chuỗi JSON sắp ghi; khi có xung đột thì bỏ bộ vi phạm, không bỏ cả file | 0 output lỗi trên mọi lượt đo |
| Trần có tính khe | Mỗi mảnh chiếm thêm một viền 0,5 mm; đội chặn dưới diện tích viền bằng bất đẳng thức Brunn-Minkowski [9] | Hạ trần 1 bộ ở 249 trên 1000 file |

Hướng mới tiếp theo là đưa AI vào đúng một chỗ: quyết định cách tiêu 2 phút cho từng file. Phần hình học và bộ kiểm vẫn là tính toán chính xác. Vì mô hình chỉ chia thời gian, nó đoán sai thì engine chậm hơn chứ không ghi ra sơ đồ lỗi và không mất bộ đã có (hướng phát triển C7).

## B3. Kết quả nghiên cứu sơ khởi

> Mục này: mọi số đo của đội, từ một file demo tới 1000 file, kèm độ ổn định giữa các lần chạy và website. Số liệu từng file nằm ở Phụ lục A.

### B3.1 Máy đo và cách chạy

**Bảng 9. Hai máy đo (đã kiểm tra trên máy; cấu hình đầy đủ ở Phụ lục D).**

| Mục | Laptop | Máy hỗ trợ |
|---|---|---|
| Vai trò | Chạy web lúc chấm; đo 10, 25 và 160 file | Chỉ chạy bộ test lớn: 1000 file |
| CPU | AMD Ryzen 7 7840H, 8 nhân 16 luồng, xung cơ bản 3,8 GHz, L3 16 MB | Intel Core i9-12900K, 16 nhân 24 luồng |
| RAM | 16 GB DDR5-5600, hai thanh 8 GB (15,2 GB dùng được) | 64 GB |
| Hệ điều hành | Windows 11 Pro, bản dựng 26300 | Windows |
| Số luồng engine dùng | 16 | 16, để giống laptop |
| GPU | Có RTX 4060 Laptop nhưng engine không dùng | Không dùng |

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

**So với hai mốc trên cùng file.** Xếp kệ đạt 21 bộ, sparrow xếp cả tấm trong 100 s đạt 27 bộ, HPFN đạt 30 bộ. Xếp kệ để trống các hốc. sparrow lồng được mảnh nhưng chưa kịp sắp gọn trong 100 s. HPFN có các cột mảnh lặp đều theo chu kỳ của viên gạch.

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
| Tổng vải thừa | 33,05 m² | 20,00 m² | 14,61 m² | 14,87 m² |
| Tỉ lệ dùng vải | 63,3 % | 77,8 % | 83,8 % | 83,5 % |
| Thời gian mỗi file | dưới 0,1 s | trung bình 98,7 s | trung bình 60,3 s, trung vị 57,0 s, chậm nhất 77,0 s | trung bình 59,1 s, trung vị 57,7 s, chậm nhất 72,0 s |
| File bước nén thêm được 1 bộ | không áp dụng | không áp dụng | 3 file: 023, 029, 700 | 2 file: 023, 029 |
| Output lỗi | 0 | 0 | 0 | 0 |

![Hình 9. Mười file đội chọn: số bộ của xếp kệ, sparrow xếp cả tấm và HPFN; vạch đỏ là trần diện tích của từng file](assets-2026-12-18/chart-pick10.svg)

- So từng file với sparrow xếp cả tấm, mỗi lần chạy của HPFN đều thắng 9 file, hòa 1 (set_000238) và không thua file nào. HPFN dùng ít hơn sparrow khoảng 39 s mỗi file.
- File chậm nhất là set_000238 (77,0 s), vì bước nén thử rồi kẹt và dùng hết quỹ 30 s. Mọi file đều xong trước hạn 110 s.
- Vải thừa của từng file nằm ở Phụ lục A2.

### B3.4 25 file mẫu: HPFN so với ba cách xếp đơn giản

Cả bốn cách chạy trên cùng 25 file, trên laptop (đã kiểm tra trên máy). Bảng từng file với số bộ, thời gian và vải thừa của HPFN và sparrow nằm ở Phụ lục A1.

**Bảng 13. 25 file mẫu, trần diện tích 526 bộ.**

| Cách xếp | Số bộ | Tỉ lệ so với trần | Tổng vải thừa | Thời gian mỗi file |
|---|---|---|---|---|
| Xếp kệ | 351 | 66,7 % | 80,97 m² | dưới 0,1 s |
| Xếp một bộ rồi lặp lại | 418 | 79,5 % | không tính | tính từ viên 1 bộ, không chạy riêng |
| sparrow xếp cả tấm | 420 | 79,8 % | 50,32 m² | trung bình 98,6 s |
| HPFN | 448 | 85,2 % | 40,03 m² | trung bình 61,5 s, trung vị 60,1 s, 95 % số file xong trong 79,0 s, chậm nhất 91,2 s |

![Hình 10. 25 file mẫu: số bộ của HPFN và ba cách xếp đơn giản](assets-2026-12-18/chart-compare25.svg)

- So từng file với sparrow xếp cả tấm: HPFN thắng 19 file, hòa 6, không thua file nào. HPFN hơn sparrow từ 1 đến 4 bộ ở các file thắng; nhiều nhất ở set_000240 (+4). So với xếp kệ: thắng cả 25 file.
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

### B3.6 1000 file train, cấu hình thi

Máy hỗ trợ i9-12900K chạy 1000 file train với 16 luồng từ 2026-12-18 15:10 đến 2026-12-19 07:58 (đã kiểm tra trên máy). Đội dùng cấu hình thi `--deadline 110 --double 2 --race-secs 0 --cell-budget 35 --squeeze-secs 30`.

**Bảng 17. Hai lượt chạy trên 1000 file train (đã kiểm tra trên máy).**

| Đại lượng | Bước nén tắt (2026-12-17) | Cấu hình thi (2026-12-18 đến 2026-12-19) |
|---|---|---|
| Trần diện tích | 22 508 bộ | 22 508 bộ |
| Số bộ sau bước xếp kệ | 15 051 (66,87 %) | 15 051 (66,87 %) |
| Số bộ trước bước nén | 18 986 (84,35 %) | 19 062 (84,69 %) |
| Số bộ cuối | 18 986 (84,35 %) | 19 288 (85,69 %) |
| Tổng vải thừa | 1 633,46 m² | 1 512,40 m² |
| Tỉ lệ dùng vải | 81,85 % | 83,20 % |
| Output lỗi | 0 | 0 |
| Thời gian trung bình mỗi file | 58,1 s | 60,4 s |
| Thời gian trung vị | 57,9 s | 57,2 s |
| Thời gian mỗi file ở mốc 95 % | 63,5 s | 86,0 s |
| File chậm nhất | 71,6 s | 91,3 s |
| File vượt 110 s | 0 | 0 |

Trong cùng lượt chạy với cấu hình thi, bước nén thêm 226 bộ trên 226 file. Không file nào giảm số bộ. Đội tính thời gian từ khi lát xong đến khi nén thêm được một bộ. Làm tròn đến một chữ số thập phân, trung vị là 0,8 s, 90 % số lần thành công mất không quá 4,6 s và lần lâu nhất mất 17,3 s (đã kiểm tra trên máy).

So với lượt tắt bước nén ngày 2026-12-17, cấu hình thi cho thêm 302 bộ. Có 301 file tăng số bộ và 698 file giữ nguyên. Chỉ set_000001 giảm từ 24 xuống 23 bộ (đã kiểm tra trên máy).

**Bảng 18. 1000 file train với cấu hình thi theo cỡ trần diện tích (đã kiểm tra trên máy).**

| Trần diện tích mỗi file | Số file | Tổng trần | Xếp kệ | HPFN | HPFN so với trần | Thời gian trung bình | Chậm nhất |
|---|---|---|---|---|---|---|---|
| 6 đến 10 bộ | 60 | 534 | 348 | 448 | 83,9 % | 55,9 s | 74,5 s |
| 11 đến 20 bộ | 427 | 6 705 | 4 431 | 5 703 | 85,1 % | 58,6 s | 91,3 s |
| 21 đến 30 bộ | 292 | 7 270 | 4 860 | 6 226 | 85,6 % | 61,7 s | 89,9 s |
| 31 đến 44 bộ | 221 | 7 999 | 5 412 | 6 911 | 86,4 % | 63,5 s | 88,1 s |

Từ nhóm có trần thấp nhất đến nhóm có trần cao nhất, tỉ lệ số bộ so với trần tăng từ 83,9 % lên 86,4 %. Thời gian trung bình mỗi file tăng từ 55,9 s lên 63,5 s (đã kiểm tra trên máy).

Không file nào đạt trần diện tích. Có 60 file thiếu 1 bộ và 275 file thiếu 2 bộ. Tổng cộng 763 file thiếu từ 2 đến 4 bộ (đã kiểm tra trên máy). Phụ lục A3 ghi đủ các mức thiếu.

![Hình 12. 1000 file train với cấu hình thi, số bộ còn thiếu so với trần diện tích và thời gian mỗi file](assets-2026-12-19/chart-train1000.svg)

### B3.7 Độ ổn định giữa các lần chạy

Bước giải viên gạch dùng sparrow, có yếu tố ngẫu nhiên. Đội đo độ lệch giữa các lần chạy vì một sơ đồ báo giá phải cho cùng con số khi chạy lại.

**Bảng 19. Độ ổn định giữa các lần chạy (đã kiểm tra trên máy).**

| Phép đo | Kết quả |
|---|---|
| 10 file đội chọn, chạy cấu hình thi hai lần liền nhau | Cùng số bộ ở 9 trên 10 file; tổng 180 và 179 bộ |
| File lệch duy nhất | set_000700: 30 và 29 bộ. Lần 2 viên 2 bộ dài 413,3 mm thay vì 410,6 mm, nên dãy 30 bộ vượt tấm 2,20 %, quá ngưỡng 2 %, và engine không thử nén |
| Thời gian giữa hai lần chạy | trung bình 60,3 s và 59,1 s; chậm nhất 77,0 s và 72,0 s |
| 40 file mẫu, hai bản build liền nhau | Số bộ trước bước nén giống nhau ở cả 40 file |
| Output lỗi qua mọi lần chạy | 0 |

Cách giảm độ lệch đã cân nhắc: giải viên gạch 2 đến 3 lần với điểm xuất phát khác. Trên 25 file, cách đó chỉ thêm 1 đến 2 bộ, nằm trong mức chênh giữa hai lần chạy, nên đội chưa bật (Bảng 22).

### B3.8 Trần có tính khe 1 mm

Trần diện tích chỉ chia diện tích tấm cho diện tích một bộ, nên nó coi như các mảnh được chạm nhau. Đề bắt các mảnh cách nhau 1 mm. Vì vậy mỗi mảnh chiếm thêm một viền rộng 0,5 mm quanh nó, và viền của hai mảnh không được chồng lên nhau.

Bất đẳng thức Brunn-Minkowski [9] cho biết: với mọi hình có diện tích A, hình đó cộng viền 0,5 mm có diện tích ít nhất (√A + 0,5·√π)². Mọi viền đều nằm trong tấm vải nới ra 0,5 mm mỗi phía. Từ đó đội có trần có tính khe, đúng cho mọi hình dạng mảnh:

n_khe = ⌊(L·W + L + W + π/4) / Σ qᵢ·(√Aᵢ + 0,5·√π)²⌋, với Aᵢ và qᵢ là diện tích và số lượng của loại mảnh i trong một bộ.

**Bảng 20. Trần diện tích và trần có tính khe trên 1000 file train.**

| Đại lượng trên 1000 file train | Trần diện tích | Trần có tính khe |
|---|---|---|
| Tổng trần số bộ | 22 508 | 22 259 |
| Số file có trần thấp hơn trần diện tích | không áp dụng | 249 file, mỗi file thấp hơn 1 bộ |
| Cấu hình thi (19 288 bộ) so với trần | 85,69 % | 86,65 % |
| Bước nén tắt ngày 2026-12-17 (18 986 bộ) so với trần | 84,35 % | 85,30 % |
| Số file đạt trần trong từng lượt | 0 | 0 |

Đội tính bảng này ngày 2026-12-19 bằng `tools/gap_bound.py` trên đúng 1000 file train (đã kiểm tra trên máy). Trần này vẫn còn lỏng vì nó coi mỗi mảnh như một hình tròn. Việc siết thêm bằng chu vi thật của mảnh là hướng phát triển C8.


### B3.9 Website: bốn màn hình trên cùng một engine

Website chạy trên laptop của đội, không cần mạng. Server Rust vừa giải sơ đồ vừa phục vụ giao diện, nên người dùng chỉ mở trình duyệt. Website là ứng dụng web cài được (PWA): người dùng bấm nút cài trên trình duyệt để có biểu tượng trên máy tính hoặc điện thoại, và giao diện vẫn mở được khi server tắt. Trên điện thoại, 4 màn hình chuyển xuống thanh tab ở đáy, và nội dung tránh vùng tai thỏ, Dynamic Island và thanh vuốt của iPhone và Android. Giao diện dùng bộ thiết kế chung của đội: nền sáng và nền tối, font Be Vietnam Pro, số liệu canh cột bằng JetBrains Mono.

**Bảng 21. Bốn màn hình của website (đã chạy thử trên laptop với server thật, 2026-12-19).**

| Màn hình | Người dùng làm gì | Website trả về |
|---|---|---|
| Xếp sơ đồ | Tải file JSON hoặc chọn một trong 1000 file train; sửa khổ L và W nếu muốn; chọn chế độ nhanh 45 s hoặc chế độ thi 110 s | Bước đang chạy, đồng hồ, số bộ hiện tại; sơ đồ có thước mm; bảng kiểm tra (số bộ hợp lệ, bộ vi phạm, vải thừa, khe nhỏ nhất); tỉ lệ dùng vải; nút tải JSON |
| Kết quả đo | Xem lại các lượt đo của đội | Bảng tổng hợp 10, 25 và 1000 file; bảng từng file; phân bố số bộ còn thiếu so với trần |
| Đơn hàng và tiền vải | Nhập các dòng cỡ (tên cỡ, bộ rập, số bộ), chọn loại vải, sửa giá, nhập định mức hiện tại của xưởng nếu có | Số bộ mỗi tấm, số tấm, mét vải, tiền vải cho từng cỡ và cả đơn; phần bớt được so với định mức hiện tại |
| Thử khổ vải | Chọn bộ rập, nhập số bộ của đơn, nhập vài khổ vải với giá mỗi mét | Số bộ mỗi tấm, số tấm, mét vải và tiền vải của từng khổ; khổ rẻ nhất cho cả đơn được đánh dấu |

Số bộ dùng để tính tiền luôn là số bộ hợp lệ sau bộ kiểm, không phải số bộ tạm trong lúc chạy. Dòng nào chạy lỗi hoặc ra 0 bộ thì được báo lỗi riêng và không được cộng vào tổng.

Đội chạy thử website bằng trình duyệt Edge trên laptop, với server thật và bản build có tập lệnh AVX2 (đã kiểm tra trên máy, 2026-12-19). Bảng 21b ghi kết quả của từng màn hình; các ảnh dưới đây chụp từ chính lần chạy đó.

**Bảng 21b. Kết quả chạy thử website.**

| Màn hình | Thao tác | Kết quả |
|---|---|---|
| Xếp sơ đồ | Chọn set_000700 trong danh sách 1000 file, chế độ nhanh | 29 bộ trong 23 đến 24 s, 0 bộ lỗi, khe nhỏ nhất 1,0020 mm, tỉ lệ dùng vải 82,91 %; bốn lần chạy một mình đều cho 29 bộ; khi chạy cùng lúc với job khác, mỗi job được ít luồng hơn và có lần chỉ ra 28 bộ |
| Kết quả đo | Đối chiếu dữ liệu màn hình với các tệp CSV | 180, 448 và 19 288 bộ. Vải thừa lần lượt là 14,61, 40,03 và 1 512,40 m² (đã kiểm tra trên máy) |
| Đơn hàng và tiền vải | Cỡ M (set_000700) và cỡ L (set_000000), mỗi cỡ 240 bộ, vải kaki 83/17 giá 62 000 đồng mỗi mét, định mức hiện tại lấy bằng số bộ của cách xếp kệ (21 và 25 bộ mỗi tấm) | 17 tấm, 102 m, 6 324 000 đồng; bớt 5 tấm, 30 m và 1 860 000 đồng so với định mức hiện tại |
| Thử khổ vải | set_000700, đơn 120 bộ, ba khổ 1450, 1500 và 1600 mm với giá 58 000, 62 000 và 66 000 đồng mỗi mét | 28, 28 và 30 bộ mỗi tấm; khổ 1600 mm rẻ nhất cho cả đơn, 24 m và 1 584 000 đồng, dù giá mỗi mét cao nhất |
| Cả bốn màn hình | Bề rộng 390 px và 1440 px, nền sáng và nền tối | Không có cuộn ngang ở cấp trang; bảng rộng cuộn trong khung riêng |
| Tấm vuông | set_000700, sửa kích thước thành 1500 × 1500 mm | 7 bộ, 0 bộ lỗi; thước đo dài đúng bằng hình tấm vải |
| Kiểm đầu-cuối | `demo.cmd -Smoke`: mở server, gọi 17 bước kiểm (thêm manifest, biểu tượng và service worker), xếp thật set_000700, tắt server | 17/17 đạt; 29 bộ trong 23,5 s, 0 bộ lỗi, khe nhỏ nhất 1,0020 mm; cổng được trả lại sau khi xong |
| Bật và tắt bằng một lần bấm | Bấm đúp `run.bat`, sau đó bấm đúp `stop.bat` | Cửa sổ của `run.bat` tự đóng sau 5 s, server vẫn chạy ẩn và trả lời `ok`; `stop.bat` tắt đúng tiến trình đó và trả lại cổng 8080 |
| Cài như ứng dụng (PWA) | Mở website trên Edge, đọc kết quả kiểm cài đặt của trình duyệt, rồi tắt server và mở lại | 0 lỗi cài đặt; khi server tắt, giao diện vẫn mở từ bộ nhớ đệm và nhắc người dùng bấm `run.bat`; 390 px và 1440 px không có cuộn ngang |
| Mọi cỡ màn hình | Mở 4 màn hình ở 14 độ rộng từ 320 px đến 1920 px, nền sáng và nền tối, giả lập màn hình cảm ứng | 112 lượt xem, 0 lỗi: không cuộn ngang, không chữ bị cắt, thanh tab nằm ở đáy chỉ từ 640 px trở xuống, ô nhập 16 px và nút cao ít nhất 44 px trên màn hình cảm ứng |
| Tiến độ khi đang xếp | Chạy job thật set_000700.json ở chế độ nhanh, xem ở 320, 390, 768 và 1440 px, nền sáng và nền tối | Thanh tiến độ theo thời gian còn lại; hình tấm vải hiện 34 ô, các bộ tìm được rơi vào lần lượt (21 bộ sau vài giây, 29 bộ khi xong trong khoảng 26 s); 0 cuộn ngang; khi máy bật chế độ giảm chuyển động, hình hiện ngay không có hiệu ứng |
| Đường dẫn công khai | Bấm đúp `public.bat`, kiểm `/healthz` qua đường dẫn từ bên ngoài, rồi bấm `stop.bat` | Có đường dẫn HTTPS của Cloudflare sau 35 s; ba máy chủ DNS công khai đều nhận tên miền; `/healthz` qua Cloudflare trả `ok`; `stop.bat` tắt cả đường dẫn lẫn server |

Chế độ nhanh có thể kém chế độ thi 1 bộ mỗi tấm. Ví dụ, set_000000 cho 30 hoặc 31 bộ ở chế độ nhanh qua ba lần chạy, và 31 bộ ở chế độ thi. Vì vậy website dùng chế độ nhanh để báo giá, và chế độ thi khi cần sơ đồ để cắt.

**Triển khai cho giám khảo.** Server luôn chạy trên laptop của đội, nên mọi lượt xếp có đủ 16 luồng và cho đúng số đã đo. Đội chỉ đưa một đường dẫn HTTPS ra ngoài để giám khảo mở và cài ứng dụng trên điện thoại. Bảng 21c ghi ba tệp bấm đúp và hai đường dẫn công khai.

**Bảng 21c. Cách bật, tắt và chia sẻ website.**

| Tệp hoặc dịch vụ | Vai trò | Ghi chú |
|---|---|---|
| `run.bat` | Bật server chạy ẩn trên laptop và mở trình duyệt | Bấm lần nữa khi server đang chạy thì chỉ mở lại trình duyệt |
| `stop.bat` | Tắt server và đường dẫn công khai | Chỉ tắt đúng tiến trình do `run.bat` hoặc `public.bat` mở |
| `public.bat` | Bật server, mở đường dẫn công khai, chép đường dẫn vào clipboard | Thử Cloudflare trước, lỗi thì tự chuyển sang Tailscale |
| Cloudflare Tunnel (đường chính) | Đường dẫn `https://….trycloudflare.com`, miễn phí, không cần tài khoản | Mỗi lần bật có đường dẫn mới; nên bật trước giờ trình bày vài phút để DNS kịp nhận tên miền |
| Tailscale Funnel (dự phòng) | Đường dẫn `https://<tên máy>.<tên mạng>.ts.net`, miễn phí, cố định | Cần cài Tailscale và đăng nhập một lần trên laptop |

Cả hai cách đều có HTTPS, nên trình duyệt trên điện thoại cho cài website như ứng dụng. Trang web hỏi tiến độ job theo chu kỳ thay vì giữ một kết nối dài, nên giới hạn thời gian chờ của proxy (125 s với Cloudflare) không cắt ngang job 110 s.

![Hình 13. Màn hình xếp sơ đồ: set_000700, chế độ nhanh, 29 bộ, kèm bảng kiểm tra](assets-2026-12-19/web-solve.png)

![Hình 14. Màn hình đơn hàng và tiền vải: hai cỡ, so với định mức hiện tại](assets-2026-12-19/web-order.png)

![Hình 15. Màn hình thử khổ vải, nền tối: khổ 1600 mm rẻ nhất cho cả đơn](assets-2026-12-19/web-whatif-dark.png)

![Hình 16. Màn hình kết quả đo: bảng tổng hợp, phân bố 1000 file, bảng từng file](assets-2026-12-19/web-results.png)

![Hình 17. Màn hình xếp sơ đồ trên điện thoại, bề rộng 390 px, nền tối](assets-2026-12-19/web-solve-390-dark.png)

### B3.10 Những ý đã đo nhưng không giúp

**Bảng 22. Bảy ý đội đã đo và đã loại.**

| Ý | Kết quả đo | Lý do (tôi đoán) |
|---|---|---|
| Cho sparrow xếp lại cả tấm với thêm 1 bộ sau khi lát | 0 file thêm bộ trên 50 file | 110 s không đủ để sparrow xếp vài trăm mảnh |
| Giải mỗi viên gạch 2 đến 3 lần với điểm xuất phát khác | +1 đến +2 bộ trên 25 file, trong mức chênh giữa hai lần chạy | Viên gạch đã gần tốt nhất |
| Nén lâu hơn: 90 s thay vì 30 s | Các file kẹt vẫn kẹt, thiếu 8 đến 16 mm | Chỗ kẹt là giới hạn mật độ thật |
| Nới ngưỡng thử nén từ 2 % lên 3 % | 0 file thắng trên 25 file | Thiếu trên 2 % thì khe thừa không đủ bù |
| Nhấc mảnh nhỏ ra, nén mảnh lớn, rồi đặt lại mảnh nhỏ | 0 file thắng trên 15 file kẹt | 30 đến 80 % mảnh nhỏ không còn chỗ vừa |
| Dời mảnh bị kẹt sang hốc trống khác | 0 file thắng trên 17 file kẹt | Hiếm khi còn hốc trống đủ lớn |
| Đổi sang dãy viên gạch khác cho thêm 1 bộ | Chỗ kẹt lệch 0 đến 3 mm, 0 file thắng | Các dãy có mật độ gần như nhau |

Đội giữ bảng này vì nó cho biết đâu là giới hạn thật của cách làm. Phần còn thiếu so với trần nằm bên trong viên gạch, không nằm ở cuối tấm (Phụ lục B6).

## B4. Tài liệu tham khảo

> Mục này: các bài báo, mã nguồn và tài liệu đề mà đội dựa vào. Nguồn ngành may nằm ở Phụ lục C và mục Nguồn.

1. Bennell, J. A. và Oliveira, J. F. (2008). The geometry of nesting problems: A tutorial. European Journal of Operational Research, 184(2), 397-415. DOI 10.1016/j.ejor.2006.11.038.
2. Leao, A. A. S., Toledo, F. M. B., Oliveira, J. F., Carravilla, M. A. và Alvarez-Valdés, R. (2020). Irregular packing problems: A review of mathematical models. European Journal of Operational Research, 282(3), 803-822. DOI 10.1016/j.ejor.2019.04.045.
3. Imamichi, T., Yagiura, M. và Nagamochi, H. (2009). An iterated local search algorithm based on nonlinear programming for the irregular strip packing problem. Discrete Optimization, 6(4), 345-361. DOI 10.1016/j.disopt.2009.04.002.
4. Gardeyn, J., Vanden Berghe, G. và Wauters, T. (2025). An open-source heuristic to reboot 2D nesting research. arXiv:2509.13329. Mã nguồn: github.com/JeroenGar/sparrow và github.com/JeroenGar/jagua-rs.
5. Costa, M. T., Gomes, A. M. và Oliveira, J. F. (2009). Heuristic approaches to large-scale periodic packing of irregular shapes on a rectangular sheet. European Journal of Operational Research, 192(1), 29-40. DOI 10.1016/j.ejor.2007.09.012.
6. Müller, M., Heidelberger, B., Hennix, M. và Ratcliff, J. (2007). Position based dynamics. Journal of Visual Communication and Image Representation. DOI 10.1016/j.jvcir.2007.01.005.
7. Nguyễn Thị Lệ (2019). Ảnh hưởng của thông số sơ đồ giác tới định mức vải áo T-shirt trong may công nghiệp. Tạp chí Khoa học và Công nghệ, Trường Đại học Công nghiệp Hà Nội, số 50.
8. Ban tổ chức IT Hackathon 2026 (2026). Đề thi vòng loại, thể lệ và bộ 1000 file train tại github.com/miqua2308/ITHackathon.
9. Gardner, R. J. (2002). The Brunn-Minkowski inequality. Bulletin of the American Mathematical Society, 39(3), 355-405. DOI 10.1090/S0273-0979-02-00941-2.

## B5. Kế hoạch và phương pháp nghiên cứu

> Mục này: mục tiêu đo được, tám nội dung nghiên cứu với phương pháp của từng nội dung, và các rủi ro đã chuẩn bị.

### B5.1 Mục tiêu

Mục tiêu khoa học là xếp được nhiều bộ hợp lệ nhất trên tấm vải cố định trong 2 phút, và không bao giờ ghi ra bộ lỗi. Trong một file, thêm một bộ là giảm WA một lượng A_bộ, nên mục tiêu này chính là giảm tổng WA mà BTC dùng để xếp hạng. Mục tiêu ứng dụng là đưa cùng engine đó tới xưởng may dưới dạng mét vải và tiền vải.

**Bảng 23. Chỉ tiêu của đề tài trên 1000 file train (đã kiểm tra trên máy).**

| Chỉ tiêu | Bước nén tắt (2026-12-17) | Cấu hình thi (2026-12-18/19) | Mục tiêu đã đặt | Đạt |
|---|---|---|---|---|
| Số bộ so với trần diện tích | 84,35 % | 85,69 % | từ 85,3 % | Đạt |
| Tổng vải thừa | 1 633,46 m² | 1 512,40 m² | dưới 1560 m² | Đạt |
| Output lỗi | 0 | 0 | 0 | Đạt |
| File chậm nhất | 71,6 s | 91,3 s | dưới 110 s | Đạt |
| Thời gian trung bình | 58,1 s | 60,4 s | dưới 65 s | Đạt |

Đội đo riêng độ lệch giữa hai lần chạy trên 10 file. Chỉ 1 file lệch 1 bộ, đạt mục tiêu không quá 1 bộ ở mọi file trong nhóm này (đã kiểm tra trên máy). Đội chỉ dùng thời gian để so khi tổng WA của hai cách bằng nhau, đúng như cách chấm.

### B5.2 Nội dung

**Nội dung 1: mô hình bài toán và bộ kiểm (đã có).**

- Mục tiêu: output nào ghi ra cũng hợp lệ theo đúng cách chấm của đề.
- Phương pháp: bộ kiểm đọc lại chính chuỗi JSON sắp ghi. Nó đếm đủ loại và số lượng mảnh của từng bộ. Nó kiểm mỗi mảnh là mảnh gốc sau đúng một phép xoay và một phép dời, sai lệch tối đa 1e-7 mm. Nó kiểm mọi đỉnh nằm trong tấm và mọi cặp mảnh cách nhau từ 1 + 1e-5 mm.
- Lý do chọn: bộ giải bên dưới dùng số thực 32 bit. Một bộ kiểm 64 bit độc lập là cửa cuối, và nó bỏ bộ vi phạm thay vì bỏ cả file.

**Nội dung 2: viên gạch, nhân đôi và lát (đã có).**

- Mục tiêu: thu bài toán cả tấm về bài toán vài chục mảnh mà sparrow giải tốt trong 35 s.
- Phương pháp: engine giải song song 4 viên gạch 1 đến 4 bộ. Nó nhân đôi viên ngắn nhất tính theo mỗi bộ, 2 lần, mỗi lần 10 s. Nó đo bước lặp của từng viên và bản xoay 180° của viên đó. Quy hoạch động chọn dãy viên gạch nhiều bộ nhất trong 6000 mm.
- Lý do chọn: trên 25 file, cách này thắng sparrow xếp cả tấm ở 19 file, hòa 6, không thua file nào (đã kiểm tra trên máy).

**Nội dung 3: nén tập thể (đã có).**

- Mục tiêu: đặt thêm đúng một bộ khi dãy viên gạch có thêm 1 bộ chỉ dài hơn tấm tối đa 2 %.
- Phương pháp: mỗi mảnh là một vật rắn có vị trí và góc xoay. Engine đẩy mép phải vào từng bước, rồi quét lặp qua các cặp mảnh gần nhau và sửa vị trí để khe đạt 1,002 mm, theo kiểu chiếu ràng buộc trên vị trí [6]. Khoảng cách tính chính xác giữa đỉnh và cạnh bằng số thực 64 bit. Sáu nhánh chạy song song; nhánh đầu tiên tới 6000 mm và qua bộ kiểm được nhận.
- Lý do chọn: nó nhắm đúng điều đề chấm, tức số bộ nguyên. Nó cũng an toàn: không tới đích thì kết quả cũ được giữ.

**Nội dung 4: chia thời gian và song song (đã có).**

- Mục tiêu: dùng 2 phút cho đúng chỗ trên máy chấm.
- Phương pháp: engine đọc số luồng lúc chạy và chia các viên gạch vào các nhóm 2 luồng. Cấu hình thi dùng viên gạch 35 s, nén tối đa 30 s, hạn dừng 110 s tính từ lúc nhận file. Trên máy không có AVX2, cùng mã nguồn được build không có AVX2 và tăng viên gạch lên 70 s; bản này đạt 896 bộ trên 50 file mẫu (đã kiểm tra trên máy).
- Lý do chọn: đội chỉ giữ một cấu hình thi, chọn bằng số đo. Bản dự phòng dùng cùng mã nguồn và chỉ dùng khi máy chấm thiếu tập lệnh.

**Nội dung 5: website và bộ đo (đã có).**

- Mục tiêu: người dùng chạy được engine qua trình duyệt, và mọi con số trong hồ sơ đều tái lập được.
- Phương pháp: server Rust nhận file, trả mã job ngay, trình duyệt hỏi tiến độ mỗi 0,5 s rồi vẽ sơ đồ và bảng kiểm tra. Bộ đo chạy cả thư mục file, ghi CSV từng file gồm số bộ ở từng bước và thời điểm đạt, và chạy tiếp được khi bị ngắt. Màn hình "Kết quả đo" đọc đúng các CSV đó.
- Lý do chọn: không có request nào bị giữ tới 100 s, nên mạng chập chờn không làm hỏng một lượt chạy. Engine cũng chạy độc lập bằng dòng lệnh từ file JSON, không cần web.

**Nội dung 6: chế độ xưởng: định mức, tiền vải và thử khổ vải (đã có bản đầu).**

- Mục tiêu: dùng lại engine cho nhu cầu của xưởng may (mục B6 và phần C).
- Phương pháp: website có chế độ nhanh 45 s và chế độ thi 110 s. Người dùng nhập đơn hàng theo cỡ, chọn loại vải và sửa giá; website quy số bộ mỗi tấm ra số tấm, mét vải và tiền vải. Màn hình thử khổ vải chạy cùng bộ rập trên nhiều khổ và xếp hạng theo tổng tiền của cả đơn.
- Hướng phát triển: chế độ sản xuất chạy lâu, khóa canh sợi trên web, cắt cả đơn theo cuộn (C2, C9, C10).

**Nội dung 7: bộ điều phối học từ log, thành phần AI (hướng phát triển).**

- Mục tiêu: một mô hình nhỏ quyết định cách tiêu 2 phút cho từng file, thay cho các ngưỡng đặt tay. Mô hình không đặt mảnh và không sửa sơ đồ.
- Dữ liệu: bộ đo đã ghi cho từng file số bộ ở từng bước và thời điểm đạt. Đội sẽ ghi thêm chiều dài từng viên gạch, phần vượt của dãy có thêm 1 bộ, và kết cục của bước nén, rồi chạy lại 1000 file train. Dữ liệu chỉ chứa hình học rập do BTC cấp, không có dữ liệu cá nhân.
- Phương pháp và đánh giá: cây quyết định tăng cường cỡ nhỏ. Đội chia 1000 file thành 5 phần, học trên 4 phần và đo trên phần còn lại, báo riêng hai loại sai. Ngưỡng được đặt để không bỏ qua file nào lẽ ra thêm được bộ.
- Lý do chọn: trên 160 file mẫu, 24 file thử nén rồi kẹt, mỗi file tốn thêm khoảng 21 s (đã kiểm tra trên máy). Đoán đúng cả 24 file thì thời gian trung bình giảm khoảng 3 s mỗi file; đây là mức trần của lợi ích. Trên 1000 file train, 62 file mất hơn 29,0 s cho bước nén mà không thêm được bộ nào (đã kiểm tra trên máy).

**Nội dung 8: phiếu kiểm chứng sơ đồ và trần chặt hơn (hướng phát triển).**

- Mục tiêu: người nhận sơ đồ tự kiểm lại được kết quả mà không cần tin engine, và biết sơ đồ còn cách trần bao xa.
- Phương pháp: với mỗi output, engine xuất kèm một phiếu ghi mã băm của input và output, số bộ, khe nhỏ nhất, trần có tính khe, thời gian chạy, phiên bản engine và các quyết định do mô hình đề xuất. Một chương trình kiểm độc lập đọc phiếu cùng output rồi tính lại mọi con số.
- Trần: đội siết trần có tính khe bằng chu vi thật của từng mảnh, thay cho chu vi hình tròn cùng diện tích, và chứng minh điều kiện để cách tính đó đúng với mảnh lõm.

### B5.3 Rủi ro và cách xử lý

**Bảng 24. Sáu rủi ro chính và phần đã chuẩn bị.**

| Rủi ro | Hậu quả nếu xảy ra | Phần đã chuẩn bị |
|---|---|---|
| Máy chấm ít luồng hơn hoặc không có AVX2 | Viên gạch kém hơn trong cùng thời gian | Engine tự chia nhóm luồng theo số luồng. Bản dự phòng không AVX2, viên gạch 70 s, đạt 896 bộ trên 50 file (đã kiểm tra trên máy) |
| Bước nén kẹt và tốn thời gian | File chậm thêm khoảng 21 s | Quỹ nén dừng ở 30 s, hạn cứng 110 s. Nội dung 7 học cách bỏ qua các file sẽ kẹt |
| File có bộ rập khác xa bộ train | Viên gạch xếp kém hoặc không kịp | Sơ đồ xếp kệ luôn có sau vài mili giây; kho chỉ nhận sơ đồ đã qua bộ kiểm |
| Máy thiếu bộ nhớ khi chạy dài | Tiến trình bị hệ điều hành dừng giữa chừng | Mỗi file được giải độc lập; bộ đo chạy tiếp từ file dở. Một lượt đo trên laptop từng dừng sau 25 file vì thiếu bộ nhớ (đã kiểm tra trên máy) |
| Thư viện bên thứ ba thay đổi | Bản build khác đi, số đo lệch | sparrow nằm trong kho mã của đội; mọi bản build dùng chế độ không tải thư viện từ mạng |
| Website cần mạng lúc demo | Không tải được font hoặc thư viện | Font và thư viện được đóng gói sẵn trong thư mục `web/`; website không gọi ra ngoài máy |
| Đường dẫn công khai lỗi lúc trình bày | Giám khảo không mở được website trên điện thoại | `public.bat` tự chuyển từ Cloudflare sang Tailscale; laptop của đội vẫn chạy website tại chỗ; đội thử trước bằng mạng của địa điểm thi hoặc 4G |
| Người ngoài gửi job qua đường dẫn công khai | Máy bận, job của giám khảo chậm | Chỉ bật đường dẫn trong buổi trình bày; server nhận tối đa 4 job cùng lúc; `stop.bat` tắt đường dẫn ngay |

## B6. Sản phẩm của đề tài

> Mục này: những gì đội giao, cách xưởng may dùng sản phẩm, và phần khai báo theo thể lệ.

**Bảng 25. Sản phẩm đăng ký.**

| Sản phẩm | Nội dung | Trạng thái |
|---|---|---|
| 01 engine HPFN | Chương trình dòng lệnh viết bằng Rust: giải một file, đo cả thư mục, kiểm output, nén sơ đồ, xếp cuộn, vẽ SVG | Đã có |
| 01 website | Bốn màn hình: xếp sơ đồ, kết quả đo, đơn hàng và tiền vải, thử khổ vải; chế độ nhanh và chế độ thi; chọn trong 1000 file train; bật và tắt bằng `run.bat` và `stop.bat`, chia sẻ bằng `public.bat` (Cloudflare Tunnel, dự phòng Tailscale Funnel); cài được như ứng dụng trên máy tính và điện thoại (PWA); kiểm đầu-cuối bằng `demo.cmd -Smoke` | Đã có |
| 01 bộ đo và số liệu | CSV từng file cho mọi lượt đo nêu trong mục B3 và Phụ lục A | Đã có |
| Cấu hình thi | Viên gạch 35 s, nhân đôi 2 lần, nén 30 s, hạn 110 s | Đã có |
| Xếp cuộn và khóa canh sợi | Chạy ở dòng lệnh, đã đo trên 2 file | Đã có ở dòng lệnh; trên web là hướng phát triển |
| Bộ điều phối học từ log | Thành phần AI chia thời gian cho từng file (nội dung 7) | Hướng phát triển |
| Phiếu kiểm chứng sơ đồ | Phiếu và chương trình kiểm độc lập (nội dung 8) | Hướng phát triển |

Bản dự thi vòng loại không chứa mô hình học máy. Phần xếp hình dùng sparrow 0.3.0 (MIT) và jagua-rs 2.0.0 (MPL-2.0). Viên gạch, nhân đôi, lát, nén tập thể, bộ kiểm, website và bộ đo do đội thiết kế và viết, có dùng trợ lý AI theo Bảng 34.

### B6.1 Một engine, từ bài thi tới xưởng

Đề thi là một phiên bản thu gọn của việc giác sơ đồ ở xưởng. Mỗi khái niệm của đề có một nghĩa thật ở xưởng, nên engine thắng ở bài thi cũng là engine tiết kiệm vải cho xưởng. Đội không tách "bản thi" và "bản xưởng": cùng một mã nguồn, cùng một bộ kiểm.

**Bảng 26. Khái niệm của đề và nghĩa ở xưởng may.**

| Trong bài thi | Ở xưởng may |
|---|---|
| Tấm vải 6000 × 1500 mm | Một bàn cắt, hoặc một đoạn cuộn vải |
| Số bộ trên mỗi tấm | Định mức vải cho mỗi sản phẩm |
| Vải thừa WA | Vải bỏ đi, tính ra tiền |
| Khe tối thiểu 1 mm | Khe cho lưỡi dao cắt |
| 120 s mỗi file | Báo giá nhanh khi khách đang chờ |
| Xoay góc bất kỳ | Khóa canh sợi: chỉ 0° và 180° với vải dệt |
| Bộ kiểm trước khi ghi | Phiếu kiểm chứng giao cho người cắt |

```mermaid
flowchart LR
  A[Bộ rập] --> B[Engine HPFN]
  B --> C[Sơ đồ tấm]
  B --> D[Sơ đồ cuộn]
  C --> E[Bộ kiểm 64 bit]
  D --> E
  E --> F[Định mức và tiền vải]
  F --> G[Báo giá, mua vải, chia bàn]
```

### B6.2 Ứng dụng cho doanh nghiệp

Tiền vải thường là phần lớn nhất trong giá thành một đơn hàng may. HPFN đưa ra hai con số mà xưởng cần ngay: mỗi tấm vải cắt được bao nhiêu bộ, và cả đơn hàng tốn bao nhiêu mét vải. Bảng 27 nêu mọi cách dùng đội đã cân nhắc; chi tiết của từng hướng phát triển nằm ở phần C.

**Bảng 27. Mười một cách dùng HPFN ở xưởng may.**

| # | Cách dùng | Ai dùng | Giá trị | Trạng thái |
|---|---|---|---|---|
| 1 | Báo giá nhanh định mức vải | Kinh doanh | Có định mức sát thực tế khi khách đang chờ | Đã có trên web, chế độ nhanh 45 s |
| 2 | Tiền vải theo loại vải và theo cỡ | Kinh doanh, kế toán | Quy định mức ra tiền theo giá vải xưởng nhập | Đã có trên web |
| 3 | Chọn khổ vải trước khi mua | Thu mua | So tổng tiền của nhiều khổ vải cho cả đơn | Đã có bản đầu trên web; hướng phát triển C3 |
| 4 | Khóa canh sợi | Phòng kỹ thuật | Mảnh nằm đúng chiều sợi vải | Đã có ở dòng lệnh; hướng phát triển C9 |
| 5 | Cắt theo cuộn | Phòng cắt | Chiều dài cuộn ngắn nhất cho N bộ | Đã có cho một khối; cả đơn là hướng phát triển C10 |
| 6 | Chế độ sản xuất, chạy lâu | Phòng kỹ thuật | Sơ đồ tốt hơn trước khi cắt hàng loạt | Hướng phát triển C2 |
| 7 | Chia bàn cắt cho đơn nhiều cỡ | Kế hoạch | Ít lượt trải vải, ít vải thừa | Hướng phát triển C1 |
| 8 | Phiếu kiểm chứng sơ đồ | Người nhận sơ đồ | Tự kiểm lại sơ đồ, không cần tin engine | Hướng phát triển C8 |
| 9 | Khổ vải hụt và né vùng lỗi | Phòng cắt | Ít phải cắt bù | Hướng phát triển C4 |
| 10 | Tận dụng vải đầu cây | Kho, phòng cắt | Dùng hết các đoạn cuộn lẻ | Hướng phát triển C5 |
| 11 | Co giãn rập theo độ co rút | Phòng kỹ thuật | Bỏ bước sửa rập tay cho từng lô vải | Hướng phát triển C6 |

**Bảng 28. Sản phẩm được dùng như thế nào.**

| Câu hỏi | Trả lời |
|---|---|
| Ai dùng | Người lập sơ đồ cắt ở phòng kỹ thuật, kinh doanh khi báo giá, thu mua khi chọn khổ vải |
| Chạy ở đâu | Trên một laptop hoặc máy trạm đặt tại xưởng. Bộ rập của khách hàng không rời khỏi máy đó |
| Đầu vào và đầu ra | Vào: bộ rập dạng JSON, khổ vải, giá vải, số bộ của đơn. Ra: sơ đồ JSON, hình SVG, số tấm, mét vải, tiền vải |
| Ai quyết định | Người vận hành xem sơ đồ rồi mới cho cắt. Engine chỉ đề xuất |
| Năng lực | Khoảng 60 sơ đồ mỗi giờ ở chế độ thi trên một máy 16 luồng, không cần GPU, tính từ thời gian trung bình 58 đến 62 s mỗi file |
| Chi phí hạ tầng | 0 đồng: không thuê máy chủ, không dùng dịch vụ trả phí |
| Tích hợp | Engine là chương trình dòng lệnh đọc và ghi JSON; server có API HTTP, nên hệ thống khác của xưởng gọi được |
| Mở rộng | Mỗi file được giải độc lập, nên thêm máy là thêm năng lực theo tỉ lệ |

### B6.3 Khóa canh sợi và cắt theo cuộn: số đo đã có

**Bảng 29. Khóa canh sợi (đã kiểm tra trên máy, 2026-12-18).**

| Phép đo | File | Xoay tự do | Khóa 0° và 180° | Chênh lệch |
|---|---|---|---|---|
| Cuộn khổ 1500 mm, 4 bộ, 30 s | set_000000 | 784,8 mm | 821,0 mm | tốn thêm 4,6 % vải |
| Cuộn khổ 1500 mm, 4 bộ, 30 s | set_000600 | 781,3 mm | 785,6 mm | tốn thêm 0,55 % vải |
| Tấm 6 m, cấu hình thi, bước nén tắt | set_000000 | 30 bộ | 29 bộ | mất 1 bộ |
| Tấm 6 m, cấu hình thi, bước nén tắt | set_000600 | 32 bộ | 31 bộ | mất 1 bộ |

![Hình 18. set_000000, 4 bộ trên cuộn: xoay tự do và khóa canh sợi](assets-2026-12-18/industry-strip-000.svg)

Hai file chưa đủ để kết luận cho cả tập dữ liệu. Hướng phát triển C9 đo khóa canh sợi trên 50 file và đưa bước nén vào chế độ này; khi khóa canh sợi, bước nén chỉ được dịch mảnh, không được xoay.

**Bảng 30. Một đơn 120 bộ set_000000: cắt theo cuộn và cắt theo tấm (đã kiểm tra trên máy).**

| Cách cắt | Vải cần |
|---|---|
| Cuộn khổ 1500 mm: 10 lần viên gạch 12 bộ, bước lặp 2334,0 mm | 23,34 m |
| Tấm 6 m: 4 tấm, mỗi tấm 31 bộ | 24,00 m, dư chỗ cho 4 bộ |

Tính theo mỗi bộ, viên gạch trên cuộn tốn 194,5 mm vải, còn tấm đã nén tốn 193,5 mm. Bước nén vì vậy cũng có ích cho cuộn vải (hướng phát triển C10).

### B6.4 Giá vải mặc định trên website

Người dùng chọn loại vải trong danh sách; mỗi loại có sẵn một giá mặc định, và xưởng sửa lại theo giá nhập thật của mình.

**Bảng 31. Giá vải tham khảo cho ô chọn loại vải (giá bán theo mét, khổ khoảng 1,5 m, tra ngày 2026-12-18).**

| Loại vải | Dùng cho | Khoảng giá mỗi mét | Giá mặc định trên web | Nguồn |
|---|---|---|---|---|
| Kaki 83/17 (83 % cotton, 17 % polyester) | Quần kaki, quần công sở | 55 000 đến 68 000 đồng | 62 000 đồng | Bảng giá của một xưởng đồng phục (located) |
| Kaki thun | Quần tây co giãn | 50 000 đến 65 000 đồng | 58 000 đồng | Bảng giá của hai cửa hàng vải (located) |
| Jean phổ thông | Quần jean | 60 000 đến 120 000 đồng | 90 000 đồng | Bài viết về vải denim của một cửa hàng (located) |
| Jean co giãn 4 chiều | Quần jean ôm | 120 000 đến 250 000 đồng | 185 000 đồng | Cùng nguồn với dòng trên (located) |

Giá mặc định là điểm giữa của khoảng giá. Đây là giá bán lẻ hoặc bán sỉ nhỏ, không phải giá hợp đồng của xưởng, nên web luôn cho người dùng sửa giá.

### B6.5 AI có trách nhiệm và tuân thủ

**Bảng 32. Yêu cầu của thể lệ và cách sản phẩm đáp ứng.**

| Yêu cầu của thể lệ | Cách sản phẩm đáp ứng |
|---|---|
| Dữ liệu hợp pháp (Điều 11) | Đội chỉ dùng 1000 file train do BTC cấp. Dữ liệu là hình học rập, không có dữ liệu cá nhân |
| Dữ liệu người dùng | Web không có tài khoản và không thu thông tin người dùng. File gửi lên được xử lý trong bộ nhớ và không ghi ra đĩa ở chế độ mặc định (đã kiểm tra trên máy) |
| Minh bạch AI (Điều 10) | Bản vòng loại không có mô hình học máy. Khi có bộ điều phối học từ log, phiếu kiểm chứng ghi rõ quyết định nào do mô hình đề xuất |
| Giám sát của con người | Người vận hành tắt được mô hình, và là người duyệt sơ đồ trước khi cắt |
| An toàn | Bộ kiểm chặn mọi bộ vi phạm trước khi ghi. Engine luôn có sơ đồ an toàn và dừng trước 110 s |
| Không thiên lệch | Sản phẩm không ra quyết định về con người. Đội báo số đo theo từng nhóm file (Bảng 18), để không bỏ rơi nhóm bộ rập nào |
| Dữ liệu của đội khác | Đội không đưa dữ liệu cá nhân của người khác vào công cụ AI (Điều 10.4) |

**Bảng 33. Mã nguồn có sẵn và giấy phép (Điều 9).**

| Thành phần | Nguồn gốc | Giấy phép | Cách dùng |
|---|---|---|---|
| Engine HPFN, website, bộ đo | Đội tự viết | Giấy phép mã nguồn mở của đội, ghi trong kho mã | Công khai tại github.com/LineLuLan/Hybrid-Periodic-to-Free-Nesting trước ngày 2026-12-26, khai báo theo Điều 9.2 |
| Bộ thiết kế giao diện | Bộ màu, font và quy tắc giao diện chung của đội | Của đội | Màu, font, khoảng cách và thành phần giao diện của website |
| cloudflared | Cloudflare | Apache-2.0 | Công cụ mở đường dẫn công khai lúc trình bày; tải từ trang phát hành chính thức, không đóng gói trong kho mã |
| Tailscale | Tailscale Inc. | BSD-3-Clause | Đường dẫn công khai dự phòng; người dùng tự cài, không đóng gói trong kho mã |
| sparrow 0.3.0 | github.com/JeroenGar/sparrow | MIT | Nằm trong kho mã của đội kèm tệp LICENSE gốc; mọi chỗ đội sửa ghi trong `vendor/sparrow/VENDORED.md` |
| jagua-rs 2.0.0 | github.com/JeroenGar/jagua-rs | MPL-2.0 | Dùng nguyên bản, không sửa |
| 166 thư viện Rust khác | crates.io | MIT, Apache-2.0, BSD, Zlib hoặc Unicode | Liệt kê trong `THIRD-PARTY-NOTICES.md` (đã kiểm tra trên máy) |
| Thư viện giao diện | npm: React, Vite, Tailwind CSS, lucide-react, Fontsource | React, Vite, Tailwind CSS: MIT; lucide-react: ISC; gói font Be Vietnam Pro và JetBrains Mono: OFL-1.1; công cụ build TypeScript: Apache-2.0 (đã kiểm tra trên máy) | Đóng gói sẵn vào `web/`; danh sách trong `dashboard/package.json` |

**Bảng 34. Khai báo công cụ AI theo Điều 10 của thể lệ.**

| Công cụ | Nhà cung cấp | Dùng vào việc gì | Không dùng vào việc gì |
|---|---|---|---|
| Claude Code | Anthropic | Lập kế hoạch, soạn đặc tả, rà soát mã, phân tích số đo, vẽ hình, soạn tài liệu | Không chạy trong sản phẩm; không tạo số đo |
| Codex | OpenAI | Viết mã và test theo đặc tả của đội, gồm cả website; rà soát độc lập mã nguồn và hồ sơ | Không chạy trong sản phẩm; không tạo số đo |

Mọi số đo trong hồ sơ do engine của đội tạo ra trên hai máy ở Bảng 9, không do công cụ AI viết ra. Mọi thay đổi do công cụ AI viết đều phải qua bộ kiểm thử và lượt đo trên file thật trước khi đội giữ lại. Thành viên phụ trách từng phần đọc và giải thích được mã của phần đó.

Ngày ...... tháng ...... năm ......

Nhóm trưởng (họ tên, chữ ký): `[Line điền]`


## C. Hướng phát triển

> Mục này: mười một hướng phát triển của sản phẩm. Sáu hướng đầu (C1 đến C6) lấy từ ghi chép "Ứng dụng cho doanh nghiệp" của đội; năm hướng sau (C7 đến C11) đến từ quá trình làm engine. Mỗi hướng ghi rõ bài toán, cách HPFN làm, phần đã có và rủi ro.

Ghi chép của đội chọn ba hướng tiêu biểu: chia bàn cắt cho đơn nhiều cỡ, quy trình hai chế độ, và thử khổ vải trước khi mua. Ba hướng còn lại được đội xếp vào lộ trình dài hơn. Các con số minh họa trong ghi chép là ước tính của đội, chưa kiểm với một xưởng thật; hồ sơ ghi rõ điều đó ở từng chỗ.

**Bảng 35. Mười một hướng phát triển.**

| Mã | Hướng | Nguồn ý tưởng | Đã có | Còn phải làm |
|---|---|---|---|---|
| C1 | Chia bàn cắt cho đơn nhiều cỡ | Ghi chép của đội, tiêu biểu | Engine giải được mỗi tổ hợp cỡ; website đã tính đơn theo từng cỡ | Sinh tổ hợp cỡ, chọn tập bàn cắt bằng quy hoạch nguyên |
| C2 | Hai chế độ: nhanh và sản xuất | Ghi chép của đội, tiêu biểu | Chế độ nhanh 45 s và chế độ thi 110 s trên website | Chế độ sản xuất chạy 15 đến 30 phút hoặc qua đêm |
| C3 | Thử khổ vải trước khi mua | Ghi chép của đội, tiêu biểu | Màn hình thử khổ vải trên website | Thêm khổ cuộn, đơn giá theo nhà cung cấp, báo cáo cho phòng thu mua |
| C4 | Khổ vải hụt và né vùng lỗi | Ghi chép của đội | Engine đọc khổ vải từ file đầu vào | Vùng cấm trên tấm, nhập log máy kiểm vải |
| C5 | Phân bổ cây vải và tận dụng khúc đầu cây | Ghi chép của đội | Chưa có | Dữ liệu tồn kho cuộn, bài toán phân bổ |
| C6 | Tự động giác theo độ co rút | Ghi chép của đội | Chưa có | Co giãn tọa độ mảnh theo hai trục trước khi giải |
| C7 | Bộ điều phối học từ log, phần AI | Quá trình làm engine | Bộ đo đã ghi log từng bước | Ghi thêm đặc trưng, học, đo trên phần chưa học |
| C8 | Phiếu kiểm chứng và trần chặt hơn | Quá trình làm engine | Bộ kiểm 64 bit, trần có tính khe | Định dạng phiếu, chương trình kiểm độc lập, trần theo chu vi thật |
| C9 | Khóa canh sợi trên website, nén chỉ dịch | Quá trình làm engine | Khóa canh sợi ở dòng lệnh, đo trên 2 file | Đo 50 file, bước nén không xoay, công tắc trên web |
| C10 | Cắt cả đơn theo cuộn | Quá trình làm engine | Xếp một khối trên cuộn | Ghép cả đơn, nén cho cuộn |
| C11 | API cho hệ thống xưởng và thử với dữ liệu thật | Quá trình làm engine | Server HTTP đọc và ghi JSON | Định dạng rập của phần mềm CAD, thử với một xưởng |

### C1. Chia bàn cắt cho đơn nhiều cỡ (Cut Order Planning)

- **Bài toán.** Xưởng không cắt từng sản phẩm. Công nhân trải 50 đến 100 lớp vải chồng lên nhau trên bàn cắt dài, đặt sơ đồ lên trên rồi cắt xuyên mọi lớp một lượt (theo ghi chép của đội). Nếu sơ đồ chứa 2 cỡ M và 1 cỡ L, một lượt cắt 100 lớp cho ngay 200 chi tiết cỡ M và 100 chi tiết cỡ L.
- **Ví dụ của đội (ước tính minh họa, chưa đo).** Đơn 700 áo gồm 100 S, 300 M, 250 L, 50 XL, bàn cắt dài tối đa 10 m, trải tối đa 100 lớp. Tách từng cỡ cần 5 bàn; trộn cỡ chỉ cần 2 bàn: bàn 1 tỉ lệ 1 S, 3 M, 2 L trải 100 lớp, bàn 2 tỉ lệ 1 L, 1 XL trải 50 lớp.
- **HPFN làm gì.** Tầng 1 sinh 10 đến 15 tổ hợp tỉ lệ cỡ thỏa đơn hàng. Tầng 2 gọi engine giải song song từng tổ hợp, mỗi tổ hợp 5 đến 10 s, để có chiều dài sơ đồ thật. Tầng 3 dùng quy hoạch nguyên chọn tập bàn cắt có tổng chi phí thấp nhất: tiền vải cộng công trải vải cộng công chỉnh dao.
- **Vì sao HPFN hợp.** Viên gạch của engine có thể chứa sẵn một tỉ lệ cỡ. Mảnh nhỏ của cỡ S lấp được hốc của cỡ L, điều mà sơ đồ một cỡ không làm được.
- **Đã có.** Engine giải được bất kỳ bộ rập nào trong một file JSON; màn hình "Đơn hàng và tiền vải" đã tính số tấm và tiền vải cho từng cỡ riêng.
- **Rủi ro.** Gọi tuần tự 15 tổ hợp, mỗi tổ hợp 120 s, mất 30 phút. Ghi chép của đội đặt giới hạn 5 đến 10 s mỗi tổ hợp để cả quy trình xong dưới 90 s. Kết quả phải quy ra số bàn và số tiền, không trình bày công thức quy hoạch nguyên cho người dùng.
- **Giá trị theo ghi chép của đội (ước tính).** Giảm 40 % đến 60 % số lần trải vải và chỉnh máy trên mỗi đơn; có thể thành một mô-đun trong hệ thống ERP hoặc MES của nhà máy.

### C2. Quy trình hai chế độ: nhanh và sản xuất

- **Bài toán.** Khi khách hỏi giá đơn gấp, bộ phận kinh doanh chưa có định mức vải. Họ chờ phòng kỹ thuật nửa ngày đến một ngày, hoặc cộng thêm 5 % đến 8 % cho an toàn (theo ghi chép của đội). Cộng nhiều thì giá chào đắt và mất đơn; cộng ít thì xưởng bù lỗ tiền vải.
- **HPFN làm gì.** Chế độ nhanh cho kinh doanh tự chạy trên web để có định mức ngay. Chế độ sản xuất chạy sau khi ký hợp đồng, lâu hơn, để tối ưu sơ đồ trước khi cắt hàng loạt.
- **Đã có.** Website có chế độ nhanh 45 s và chế độ thi 110 s, cùng một engine và cùng bộ kiểm. Server là API HTTP không cần tài khoản: gửi bộ rập, nhận mã job, hỏi tiến độ, lấy kết quả. Web nội bộ hay ERP của xưởng gọi được mà không phải cài phần mềm nặng.
- **Còn phải làm.** Chế độ sản xuất 15 đến 30 phút hoặc chạy qua đêm, và số đo cho biết chạy lâu thêm được bao nhiêu bộ. Đội chưa đo điều này, nên chưa hứa con số.
- **Lưu ý của đội.** Gọi đúng tên là "chế độ nhanh" hay "ước tính nhanh", không gọi là chế độ phỏng đoán. Hướng này đi kèm C1 để có chiều sâu kỹ thuật.

### C3. Thử khổ vải trước khi mua

- **Bài toán.** Nhà cung cấp chào nhiều khổ vải, ví dụ 145, 150 và 160 cm, với đơn giá khác nhau. Khổ không khớp bộ rập để lại dải thừa dọc mép vải; ghi chép của đội ước phần này 3 % đến 5 % ngân sách vải (ước tính, chưa đo).
- **HPFN làm gì.** Nạp bộ rập, khai các khổ vải và đơn giá, chạy song song cùng bộ rập trên mỗi khổ, rồi nhân mét vải cần với đơn giá. Kết quả là khổ rẻ nhất cho cả đơn, không phải khổ rẻ nhất mỗi mét.
- **Đã có.** Màn hình "Thử khổ vải" trên website làm đúng phép tính này ở chế độ nhanh: số bộ mỗi tấm, số tấm, mét vải, tiền vải của từng khổ, và đánh dấu khổ rẻ nhất cho cả đơn.
- **Còn phải làm.** Thêm cuộn vải (chiều dài tự do), đơn giá theo nhà cung cấp, báo cáo xuất cho phòng thu mua. Đội chưa đo lợi ích trên nhiều bộ rập, nên hồ sơ không nêu con số tiết kiệm.
- **Lưu ý của đội.** Lõi kỹ thuật chỉ là gọi lại engine với khổ khác. Đội trình bày đây là tính năng mở rộng trên engine, không phải đột phá kỹ thuật.

### C4. Khổ vải hụt và né vùng lỗi vải

- **Bài toán.** Cuộn vải thật không đều: đặt khổ 150 cm có thể chỉ đạt 147 cm, và có lỗ thủng dệt hay vết loang màu. Sơ đồ cố định khiến xưởng phải cắt bù các chi tiết dính lỗi, vừa tốn vải vừa lệch màu giữa các cuộn (theo ghi chép của đội).
- **HPFN làm gì.** Truyền khổ thực tế và danh sách vùng cấm (hình bao vùng lỗi) vào engine; engine xếp mảnh tránh các vùng đó. Dữ liệu vùng lỗi lấy từ log của máy kiểm vải sẵn có ở xưởng.
- **Đã có.** Engine đã đọc khổ vải từ file đầu vào, nên phần khổ hụt chỉ cần nhập khổ thật.
- **Ai hợp nhất.** Theo ghi chép của đội: khổ hụt hợp với hầu hết xưởng; né lỗi hợp với hàng nhỏ, hàng cao cấp, may đo cắt một lớp, và trạm cắt bù. Ưu tiên vải giá trị cao.
- **Rủi ro.** Trải 100 lớp thì không né lỗi riêng từng lớp được. Vùng cấm làm bài toán hình học nặng hơn và dễ sinh lỗi trong thời gian ngắn. Đội vì vậy đưa hướng này vào lộ trình dài.

### C5. Phân bổ cây vải và tận dụng khúc đầu cây

- **Bài toán.** Kho có nhiều cuộn với chiều dài còn lại khác nhau. Xếp sơ đồ nào vào cuộn nào quyết định lượng khúc đầu cây bị bỏ.
- **HPFN làm gì.** Engine cho chiều dài thật của từng sơ đồ; bài toán phân bổ gán sơ đồ vào cuộn để tổng khúc thừa nhỏ nhất, và dùng các khúc thừa cho sơ đồ ngắn.
- **Rủi ro.** Ghi chép của đội đánh giá hướng này khó về thuật toán và nặng về mã; nó cũng cần dữ liệu tồn kho cuộn của xưởng. Đội để sau.

### C6. Tự động giác theo độ co rút

- **Bài toán.** Các lô vải nhuộm khác nhau co rút khác nhau sau xử lý, ví dụ lô A co 2 % dọc, lô B co 4 % dọc. Kỹ thuật viên phải sửa rập bằng tay rồi giác lại (theo ghi chép của đội).
- **HPFN làm gì.** Co giãn tọa độ các đỉnh của mảnh theo hai trục, theo thông số co rút của từng lô, trước khi đưa vào engine.
- **Ai hợp nhất.** Hàng dệt kim, đồ thể thao, hàng denim qua giặt.
- **Rủi ro.** Đây là một phép biến đổi hình học đơn giản; nó là tiện ích cộng thêm, không phải điểm nhấn chính. Nó cần số co rút thật của từng lô.

### C7. Bộ điều phối học từ log, phần AI duy nhất

- **Bài toán.** Bước nén thử rồi kẹt ở 24 trên 160 file mẫu, mỗi file tốn thêm khoảng 21 s (đã kiểm tra trên máy). Trên 1000 file train, 62 file mất hơn 29,0 s cho bước nén mà không thêm được bộ nào (đã kiểm tra trên máy).
- **HPFN làm gì.** Một mô hình nhỏ đọc đặc trưng hình học và số đo của các bước đầu, rồi quyết định có nên nén, nén bao lâu, và viên gạch cỡ nào đáng được thêm luồng. Mô hình không đặt mảnh.
- **Tín hiệu đã thấy.** File thiếu dưới 70 mm gần như luôn nén được (30 trên 31 file), file thiếu trên 90 mm gần như luôn kẹt (16 trên 18 file) (đã kiểm tra trên máy).
- **An toàn.** Đoán sai thì engine chỉ chậm hơn; sơ đồ an toàn, kho sơ đồ tốt nhất và bộ kiểm vẫn chạy như cũ. Người dùng tắt được mô hình bằng một công tắc.

### C8. Phiếu kiểm chứng sơ đồ và trần chặt hơn

- **Bài toán.** Người nhận sơ đồ cần biết sơ đồ đúng mà không phải tin engine.
- **HPFN làm gì.** Mỗi sơ đồ đi kèm một phiếu ghi mã băm của đầu vào và đầu ra, số bộ, khe nhỏ nhất, trần có tính khe, phiên bản engine. Một chương trình kiểm độc lập đọc phiếu và tính lại mọi con số. Trần được siết bằng chu vi thật của mảnh.
- **Đã có.** Bộ kiểm 64 bit đã chạy trên mọi lượt đo; trần có tính khe đã tính trên 1000 file.

### C9 đến C11. Khóa canh sợi trên web, cắt cả đơn theo cuộn, API cho xưởng

| Hướng | Đã có | Bước tiếp theo |
|---|---|---|
| C9. Khóa canh sợi trên web | Khóa 0° và 180° ở dòng lệnh; tốn thêm 0,55 % đến 4,6 % vải trên 2 file | Đo trên 50 file; bước nén chỉ dịch, không xoay; công tắc trên web |
| C10. Cắt cả đơn theo cuộn | Đơn 120 bộ set_000000 cần 23,34 m cuộn thay vì 24 m tấm | Ghép cả đơn nhiều khối lên cuộn; chạy bước nén trên cuộn |
| C11. API cho xưởng và dữ liệu thật | Server HTTP nhận và trả JSON; chạy trên máy của xưởng | Đọc định dạng rập của phần mềm CAD; thử với dữ liệu thật của một xưởng |

### Lộ trình

**Bảng 36. Lộ trình phát triển.**

| Giai đoạn | Việc chính | Điều kiện để bắt đầu |
|---|---|---|
| Đã xong | Engine, bộ đo, website bốn màn hình, chế độ nhanh và chế độ thi, khóa canh sợi và xếp cuộn ở dòng lệnh | Không |
| Giai đoạn 1: hoàn thiện cho xưởng | Chế độ sản xuất (C2), khóa canh sợi trên web (C9), cắt cả đơn theo cuộn (C10), phiếu kiểm chứng (C8) | Chỉ cần mã nguồn hiện có |
| Giai đoạn 2: tối ưu cấp đơn hàng | Chia bàn cắt cho đơn nhiều cỡ (C1), bộ điều phối học từ log (C7), API cho hệ thống xưởng (C11) | Bộ rập nhiều cỡ thật; log 1000 file có thêm đặc trưng |
| Giai đoạn 3: dữ liệu của xưởng | Khổ hụt và né lỗi (C4), phân bổ cây vải (C5), co rút (C6) | Log máy kiểm vải, tồn kho cuộn, số co rút từng lô của một xưởng thật |


## Phụ lục A. Số liệu chi tiết từng file

> Mục này: số liệu từng file sau các bảng tổng hợp ở mục B3. Mọi số tính lại ngày 2026-12-19 từ các tệp CSV ở Phụ lục D6 và các file đề trong `data/train` (đã kiểm tra trên máy).

### A1. 25 file mẫu, từng file

Vải thừa tính bằng L·W − n·A_bộ, với A_bộ tính từ hình của từng loại mảnh trong file đề.

**Bảng A1. 25 file mẫu: số bộ, thời gian và vải thừa (laptop; HPFN 2026-12-18, sparrow 2026-12-15).**

| File | Loại mảnh / số mảnh mỗi bộ | Trần diện tích | Xếp kệ | sparrow xếp cả tấm | HPFN | HPFN hơn sparrow | Thời gian HPFN | Thời gian sparrow | Vải thừa HPFN (m²) | Vải thừa sparrow (m²) |
|---|---|---|---|---|---|---|---|---|---|---|
| set_000000 | 6 / 12 | 35 | 25 | 29 | 31 | +2 | 57,5 s | 98,8 s | 1,221 | 1,723 |
| set_000020 | 14 / 22 | 42 | 28 | 33 | 35 | +2 | 61,4 s | 98,6 s | 1,587 | 2,011 |
| set_000040 | 13 / 28 | 9 | 5 | 7 | 7 | 0 | 58,3 s | 98,6 s | 2,123 | 2,123 |
| set_000060 | 13 / 33 | 22 | 15 | 17 | 19 | +2 | 56,2 s | 98,6 s | 1,382 | 2,184 |
| set_000080 | 16 / 40 | 13 | 9 | 11 | 11 | 0 | 59,1 s | 98,6 s | 1,645 | 1,645 |
| set_000100 | 13 / 28 | 21 | 13 | 16 | 17 | +1 | 60,8 s | 98,6 s | 1,725 | 2,153 |
| set_000120 | 13 / 26 | 19 | 13 | 15 | 16 | +1 | 58,2 s | 98,6 s | 1,685 | 2,142 |
| set_000140 | 13 / 29 | 13 | 9 | 11 | 12 | +1 | 60,2 s | 98,6 s | 1,260 | 1,905 |
| set_000160 | 15 / 28 | 28 | 18 | 22 | 24 | +2 | 58,2 s | 98,6 s | 1,404 | 2,037 |
| set_000180 | 11 / 26 | 21 | 13 | 16 | 17 | +1 | 57,7 s | 98,7 s | 1,774 | 2,199 |
| set_000200 | 7 / 17 | 24 | 15 | 19 | 20 | +1 | 91,2 s | 98,6 s | 1,799 | 2,159 |
| set_000220 | 15 / 30 | 12 | 8 | 9 | 10 | +1 | 58,1 s | 98,6 s | 1,509 | 2,258 |
| set_000240 | 10 / 23 | 41 | 30 | 33 | 37 | +4 | 79,0 s | 98,7 s | 1,022 | 1,885 |
| set_000260 | 7 / 12 | 31 | 21 | 24 | 26 | +2 | 59,4 s | 98,5 s | 1,584 | 2,155 |
| set_000280 | 7 / 17 | 15 | 9 | 12 | 12 | 0 | 60,5 s | 98,5 s | 1,821 | 1,821 |
| set_000300 | 14 / 31 | 21 | 15 | 17 | 18 | +1 | 60,9 s | 98,6 s | 1,598 | 2,009 |
| set_000320 | 9 / 18 | 15 | 9 | 11 | 12 | +1 | 57,8 s | 98,6 s | 1,805 | 2,404 |
| set_000340 | 12 / 30 | 19 | 13 | 16 | 17 | +1 | 60,6 s | 98,8 s | 1,328 | 1,779 |
| set_000360 | 12 / 23 | 12 | 8 | 10 | 10 | 0 | 61,4 s | 98,6 s | 1,798 | 1,798 |
| set_000380 | 7 / 16 | 14 | 9 | 11 | 12 | +1 | 61,1 s | 98,6 s | 1,703 | 2,311 |
| set_000400 | 8 / 18 | 36 | 25 | 30 | 32 | +2 | 58,8 s | 98,6 s | 1,199 | 1,686 |
| set_000420 | 14 / 32 | 13 | 8 | 10 | 10 | 0 | 59,1 s | 98,6 s | 2,258 | 2,258 |
| set_000440 | 9 / 24 | 18 | 12 | 15 | 16 | +1 | 62,2 s | 98,7 s | 1,411 | 1,885 |
| set_000460 | 10 / 23 | 22 | 15 | 18 | 19 | +1 | 60,1 s | 98,6 s | 1,327 | 1,731 |
| set_000480 | 16 / 32 | 10 | 6 | 8 | 8 | 0 | 60,8 s | 98,6 s | 2,058 | 2,058 |
| Tổng | | 526 | 351 | 420 | 448 | +28 | trung bình 61,5 s | trung bình 98,6 s | 40,03 | 50,32 |

- HPFN thắng sparrow ở 19 file, hòa 6, không thua file nào. Sáu file hòa đều có trần từ 9 đến 15 bộ: tấm ít bộ thì mỗi bộ thêm cần nhiều khe thừa hơn.
- Thời gian HPFN: trung bình 61,5 s, trung vị 60,1 s, 95 % số file xong trong 79,0 s, chậm nhất 91,2 s (set_000200, bước nén kẹt).

### A2. Mười file đội chọn: vải thừa từng file

**Bảng A2. Mười file đội chọn: vải thừa (m²) và tỉ lệ dùng vải (laptop, 2026-12-18).**

| File | Xếp kệ | sparrow xếp cả tấm | HPFN lần 1 | HPFN lần 2 | Tỉ lệ dùng vải HPFN lần 1 |
|---|---|---|---|---|---|
| set_000023 | 3,348 | 1,778 | 1,150 | 1,150 | 87,2 % |
| set_000029 | 3,575 | 2,219 | 1,540 | 1,540 | 82,9 % |
| set_000033 | 3,383 | 2,447 | 1,510 | 1,510 | 83,2 % |
| set_000055 | 3,269 | 1,836 | 1,358 | 1,358 | 84,9 % |
| set_000058 | 3,140 | 1,884 | 1,466 | 1,466 | 83,7 % |
| set_000079 | 3,118 | 2,049 | 1,514 | 1,514 | 83,2 % |
| set_000238 | 3,575 | 2,025 | 2,025 | 2,025 | 77,5 % |
| set_000650 | 2,800 | 1,846 | 1,369 | 1,369 | 84,8 % |
| set_000700 | 3,597 | 2,053 | 1,281 | 1,538 | 85,8 % |
| set_000870 | 3,243 | 1,861 | 1,401 | 1,401 | 84,4 % |
| Tổng | 33,05 | 20,00 | 14,61 | 14,87 | 83,8 % |

### A3. Phân bố trên 1000 file train với cấu hình thi

**Bảng A3. Số bộ còn thiếu so với trần diện tích trên máy hỗ trợ, từ 2026-12-18 đến 2026-12-19 (đã kiểm tra trên máy).**

| Thiếu so với trần | Số file |
|---|---|
| 0 bộ | 0 |
| 1 bộ | 60 |
| 2 bộ | 275 |
| 3 bộ | 286 |
| 4 bộ | 202 |
| 5 bộ | 130 |
| 6 bộ trở lên | 47 |

**Bảng A4. Thời gian mỗi file trên 1000 file train với cấu hình thi (đã kiểm tra trên máy).**

| Thời gian | Số file |
|---|---|
| Dưới 55 s | 55 |
| 55 đến dưới 60 s | 721 |
| 60 đến dưới 65 s | 55 |
| 65 đến dưới 70 s | 33 |
| 70 s trở lên | 136, chậm nhất 91,3 s |

Có 721 file chạy từ 55 s đến dưới 60 s. Cả 1000 file đều xong trước hạn 110 s (đã kiểm tra trên máy).

## Phụ lục B. Nghiên cứu bên lề về engine

> Mục này: các thí nghiệm và tra cứu đã định hình engine, kể cả những hướng đội đã bỏ.

### B1. Tăng tốc phép kiểm chồng lấn bằng tập lệnh vector

Trong 35 s giải viên gạch, sparrow dành phần lớn thời gian cho phép kiểm hai mảnh có chồng nhau không. Đội tra cứu ngày 2026-12-16 các cách tăng tốc phép kiểm này: tập lệnh vector, số nguyên cố định, chỉ mục không gian, bộ nhớ đệm đa giác không chồng và cờ build. Đội đọc thảo luận của sparrow về tập lệnh vector và số luồng, và một báo lỗi của LLVM về lệnh gom dữ liệu chậm trên một dòng CPU của AMD (read). Từ đó đội đo bốn bản build trên laptop.

**Bảng B1. Số lần đánh giá vị trí mỗi giây của sparrow trên viên gạch, bốn bản build (laptop, 2026-12-16, 3 file × 3 điểm xuất phát, 20 s, 2 luồng, đã kiểm tra trên máy).**

| Bản build | Đánh giá mỗi giây, trung bình | So với bản thường | Chiều dài viên gạch trung bình |
|---|---|---|---|
| Bản thường | 741 nghìn | 1,0 lần | 679,7 mm |
| Tập lệnh x86-64-v3 (AVX2) | 1 111 nghìn | 1,5 lần | 675,0 mm |
| Tối ưu riêng cho CPU của laptop | 1 358 nghìn | 1,8 lần | 672,8 mm |
| x86-64-v3 kèm phép kiểm vector của sparrow | 1 571 nghìn | 2,1 lần | 672,4 mm |

Bản cuối nhanh gấp 2,1 lần và cho viên gạch ngắn hơn trung bình 7,3 mm. Đội chọn x86-64-v3 thay vì tối ưu riêng cho CPU của laptop, vì máy chấm có thể khác CPU; AVX2 có trên cả hai máy đo. Nhờ tốc độ này, quỹ viên gạch giảm từ 70 s xuống 35 s: thời gian trung bình trên 25 file giảm từ 93,0 s xuống 61,5 s và số bộ tăng từ 444 lên 448 (đã kiểm tra trên máy). Bản dự phòng không AVX2 giữ quỹ 70 s.

### B2. Vì sao cần nhiều cỡ viên gạch

| File | Viên 1 bộ | Viên 2 bộ | Viên 3 bộ | Viên 4 bộ | Viên 8 bộ | Trộn bằng quy hoạch động |
|---|---|---|---|---|---|---|
| set_000000, mm mỗi bộ | 239,7 | không ghi | 194,2 | không ghi | không ghi | Dãy 30 bộ dài 5832,0 mm |
| set_000700, số bộ nếu lặp riêng một cỡ | 26 | 28 | 27 | 28 | 24 | 29 bộ, rồi bước nén thêm bộ thứ 30 |

Viên lớn không luôn tốt hơn: ở set_000700, viên 8 bộ chỉ cho 24 bộ vì phần cuối tấm không chứa nổi một viên 8 bộ. Quy hoạch động trộn các cỡ viên để lấp phần cuối đó (đã kiểm tra trên máy).

### B3. Chia 2 phút theo log

Bộ đo ghi thời điểm engine đạt từng mức số bộ trong mỗi file (cột `trace` của CSV). Đội đọc log đó để đặt quỹ cho từng bước:

| Quan sát từ log | Quyết định |
|---|---|
| Trên 25 file, xếp kệ, viên gạch, nhân đôi và lát xong ở giây 59,4 trung bình, muộn nhất 62,2 | Hạn dừng 110 s, chừa 10 s so với giới hạn 120 s của đề; sau bước lát còn khoảng 48 s cho bước nén |
| Trên 160 file, mọi lần nén thành công đều đến trong 17 s đầu. Trên 1000 file train, cả 226 lần thành công đều đến trong 17,3 s đầu, làm tròn đến một chữ số thập phân (đã kiểm tra trên máy) | Quỹ nén 30 s; nén 90 s không thêm file nào (Bảng 22) |
| Nới ngưỡng thử nén từ 2 % lên 3 % không thêm file nào trên 25 file | Ngưỡng thử nén 2 % |

### B4. Bước nén trên 160 file: khi nào thành công

| Phần dãy có thêm 1 bộ vượt tấm | Kết cục (đã kiểm tra trên máy) |
|---|---|
| Dưới 70 mm | Nén được ở 30 trên 31 file |
| Trên 90 mm | Kẹt ở 16 trên 18 file |
| Trên 2 % chiều dài | Không thử, 97 file |

Ranh giới khá rõ, nên một mô hình nhỏ có thể học được khi nào nên bỏ qua bước nén (hướng phát triển C7).

### B5. Trần có tính khe: cách dựng

- Mỗi mảnh i có diện tích Aᵢ. Mảnh cộng viền 0,5 mm có diện tích ít nhất (√Aᵢ + 0,5·√π)², theo bất đẳng thức Brunn-Minkowski [9]; dấu bằng khi mảnh là hình tròn.
- Viền của hai mảnh không chồng nhau vì hai mảnh cách nhau từ 1 mm.
- Mọi viền nằm trong tấm nới ra 0,5 mm mỗi phía, diện tích L·W + L + W + π/4 khi tính cả bốn góc bo.
- Chia diện tích đó cho tổng diện tích các mảnh có viền của một bộ, làm tròn xuống, được trần n_khe.
- Trần này đúng cho mọi hình dạng mảnh, kể cả mảnh lõm, nhưng còn lỏng vì mảnh thật dài hơn hình tròn cùng diện tích. Siết bằng chu vi thật là hướng phát triển C8.

### B6. Giới hạn của cách làm

Bảy ý ở Bảng 22 đều nhắm vào cuối tấm, và không ý nào thêm được bộ. Phần còn thiếu so với trần nằm bên trong viên gạch: khe giữa các mảnh có trung vị 1,11 đến 1,15 mm, trong khi đề chỉ cần 1 mm (tôi đoán đây là phần lớn chỗ thiếu). Đội đang thử một hướng khác là xếp lưới theo từng loại mảnh (`src/lattice.rs`); hướng này chưa vào cấu hình thi.

### B7. Bộ giải mã nguồn mở đội dùng

| Thư viện | Phiên bản | Vai trò trong HPFN | Ghi chú |
|---|---|---|---|
| sparrow | 0.3.0, MIT | Giải viên gạch và nhân đôi | Đạt 91,73 % trên bộ TROUSERS sau 20 phút với 3 luồng theo bài báo [4] (cited); đội sửa vài chỗ, ghi trong `vendor/sparrow/VENDORED.md` |
| jagua-rs | 2.0.0, MPL-2.0 | Hình học và phát hiện va chạm bên dưới sparrow | Dùng nguyên bản |

## Phụ lục C. Nghiên cứu bên lề về ngành may

> Mục này: các nguồn về ngành may đội dùng để đặt engine vào bối cảnh xưởng. Mỗi dòng có nhãn bằng chứng; phần lớn là "located", tức đội mới thấy trong kết quả tìm kiếm, chưa mở trang để đối chiếu.

### C1. Quy mô ngành

| Chỉ số | Giá trị | Nhãn |
|---|---|---|
| Kim ngạch xuất khẩu dệt may Việt Nam năm 2025 | ước khoảng 46 tỷ USD, tăng khoảng 5,6 % so với 2024 | located, báo VCCI và Nhân Dân |
| Trong đó hàng may mặc | khoảng 38 tỷ USD | located |
| Vị trí | thứ ba thế giới, sau Trung Quốc và Bangladesh | located |
| Mục tiêu năm 2030 của hiệp hội ngành | 64,5 tỷ USD | located |

### C2. Tiền vải trong giá thành

| Nguồn | Con số | Nhãn |
|---|---|---|
| Bài viết của người làm nghề và nhà cung cấp | Tiền vải chiếm 40 % đến 70 % chi phí làm ra một sản phẩm may | located |
| Một nghiên cứu ở Tanzania về chi phí may | Nguyên liệu, gồm vải, khoảng 50 % đến 70 % chi phí sản xuất | located |
| Ghi chép "Ứng dụng cho doanh nghiệp" của đội | Tiền vải chiếm 60 % đến 70 % giá thành đơn hàng | tài liệu nội bộ, chưa kiểm |

Các nguồn khác nhau về định nghĩa giá thành, nhưng đều cho thấy vải là khoản lớn nhất. Đội dùng khoảng thấp nhất, 40 %, khi nói về tác động.

### C3. Hiệu suất sơ đồ trong ngành và HPFN

| Đại lượng | Giá trị | Nhãn |
|---|---|---|
| Hiệu suất sơ đồ mục tiêu thường được nêu trong tài liệu đào tạo ngành may | khoảng 80 % đến 85 % | located |
| Tỉ lệ dùng vải của HPFN, 10 file đội chọn | 83,8 % | đã kiểm tra trên máy |
| Tỉ lệ dùng vải của HPFN, 160 file mẫu | 82,7 % | đã kiểm tra trên máy |
| Tỉ lệ dùng vải của HPFN, 1000 file, cấu hình thi | 83,2 % | đã kiểm tra trên máy |

Hai loại số này không so trực tiếp được. Sơ đồ ở xưởng thường trộn nhiều cỡ và có bàn cắt dài hơn; đề thi dùng một bộ rập trên tấm 6 m với khe 1 mm. Bảng chỉ cho thấy HPFN nằm cùng dải với mức ngành thường nhắm tới, trong 1 phút và không cần người giác.

### C4. Quy trình phòng cắt và chỗ HPFN đứng

| Bước ở xưởng (theo ghi chép của đội) | HPFN liên quan thế nào |
|---|---|
| Nhận đơn, báo giá định mức vải | Chế độ nhanh và màn hình tiền vải |
| Mua vải, chọn khổ | Màn hình thử khổ vải |
| Chia bàn cắt theo cỡ | Hướng phát triển C1 |
| Giác sơ đồ | Engine HPFN, chế độ thi hoặc sản xuất |
| Trải 50 đến 100 lớp vải trên bàn dài tới khoảng 10 m | Sơ đồ tốt được nhân lên mọi lớp |
| Cắt bằng dao đứng hoặc máy cắt tự động | Khe 1 mm của đề tương ứng khe dao |
| Kiểm lỗi, cắt bù | Hướng phát triển C4 |

### C5. Canh sợi, co rút, khổ hụt

- **Canh sợi.** Vải dệt có chiều sợi; mảnh rập phải nằm dọc canh, nên chỉ xoay 0° hoặc 180°. Đề cho xoay tự do, nên đây là khác biệt lớn nhất giữa đề và xưởng. HPFN đã đo: khóa canh sợi tốn thêm 0,55 % đến 4,6 % vải trên 2 file (Bảng 29).
- **Co rút.** Ghi chép của đội nêu các lô vải co rút khác nhau sau nhuộm, giặt; ví dụ 2 % và 4 % dọc (hướng phát triển C6).
- **Khổ hụt.** Ghi chép của đội nêu khổ thực tế có thể hụt, ví dụ 147 cm thay vì 150 cm. Engine đã đọc khổ từ file đầu vào, nên giải lại với khổ thật là được (hướng phát triển C4).

### C6. Những điểm nghẽn đội ghi nhận

| Điểm nghẽn | Hệ quả | Nguồn |
|---|---|---|
| Kinh doanh phải chờ phòng kỹ thuật tính định mức trước khi báo giá | Báo giá chậm, hoặc cộng thêm 5 % đến 8 % để an toàn | Ghi chép của đội (tôi đoán, cần hỏi xưởng) |
| Sơ đồ xếp tay hoặc xếp đơn giản để lại nhiều khe | Thừa vải trên mọi lớp | Số đo của đội: xếp kệ chỉ đạt 66,7 % trần trên 25 file (đã kiểm tra trên máy) |
| Đơn nhiều cỡ được chia bàn cắt bằng bảng tính | Nhiều lượt trải vải và chỉnh máy hơn mức cần | Ghi chép của đội (tôi đoán, cần hỏi xưởng) |
| Chọn khổ vải theo đơn giá mỗi mét, không theo tổng tiền | Có thể mua khổ không khớp bộ rập | Ghi chép của đội (tôi đoán, cần hỏi xưởng) |

## Phụ lục D. Cấu hình máy và bằng chứng tin cậy

> Mục này: mọi thứ người đọc cần để tin hoặc tự kiểm lại các con số: máy, bản build, lệnh, bộ kiểm, tệp số liệu và mã băm, và những gì đội chưa kiểm.

### D1. Laptop

| Mục | Giá trị (đã kiểm tra trên máy, 2026-12-19) |
|---|---|
| CPU | AMD Ryzen 7 7840H, 8 nhân 16 luồng, xung cơ bản 3,8 GHz, L2 8 MB, L3 16 MB; có AVX2 |
| RAM | 16 GB DDR5, hai thanh 8 GB chạy 5600 MT/s; 15,2 GB dùng được |
| GPU | NVIDIA GeForce RTX 4060 Laptop và Radeon 780M; engine không dùng GPU |
| Hệ điều hành | Windows 11 Pro 10.0, bản dựng 26300 |
| Vai trò | Chạy website lúc chấm; đo 10, 25 và 160 file |

### D2. Máy hỗ trợ

| Mục | Giá trị |
|---|---|
| CPU | Intel Core i9-12900K, 16 nhân 24 luồng; có AVX2 |
| RAM | 64 GB |
| Số luồng engine dùng | 16, để giống laptop |
| Vai trò | Chỉ chạy bộ 1000 file; không chạy website |

### D3. Bản build

| Mục | Giá trị |
|---|---|
| Rust | stable 1.99.1 (2026-10-13) cho bản thường; nightly 1.102.0 (2026-12-15) cho bản có phép kiểm vector |
| Lệnh build bản thi | `cargo +nightly build --release --features simd --target-dir target-simd` với `RUSTFLAGS=-C target-cpu=x86-64-v3` |
| Lệnh build bản dự phòng | `cargo build --release` (không AVX2, quỹ viên gạch 70 s) |
| Tối ưu khi build | `lto = "fat"`, `codegen-units = 1` |
| Mã nguồn bên thứ ba | sparrow nằm trong `vendor/`; build ở chế độ không tải từ mạng (`--offline`) |
| Website | Node 24.19; `npm run build` trong `dashboard/` ghi ra `web/`; server Rust phục vụ `web/` |

### D4. Lệnh chạy và tái lập

| Việc | Lệnh |
|---|---|
| Giải một file | `hpfn solve <input> -o <output> --cell-budget 35 --squeeze-secs 30 --strategy ab --pitch true --double 2 --race-secs 0 --threads 16 --lane-workers 2 --deadline 110` |
| Đo cả thư mục | `hpfn bench` với cùng cấu hình; ghi một dòng CSV mỗi file và chạy tiếp được khi bị ngắt |
| Kiểm một output | `hpfn validate --mode strict` |
| Trần có tính khe | `python tools/gap_bound.py data/train results/train1000_fast35sq30.csv` |
| Bộ kiểm thử | `cargo test --release --offline` |
| Website | Bấm đúp `run.bat` ở thư mục gốc của kho mã (hoặc `hpfn-server --bind 127.0.0.1:8080` rồi mở trình duyệt); `public.bat` để có đường dẫn công khai; `stop.bat` để tắt |

### D5. Bộ kiểm: hai chế độ

| Chế độ | Khe tối thiểu | Dùng khi |
|---|---|---|
| Nghiêm | 1 + 1e-5 mm, mọi đỉnh nằm trong tấm, mảnh đúng hình gốc sai lệch tối đa 1e-7 mm | Kiểm mọi output trước khi ghi và trong mọi lượt đo |
| Như máy chấm | Ngưỡng theo cách đội đọc quy tắc chấm của đề | Ước lượng cách chấm của BTC; server trả cả hai kết quả |

Mọi lượt đo trong hồ sơ đều có 0 output lỗi ở chế độ nghiêm. Bộ kiểm của đội chưa được đối chiếu với chương trình chấm chính thức của BTC.

### D6. Tệp số liệu và mã băm

Mỗi bảng số có một tệp CSV trong `results/`. Mã băm SHA-256 (16 ký tự đầu) cho phép đối chiếu tệp trong kho mã công khai với tệp đội dùng khi viết hồ sơ (tính ngày 2026-12-19, đã kiểm tra trên máy).

| Tệp | Số dòng dữ liệu | SHA-256, 16 ký tự đầu | Dùng ở |
|---|---|---|---|
| `results/pick10_run1.csv` | 10 | `645e43e62b6f466b` | Bảng 1, 11, 12, 19, A2 |
| `results/pick10_run2.csv` | 10 | `09044366ca330463` | Bảng 11, 12, 19, A2 |
| `results/pick10_sparrow.csv` | 10 | `de0478427f3849a1` | Bảng 11, 12, A2 |
| `results/main25_fast35sq30.csv` | 25 | `7e2242f8f88b4052` | Bảng 1, 3, 13 đến 15, A1 |
| `results/f3_b1_sparrow.csv` | 50 | `dc57d269c713d2aa` | Bảng 3, 13, A1 (25 dòng trùng tên file) |
| `results/train1000_fast35sq30.csv` | 1000 | `77a90bf08296ebac` | Bảng 1, 7, 17, 18, 20, 21b, 23, A3, A4 và Hình 12 |
| `results/train1000_fast35.csv` | 1000 | `5512d3336aeb8c4c` | Chỉ đối chiếu với lượt tắt bước nén ngày 2026-12-17 ở Bảng 1, 17, 20, 23 |
| `results/f4_contest_t16_b70.csv` | 50 | `f40843be0f3aacc4` | Bản dự phòng, nội dung 4 |

### D7. Người đọc tự kiểm lại thế nào

1. Lấy kho mã công khai và bộ 1000 file train của BTC.
2. Build theo D3 rồi chạy `cargo test --release --offline`.
3. Chạy `hpfn solve` trên set_000700 với lệnh ở D4; kết quả nên là 29 hoặc 30 bộ, vì bước giải viên gạch có yếu tố ngẫu nhiên (Bảng 19).
4. Chạy `hpfn validate --mode strict` trên output để thấy khe nhỏ nhất và số bộ hợp lệ.
5. So mã băm các tệp CSV với Bảng D6, rồi tính lại các tổng từ CSV.
6. Mở website, chọn set_000700 trong danh sách 1000 file, chạy chế độ thi và xem bảng kiểm tra.

### D8. Những gì đội chưa kiểm

- Bộ kiểm của đội chưa đối chiếu với chương trình chấm chính thức của BTC.
- Đội chưa so HPFN với phần mềm CAD giác sơ đồ thương mại.
- Khóa canh sợi mới đo trên 2 file; cắt theo cuộn mới đo trên 1 file.
- Giá vải và tỉ trọng tiền vải là located, chưa mở từng trang để đối chiếu.
- Các điểm nghẽn ở xưởng và các con số minh họa trong phần C1 đến C6 lấy từ ghi chép của đội, chưa kiểm với một xưởng thật.
- Chế độ nhanh 45 s mới chạy thử trên vài file qua website; chưa đo trên cả bộ file.

## Nguồn

### Đề và dữ liệu

- Đề thi vòng loại, thể lệ và Mẫu S1 của IT Hackathon 2026 (2026-12-18, đã kiểm tra trên máy).
- Dataset github.com/miqua2308/ITHackathon, 1000 file train (2026-12-04, đã kiểm tra trên máy).
- Ghi chép "Ứng dụng cho doanh nghiệp" của đội: 6 ý tưởng ứng dụng (2026-12-18, tài liệu nội bộ, chưa kiểm với xưởng).

### Số đo của đội

- Các tệp CSV ở Phụ lục D6 (2026-12-15 đến 2026-12-18, đã kiểm tra trên máy).
- Bảng 1 và 16, Hình 11: 160 file mẫu, laptop, bốn nhóm 40 file cách đều (2026-12-18, đã kiểm tra trên máy).
- Bảng 5, 29 và 30, Hình 3 đến 5 và 18: các lần chạy set_000000 và set_000600 trên laptop (2026-12-18, đã kiểm tra trên máy).
- Bảng B1: 36 lượt đo bốn bản build trên laptop (2026-12-16, đã kiểm tra trên máy).
- Phụ lục A: tính lại từ CSV và file đề ngày 2026-12-19 (đã kiểm tra trên máy).

### Mã nguồn và giấy phép

- Bộ kiểm thử, số dòng mã và giấy phép thư viện: Bảng 6 và Bảng 33 (2026-12-19, đã kiểm tra trên máy).
- Web không ghi file ra đĩa ở chế độ mặc định: đọc `src/bin/hpfn-server.rs` (2026-12-19, đã kiểm tra trên máy).
- Quy hoạch động lát: `src/pitch.rs`; bộ kiểm và sửa: `src/validate.rs` (2026-12-18, đã kiểm tra trên máy).

### Bài báo và thư viện

- Mục [1], [2], [3], [5], [6], [7], [9] ở B4: thông tin xuất bản và DOI (2026-12-18, located).
- Mục [4]: arXiv 2509.13329, TROUSERS 91,73 % trong 20 phút với 3 luồng (2026-12-04, cited); README của sparrow (2026-12-14, read).
- Thảo luận về tập lệnh vector và số luồng của sparrow: github.com/JeroenGar/sparrow issue 113 và discussion 141 (2026-12-16, read).
- Báo lỗi lệnh gom dữ liệu chậm trên CPU AMD: github.com/llvm/llvm-project issue 91370 (2026-12-16, read).

### Ngành may

- Xuất khẩu dệt may Việt Nam năm 2025 ước 46 tỷ USD: vcci.com.vn và nhandan.vn (2026-12-19, located).
- Tỉ trọng tiền vải 40 % đến 70 %: các bài viết của người làm nghề trên LinkedIn và trang của nhà cung cấp (2026-12-19, located).
- Nguyên liệu 50 % đến 70 % chi phí may: một nghiên cứu trên Tanzania Journal of Science (2026-12-19, located).
- Hiệu suất sơ đồ mục tiêu 80 % đến 85 %: tài liệu đào tạo về phòng cắt trên academia.edu và scribd.com (2026-12-19, located).
- Giá vải ở Bảng 31: dongphucnamphuong.com, vaithunthienminh.com, vaiphelieu.com, hoangngocdiep.vn (2026-12-18, located).
