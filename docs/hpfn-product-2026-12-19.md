# HPFN: engine giác sơ đồ cắt cho xưởng may

2026-12-19 · Line · proposal sản phẩm, đi kèm Hồ Sơ Đăng Ký
> Mục đích: trình bày đầy đủ sản phẩm HPFN cho giám khảo và doanh nghiệp may. Tài liệu nói HPFN giải quyết gì, dùng vào việc gì, chạy tốt tới đâu, và sẽ phát triển ra sao. Hồ Sơ Đăng Ký đi theo khung Mẫu S1 của BTC; tài liệu này không bị giới hạn bởi khung đó.

## Tóm tắt (TL;DR)

- HPFN tính xem một tấm hay một cuộn vải cắt được bao nhiêu bộ quần, rồi quy ra mét vải và tiền vải cho cả đơn hàng. Trên 25 file mẫu, HPFN xếp 448 bộ, nhiều hơn 28 bộ so với sparrow, bộ giải mã nguồn mở mạnh nhất đội tìm được. Mỗi file mất khoảng 1 phút (đã kiểm tra trên máy).
- Bài thi và ứng dụng ở xưởng là cùng một engine. Mỗi file thi chính là một sơ đồ cắt; điểm thi càng tốt thì xưởng càng tốn ít vải. Tài liệu liệt kê 11 cách dùng, mỗi cách ghi rõ đã có hay là hướng phát triển.
- Sản phẩm chạy trên một laptop, không cần GPU, không thuê máy chủ, và bộ rập của khách không rời khỏi máy của xưởng.

## Bản đồ tài liệu

| Phần | Trả lời câu hỏi |
|---|---|
| 1. HPFN trong một trang | Sản phẩm là gì, cho ai, đang ở đâu |
| 2. Vấn đề của xưởng may | Vì sao xưởng cần một engine giác sơ đồ |
| 3. Một engine, từ bài thi tới xưởng | Vì sao điểm thi chính là giá trị cho xưởng |
| 4. Danh mục ứng dụng | 11 cách dùng, ai dùng, trạng thái |
| 5. Ví dụ đơn hàng | Một đơn hàng cụ thể tiết kiệm bao nhiêu |
| 6. Engine hoạt động thế nào | Sáu bước, kèm một file demo |
| 7. Bằng chứng | Số đo trên 10, 25, 160 và 1000 file |
| 8. Hành trình và quyết định | Đội đã thử gì, giữ gì, bỏ gì |
| 9. So với lựa chọn khác | HPFN đứng ở đâu so với các cách đang có |
| 10. Triển khai ở xưởng | Ai vận hành, dữ liệu ở đâu, chi phí bao nhiêu |
| 11. Lộ trình | Đã xong và ba giai đoạn phát triển |
| 12. Giới hạn cần biết | Những gì chưa đo hoặc chưa chắc |

## 1. HPFN trong một trang

| Mục | Nội dung |
|---|---|
| Sản phẩm | Engine giác sơ đồ cắt viết bằng Rust, kèm website bốn màn hình và bộ đo |
| Đầu vào | Bộ rập của một sản phẩm (danh sách mảnh và số lượng), khổ vải, thời gian cho phép |
| Đầu ra | Sơ đồ cắt đã kiểm khe 1 mm, số bộ mỗi tấm, số tấm, mét vải và tiền vải cho cả đơn; hướng phát triển thêm phiếu kiểm chứng |
| Người dùng | Phòng kỹ thuật (lập sơ đồ), kinh doanh (báo giá), thu mua (chọn khổ vải), kế hoạch (chia bàn cắt) |
| Điểm mạnh đã đo | 448 bộ trên 25 file, so với 420 của sparrow và 351 của xếp kệ; 0 output lỗi trên mọi lượt đo |
| Đã có | Engine, bộ đo, xếp cuộn và khóa canh sợi ở dòng lệnh; website: xếp sơ đồ, kết quả đo, đơn hàng và tiền vải, thử khổ vải; chế độ nhanh 45 s |
| Hướng phát triển | Chế độ sản xuất, chia bàn cắt cho đơn nhiều cỡ, phiếu kiểm chứng, bộ điều phối học từ log, khổ hụt và né lỗi, đầu cây, co rút |
| Chi phí hạ tầng | 0 đồng: chạy trên máy của xưởng |

## 2. Vấn đề của xưởng may

Tiền vải là khoản lớn nhất trong giá thành một sản phẩm may. Các bài viết của người làm nghề ước tỉ trọng này từ 40 % đến 70 % giá thành (located). Vì vậy mỗi phần trăm vải tiết kiệm được đi thẳng vào lợi nhuận của đơn hàng.

Sơ đồ cắt quyết định lượng vải đó. Một sơ đồ được trải cho nhiều lớp vải, nên một sơ đồ kém lặp lại cái thừa trên mọi lớp. Đội thấy bốn điểm nghẽn mà một engine tự động có thể gỡ:

| Điểm nghẽn | Hệ quả | Nguồn |
|---|---|---|
| Kinh doanh phải chờ phòng kỹ thuật tính định mức trước khi báo giá | Báo giá chậm, hoặc cộng thêm phần dự phòng để an toàn | Ghi chép ý tưởng của đội (tôi đoán, cần hỏi xưởng) |
| Sơ đồ xếp tay hoặc xếp đơn giản để lại nhiều khe | Thừa vải trên mọi lớp | Số đo của đội: xếp kệ chỉ đạt 66,7 % trần trên 25 file (đã kiểm tra trên máy) |
| Đơn nhiều cỡ được chia bàn cắt bằng bảng tính | Nhiều lượt trải vải và chỉnh máy hơn mức cần | Ghi chép ý tưởng của đội (tôi đoán, cần hỏi xưởng) |
| Chọn khổ vải theo đơn giá mỗi mét, không theo tổng tiền | Có thể mua khổ vải không khớp bộ rập | Ghi chép ý tưởng của đội (tôi đoán, cần hỏi xưởng) |

## 3. Một engine, từ bài thi tới xưởng

Đề thi là một phiên bản thu gọn của việc giác sơ đồ ở xưởng. Mỗi khái niệm của đề có một nghĩa thật ở xưởng, nên engine thắng ở bài thi cũng là engine tiết kiệm vải cho xưởng.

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
  E --> G[Phiếu kiểm chứng]
  F --> H[Báo giá, mua vải, chia bàn]
```

## 4. Danh mục ứng dụng

Bảng 1 liệt kê mọi cách dùng đội đã cân nhắc. Trạng thái có hai mức. "Đã có": chạy được trên website hoặc dòng lệnh. "Hướng phát triển": việc đội làm tiếp, có mã C1 đến C11 trong phần C của Hồ Sơ Đăng Ký.

**Bảng 1. Mười một cách dùng HPFN.**

| # | Cách dùng | Ai dùng | Giá trị | Trạng thái |
|---|---|---|---|---|
| 1 | Báo giá nhanh trong 2 phút | Kinh doanh | Có định mức sát thực tế khi khách đang chờ | Đã có trên website, chế độ nhanh 45 s |
| 2 | Chế độ sản xuất, chạy lâu | Phòng kỹ thuật | Sơ đồ tốt hơn trước khi cắt hàng loạt | Hướng phát triển (C2) |
| 3 | Tiền vải theo loại vải | Kinh doanh, kế toán | Quy định mức ra tiền theo giá vải xưởng nhập | Đã có trên website |
| 4 | Khóa canh sợi | Phòng kỹ thuật | Mảnh nằm đúng chiều sợi vải | Đã có ở dòng lệnh; trên web là hướng phát triển (C9) |
| 5 | Cắt theo cuộn | Phòng cắt | Chiều dài cuộn ngắn nhất cho N bộ | Đã có cho một khối; cả đơn là hướng phát triển (C10) |
| 6 | Chọn khổ vải trước khi mua | Thu mua | So tổng tiền của nhiều khổ vải | Đã có bản đầu trên website (C3) |
| 7 | Chia bàn cắt cho đơn nhiều cỡ | Kế hoạch | Ít lượt trải vải, ít vải thừa | Hướng phát triển (C1) |
| 8 | Phiếu kiểm chứng sơ đồ | Người nhận sơ đồ | Tự kiểm lại sơ đồ, không cần tin engine | Hướng phát triển (C8) |
| 9 | Co giãn rập theo độ co rút của lô vải | Phòng kỹ thuật | Bỏ bước sửa rập tay cho từng lô | Hướng phát triển (C6) |
| 10 | Khổ vải hụt và né vùng lỗi | Phòng cắt | Ít phải cắt bù | Hướng phát triển (C4) |
| 11 | Tận dụng vải đầu cây | Kho, phòng cắt | Dùng hết các đoạn cuộn lẻ | Hướng phát triển (C5) |

### 4.1 Báo giá nhanh và chế độ sản xuất (cách dùng 1 và 2)

- Bài toán: khi khách hỏi giá, kinh doanh cần định mức vải ngay, nhưng sơ đồ tốt nhất cần thời gian.
- HPFN làm gì: cùng một engine chạy nhiều mức thời gian. Website đã có chế độ nhanh 45 s cho báo giá và chế độ thi 110 s. Mức sản xuất cho engine chạy lâu hơn để tìm sơ đồ tốt hơn trước khi cắt.
- Trên 1000 file train, cấu hình thi chạy trung bình 60,4 s mỗi file trên máy hỗ trợ i9-12900K (đã kiểm tra trên máy). Mức sản xuất chưa đo; engine đã nhận thời gian tùy chọn từ dòng lệnh.

### 4.2 Tiền vải theo loại vải (cách dùng 3)

- Bài toán: số bộ mỗi tấm chưa phải con số xưởng dùng để báo giá. Xưởng cần mét vải và tiền vải.
- HPFN làm gì: trên màn hình "Đơn hàng và tiền vải", người dùng nhập các dòng cỡ và số bộ, chọn loại vải, sửa giá mỗi mét, và nhập định mức hiện tại của xưởng nếu có. Website trả số tấm, mét vải, tiền vải và phần bớt được.

![Hình 1. Phác thảo màn hình định mức và tiền vải cho đơn 121 bộ set_000000](assets-2026-12-18/ui-fabric-cost.svg)

**Bảng 2. Giá vải mặc định cho ô chọn loại vải (giá mỗi mét, khổ khoảng 1,5 m, tra ngày 2026-12-18).**

| Loại vải | Dùng cho | Khoảng giá | Giá mặc định |
|---|---|---|---|
| Kaki 83/17 | Quần kaki, quần công sở | 55 000 đến 68 000 đồng | 62 000 đồng |
| Kaki thun | Quần tây co giãn | 50 000 đến 65 000 đồng | 58 000 đồng |
| Jean phổ thông | Quần jean | 60 000 đến 120 000 đồng | 90 000 đồng |
| Jean co giãn 4 chiều | Quần jean ôm | 120 000 đến 250 000 đồng | 185 000 đồng |

Các khoảng giá lấy từ bảng giá bán lẻ trên mạng (located). Đây không phải giá hợp đồng, nên màn hình luôn cho xưởng sửa giá.

### 4.3 Khóa canh sợi (cách dùng 4)

- Bài toán: vải dệt có chiều sợi. Mảnh rập phải nằm dọc canh sợi, nên chỉ được xoay 0° hoặc 180°.
- HPFN làm gì: nhận danh sách góc cho phép và giải lại với ràng buộc đó.
- Bằng chứng (đã kiểm tra trên máy):

**Bảng 3. Khóa canh sợi so với xoay tự do.**

| Phép đo | File | Xoay tự do | Khóa 0° và 180° | Chênh lệch |
|---|---|---|---|---|
| Cuộn khổ 1500 mm, 4 bộ, 30 s | set_000000 | 784,8 mm | 821,0 mm | tốn thêm 4,6 % vải |
| Cuộn khổ 1500 mm, 4 bộ, 30 s | set_000600 | 781,3 mm | 785,6 mm | tốn thêm 0,55 % vải |
| Tấm 6 m, cấu hình thi, bước nén tắt | set_000000 | 30 bộ | 29 bộ | mất 1 bộ |
| Tấm 6 m, cấu hình thi, bước nén tắt | set_000600 | 32 bộ | 31 bộ | mất 1 bộ |

![Hình 2. set_000000, 4 bộ trên cuộn: xoay tự do và khóa canh sợi](assets-2026-12-18/industry-strip-000.svg)

Hai file chưa đủ để kết luận. Hướng phát triển C9 đo trên 50 file và cho bước nén chạy ở chế độ này; khi khóa canh sợi, bước nén chỉ được dịch mảnh, không được xoay.

### 4.4 Cắt theo cuộn (cách dùng 5)

- Bài toán: xưởng trải vải từ cuộn, không cắt theo tấm 6 m cố định.
- HPFN làm gì: khối lặp của engine lặp lại được dọc theo cuộn, nên nó cho luôn chiều dài vải cho N bộ.
- Bằng chứng: ở set_000000, khối 12 bộ lặp lại sau mỗi 2334,0 mm. Đơn 120 bộ cần 23,34 m cuộn, so với 24 m nếu cắt 4 tấm 6 m (đã kiểm tra trên máy).
- Còn thiếu: engine mới xếp từng khối; ghép cả đơn hàng lên cuộn là hướng phát triển C10.

### 4.5 Chọn khổ vải trước khi mua (cách dùng 6)

- Bài toán: nhà cung cấp chào nhiều khổ vải với giá khác nhau. Khổ rẻ hơn mỗi mét chưa chắc rẻ hơn cho cả đơn.
- HPFN làm gì: giải cùng bộ rập với từng khổ vải, nhân chiều dài cần với giá của từng khổ, rồi xếp hạng theo tổng tiền.
- Trạng thái: màn hình "Thử khổ vải" đã chạy cùng bộ rập trên nhiều khổ ở chế độ nhanh và đánh dấu khổ rẻ nhất cho cả đơn. Đội chưa đo lợi ích trên nhiều bộ rập, nên tài liệu không nêu con số tiết kiệm.

### 4.6 Chia bàn cắt cho đơn nhiều cỡ (cách dùng 7)

- Bài toán: một đơn có nhiều cỡ, ví dụ 100 S, 300 M, 250 L, 50 XL. Xưởng phải chọn mỗi sơ đồ chứa những cỡ nào và trải bao nhiêu lớp.
- HPFN làm gì: bước 1 sinh vài tổ hợp cỡ ứng viên. Bước 2 gọi engine giải song song từng tổ hợp, mỗi tổ hợp vài giây, để có chiều dài sơ đồ thật. Bước 3 dùng quy hoạch nguyên chọn tập sơ đồ có tổng chi phí vải và trải vải thấp nhất.
- Vì sao HPFN hợp: một khối lặp của engine có thể chứa sẵn một tỉ lệ cỡ, ví dụ 1 S, 2 M và 1 L. Mảnh nhỏ của cỡ S lấp được hốc của cỡ L.
- Trạng thái: hướng phát triển C1. Website đã tính đơn theo từng cỡ riêng. Ghi chép của đội nêu ví dụ đơn 700 áo giảm từ 5 bàn xuống 2 bàn; đây là ví dụ minh họa, chưa đo.

### 4.7 Phiếu kiểm chứng sơ đồ (cách dùng 8)

- Bài toán: người nhận sơ đồ cần biết sơ đồ đúng mà không phải tin engine.
- HPFN làm gì: mỗi sơ đồ đi kèm một phiếu ghi mã băm của đầu vào và đầu ra, số bộ, khe nhỏ nhất, trần có tính khe và phiên bản engine. Một chương trình kiểm độc lập đọc phiếu và tính lại mọi con số.
- Vì sao làm được: bộ kiểm 64 bit đã có và đã chạy trên mọi lượt đo.

### 4.8 Hướng phát triển cần dữ liệu của xưởng (cách dùng 9 đến 11)

| Cách dùng | HPFN sẽ làm gì | Vì sao để sau |
|---|---|---|
| Co giãn rập theo độ co rút | Co giãn tọa độ mảnh theo hai trục trước khi giải | Dễ làm, nhưng cần số co rút thật của từng lô vải |
| Khổ vải hụt và né vùng lỗi | Giải với khổ thực tế và vùng cấm lấy từ máy kiểm vải | Khi trải 100 lớp thì không né lỗi riêng từng lớp được; hợp nhất với cắt một lớp và trạm cắt bù |
| Tận dụng vải đầu cây | Phân các sơ đồ vào các đoạn cuộn lẻ | Cần dữ liệu tồn kho cuộn của xưởng |

## 5. Ví dụ đơn hàng

Bảng 4 dùng set_000000, giá kaki 62 000 đồng mỗi mét. Số bộ mỗi tấm lấy từ các lần chạy trên laptop ngày 2026-12-18 (đã kiểm tra trên máy).

**Bảng 4. Đơn hàng trên set_000000: số tấm 6 m và tiền vải.**

| Đơn hàng | Xếp kệ, 25 bộ mỗi tấm | sparrow, 29 bộ mỗi tấm | HPFN, 31 bộ mỗi tấm | HPFN bớt so với sparrow |
|---|---|---|---|---|
| 121 bộ | 5 tấm, 30 m | 5 tấm, 30 m | 4 tấm, 24 m | 6 m, 372 000 đồng |
| 1 000 bộ | 40 tấm, 240 m | 35 tấm, 210 m | 33 tấm, 198 m | 12 m, 744 000 đồng |
| 10 000 bộ | 400 tấm, 2 400 m | 345 tấm, 2 070 m | 323 tấm, 1 938 m | 132 m, khoảng 8,2 triệu đồng |

Với đơn 121 bộ, chính bước nén đưa HPFN từ 30 lên 31 bộ mỗi tấm và bớt một tấm. Với đơn 120 bộ, 30 hay 31 bộ mỗi tấm đều cần 4 tấm, nên bước nén không bớt được gì. Nếu cắt theo cuộn, đơn 120 bộ cần 23,34 m thay vì 24 m.

## 6. Engine hoạt động thế nào

![Hình 3. Kiến trúc HPFN: lối vào, sáu bước trên trục thời gian 110 s, và hướng phát triển](assets-2026-12-18/architecture.svg)

Ý tưởng cốt lõi là "cấu trúc trước, sức máy sau". Mọi bộ trên tấm giống hệt nhau, nên engine không tìm kiếm trên cả tấm 500 đến 1400 mảnh. Nó dồn sức máy vào một khối vài chục mảnh, lát khối đó kín tấm, rồi thả tự do mọi mảnh để lấy lại phần vải còn thừa.

| Bước | Engine làm gì |
|---|---|
| 1. Xếp kệ | Có ngay một sơ đồ hợp lệ sau vài mili giây |
| 2. Giải khối lặp | sparrow giải song song 4 khối 1, 2, 3 và 4 bộ trong 35 s |
| 3. Nhân đôi | Ghép 2 bản khối tốt nhất và nén lại mép nối, 2 lần |
| 4. Lát | Quy hoạch động chọn dãy khối nhiều bộ nhất trong 6000 mm |
| 5. Nén tập thể | Mọi mảnh cùng dịch và xoay để thêm đúng một bộ, tối đa 30 s |
| 6. Bộ kiểm | Kiểm lại bằng số thực 64 bit trước khi ghi file |

Ví dụ trên set_000700: xếp kệ cho 21 bộ, lát khối được 29 bộ, bước nén ép dãy 30 bộ từ 6121,6 mm về 6000 mm trong 9,6 s. Kết quả 30 bộ, khe nhỏ nhất 1,0020 mm (đã kiểm tra trên máy).

![Hình 4. set_000700, ba cách xếp: xếp kệ 21 bộ, sparrow 27 bộ, HPFN 30 bộ](assets-2026-12-18/demo-700-compare.svg)

![Hình 5. set_000700, HPFN 30 bộ: tô theo loại mảnh và theo bộ](assets-2026-12-18/demo-700-final.svg)

## 7. Bằng chứng

Mọi số đo dùng cùng một cấu hình và đều đã kiểm tra trên máy. Laptop là AMD Ryzen 7 7840H, 16 luồng, 16 GB RAM, chạy web lúc chấm. Máy hỗ trợ là Intel Core i9-12900K, chỉ dùng cho bộ 1000 file, cũng giới hạn ở 16 luồng.

**Bảng 5. Kết quả trên bốn tập đo.**

| Tập đo | HPFN | sparrow | Xếp kệ | Thời gian HPFN mỗi file | Output lỗi |
|---|---|---|---|---|---|
| 10 file đội chọn, trần 207 | 180 bộ; lần 2: 179 | 167 | 135 | trung bình 60,3 s | 0 |
| 25 file mẫu, trần 526 | 448 bộ | 420 | 351 | trung bình 61,5 s, chậm nhất 91,2 s | 0 |
| 160 file mẫu | bước nén thêm 39 bộ, 0 file giảm | không chạy | không ghi | trung bình 60,8 s | 0 |
| 1000 file train, cấu hình thi | 19 288 bộ, 85,69 % trần (đã kiểm tra trên máy) | không chạy | 15 051 | trung bình 60,4 s, chậm nhất 91,3 s | 0 |

- Trên 25 file, HPFN thắng sparrow 19 file, hòa 6, không thua file nào. Tổng vải thừa là 40,0 m² so với 50,3 m².
- Trên 10 file đội chọn, hai lần chạy cho cùng số bộ ở 9 file và chỉ lệch 1 bộ ở set_000700.

![Hình 6. Mười file đội chọn: số bộ của từng cách xếp; vạch đỏ là trần diện tích](assets-2026-12-18/chart-pick10.svg)

## 8. Hành trình và quyết định

Bảng 6 ghi các quyết định lớn theo thứ tự thời gian. Mỗi dòng có số đo làm căn cứ.

**Bảng 6. Đội đã thử gì, giữ gì, bỏ gì.**

| # | Đội đã thử | Số đo | Quyết định |
|---|---|---|---|
| 1 | Xếp kệ | 351 bộ trên 25 file, vài mili giây | Giữ làm sơ đồ an toàn |
| 2 | sparrow xếp cả tấm trong 100 s | 420 bộ trên 25 file, 98,6 s mỗi file | Bỏ làm cách chính; giữ làm mốc so sánh |
| 3 | Xếp một bộ rồi lặp lại | 418 bộ trên 25 file | Bỏ: một bộ quá ít mảnh để lồng vào nhau |
| 4 | Khối 1 đến 4 bộ, nhân đôi, lát bằng quy hoạch động | Lát xong ở giây 59,4 trung bình trên 25 file | Giữ: đây là lõi của HPFN |
| 5 | Bản build có tập lệnh vector, khối lặp 35 s thay vì 70 s | Thời gian trung bình trên 25 file giảm từ 93,0 s xuống 61,5 s, số bộ từ 444 lên 448 (gồm cả bước nén) | Giữ; bản 70 s không vector làm dự phòng |
| 6 | Nén tập thể chính xác | +39 bộ trên 160 file, 0 file giảm | Giữ, tối đa 30 s |
| 7 | Nén lâu hơn, nới ngưỡng thử nén, nhấc và đặt lại mảnh nhỏ | 0 file thêm bộ | Bỏ |
| 8 | Cho sparrow xếp lại cả tấm sau khi lát | 0 file thêm bộ trên 50 file | Bỏ |

Kết luận của hành trình: phần còn thiếu so với trần nằm bên trong khối lặp, không nằm ở cuối tấm (tôi đoán). Hướng làm tiếp vì vậy là khối lặp tốt hơn và dùng thời gian thông minh hơn, không phải nén lâu hơn.

## 9. So với lựa chọn khác

| Lựa chọn | Chất lượng sơ đồ | Thời gian | Chi phí | Ghi chú |
|---|---|---|---|---|
| Xếp tay hoặc xếp kệ | 66,7 % trần trên 25 file (xếp kệ) | Nhanh với xếp kệ; xếp tay tùy người | Công người | Đo bằng xếp kệ, không đo xếp tay |
| sparrow mã nguồn mở | 79,8 % trần trên 25 file trong 100 s | 98,6 s mỗi file | Miễn phí | Không biết khái niệm "bộ"; cần khoảng 20 phút cho mật độ cao [4] |
| Phần mềm CAD giác sơ đồ thương mại | Đội chưa đo | Đội chưa đo | Bản quyền trả phí | HPFN không thay thế CAD; nó là engine gọi được từ web hay hệ thống của xưởng |
| HPFN | 85,2 % trần trên 25 file | 61,5 s mỗi file | Miễn phí, chạy trên máy của xưởng | Tối ưu số bộ nguyên, có bộ kiểm 64 bit |

## 10. Triển khai ở xưởng

| Câu hỏi | Trả lời |
|---|---|
| Ai vận hành | Người lập sơ đồ ở phòng kỹ thuật; kinh doanh dùng màn hình báo giá |
| Chạy ở đâu | Laptop hoặc máy trạm đặt tại xưởng. Bộ rập không rời khỏi máy đó |
| Ai quyết định | Người vận hành xem sơ đồ rồi mới cho cắt. Engine chỉ đề xuất |
| Năng lực | Khoảng 60 sơ đồ mỗi giờ trên một máy 16 luồng, tính từ thời gian trung bình 58 đến 62 s mỗi file |
| Mở rộng | Mỗi sơ đồ giải độc lập, nên thêm máy là thêm năng lực theo tỉ lệ |
| Tích hợp | Engine là chương trình dòng lệnh đọc và ghi JSON, nên hệ thống khác của xưởng gọi được |
| Dữ liệu | Web không có tài khoản, không thu thông tin người dùng và không ghi file ra đĩa ở chế độ mặc định (đã kiểm tra trên máy) |
| Chi phí | 0 đồng hạ tầng: không thuê máy chủ, không dùng dịch vụ trả phí |

## 11. Lộ trình

| Giai đoạn | Việc chính | Trạng thái |
|---|---|---|
| Đã xong | Engine, bộ đo; website bốn màn hình với chế độ nhanh và chế độ thi; khóa canh sợi và xếp cuộn ở dòng lệnh | Đã có |
| Giai đoạn 1: hoàn thiện cho xưởng | Chế độ sản xuất; khóa canh sợi trên web; cắt cả đơn theo cuộn; phiếu kiểm chứng | Hướng phát triển |
| Giai đoạn 2: tối ưu cấp đơn hàng | Chia bàn cắt cho đơn nhiều cỡ; bộ điều phối học từ log; API cho hệ thống xưởng | Hướng phát triển |
| Giai đoạn 3: dữ liệu của xưởng | Co giãn theo độ co rút; khổ vải hụt và né vùng lỗi; tận dụng vải đầu cây; thử với dữ liệu thật của một xưởng | Hướng phát triển |

Bộ điều phối học từ log là phần AI duy nhất. Nó chỉ quyết định có nên nén và nén bao lâu, không đặt mảnh. Đoán sai thì engine chỉ chậm hơn, không ghi ra sơ đồ lỗi và không mất bộ đã có. Trên 160 file, 24 file thử nén rồi kẹt, mỗi file tốn thêm khoảng 21 s; đó là phần thời gian mô hình có thể lấy lại (đã kiểm tra trên máy).

## 12. Giới hạn cần biết

- Số bộ có thể lệch 1 bộ giữa hai lần chạy, vì bước giải khối lặp có yếu tố ngẫu nhiên. Trên 10 file, hai lần chạy lệch 1 bộ ở 1 file.
- Khóa canh sợi mới đo trên 2 file. Con số 0,55 % đến 4,6 % chưa đại diện cho mọi bộ rập.
- Ví dụ đơn hàng dùng một file và một mức giá. Số mét và số tiền thật tùy bộ rập và giá nhập của từng xưởng.
- Giá vải lấy từ bảng giá bán lẻ trên mạng, chưa đối chiếu với giá hợp đồng.
- Các điểm nghẽn ở phần 2 đến từ ghi chép của đội, chưa được kiểm với một xưởng thật.
- Đội chưa so HPFN với phần mềm CAD thương mại.
- Đội chỉ đo cả 1000 file train trên máy hỗ trợ i9-12900K. Với cấu hình thi, tổng vải thừa là 1 512,40 m² và tỉ lệ dùng vải là 83,20 % (đã kiểm tra trên máy).

## Nguồn

- Số đo của đội: `results/pick10_run1.csv`, `results/pick10_run2.csv`, `results/pick10_sparrow.csv`, `results/main25_fast35sq30.csv`, `results/f3_b1_sparrow.csv`; khóa canh sợi và xếp cuộn qua lệnh `hpfn strip` và `hpfn solve --cell-angles 0,180` (2026-12-15 đến 2026-12-18, đã kiểm tra trên máy).
- Lượt 1000 file train với cấu hình thi từ 2026-12-18 đến 2026-12-19 dùng `results/train1000_fast35sq30.csv` (đã kiểm tra trên máy).
- Ghi chép "Ứng dụng cho doanh nghiệp" của đội: 6 ý tưởng ứng dụng và ví dụ đơn 700 áo (2026-12-18, tài liệu nội bộ, chưa kiểm với xưởng).
- Gardeyn, Vanden Berghe và Wauters (2025), sparrow, arXiv:2509.13329: 91,73 % trên TROUSERS sau 20 phút (2026-12-04, cited).
- Tỉ trọng tiền vải trong giá thành, 40 % đến 70 %: các bài viết của người làm nghề trên LinkedIn (2026-12-19, located).
- Giá vải: dongphucnamphuong.com, vaithunthienminh.com, vaiphelieu.com, hoangngocdiep.vn (2026-12-18, located).
