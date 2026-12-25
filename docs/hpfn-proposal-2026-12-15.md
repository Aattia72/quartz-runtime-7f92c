# HPFN: đề xuất giải pháp xếp rập quần

2026-12-15 · Line · REVIEW · bản cuối vòng loại
> Mục đích: trình bày bài toán, cách giải, kết quả đo thật, sản phẩm và hướng phát triển của đội cho vòng loại IT Hackathon 2026. Bản này thay bản cùng ngày ở commit 0a6cde2: engine nay dùng hết luồng của máy, và mọi số đo được cập nhật theo engine đó.

## TL;DR

- HPFN (Hybrid Periodic-to-Free Nesting) không xếp cả tấm vải một lần. sparrow xếp thật khít một "viên gạch" 1 đến 4 bộ, solver nhân đôi chu kỳ viên gạch hai lần, rồi chọn dãy viên gạch bằng quy hoạch động. Một validator f64 kiểm từng bộ trước khi ghi output.
- Trên 50 file mẫu, đo trên laptop chạy web: bản cuối được **896 bộ (84,3 % trần n_max)**, trung bình 94,0 s mỗi file. sparrow xếp cả tấm được 848 bộ, xếp kệ được 711 bộ. Bản cuối thắng sparrow ở 35 file, hòa 15, không thua file nào. Không file nào có bộ lỗi (đã kiểm tra trên máy).
- Thay đổi cuối là chia việc theo số luồng của máy. Có 16 luồng thì 4 viên gạch được giải cùng lúc, mỗi viên 70 s thay vì 35 s, trong cùng khung thời gian. Kết quả là 896 bộ thay vì 890: thắng 6 file, hòa 44, thua 0 (đã kiểm tra trên máy). Đội thử thêm 6 cấu hình trên máy hỗ trợ, và không cấu hình nào hơn rõ ràng.

### Thuật ngữ

| Từ | Nghĩa trong tài liệu này |
|---|---|
| Bộ | Một chiếc quần: đủ mọi loại mảnh với đúng số lượng đề cho |
| Viên gạch k bộ | Khối chứa k bộ hoàn chỉnh, xếp trong dải cao 1500 mm với chiều dài ngắn nhất |
| Nhân đôi chu kỳ | Đặt 2 bản của viên gạch sát nhau rồi cho sparrow nén tiếp, được viên gạch 2k bộ |
| Lane | Một nhóm luồng giải một viên gạch; mỗi lane dùng 2 luồng |
| n_max | Cận trên số bộ của file, ⌊L·W / A_bộ⌋ |
| Nf, Ne | Số bộ hợp lệ và số bộ vi phạm |
| B0, B1 | Baseline so sánh: xếp kệ; sparrow nguyên bản xếp cả tấm |
| sparrow, jagua-rs | Thư viện Rust mã nguồn mở: xếp hình bất kỳ vào dải (MIT) và phát hiện va chạm (MPL-2.0) |
| Laptop, máy hỗ trợ | Laptop chạy web và đo chính thức; máy hỗ trợ chỉ chạy bộ test lớn và thử cấu hình (mục 2) |

## 1. Bài toán, đúng theo đề

Xưởng may cắt nhiều bộ quần từ một tấm vải. Mỗi bộ gồm nhiều mảnh rập có hình bất kỳ, kể cả lõm. Vải nằm giữa các mảnh là vải bỏ đi. Thêm được một bộ trên cùng tấm vải là bớt tiền vải cho mỗi sản phẩm.

Ràng buộc của đề:

- Tấm vải 6000 × 1500 mm. Các mảnh cách nhau ít nhất 1 mm, được chạm mép vải.
- Mảnh được xoay góc bất kỳ, không được lật.
- Mỗi bộ có tối đa 30 loại mảnh và 40 mảnh; mỗi đa giác 3 đến 256 đỉnh; có thể có hình tròn.
- Output là tọa độ cuối của từng đỉnh, hoặc tâm với hình tròn. Thời hạn mỗi file là 2 phút.

Điểm của một file là diện tích vải thừa WA = L·W − Nf·A_bộ. Mục tiêu vì vậy là tối đa số bộ hợp lệ, và không bao giờ ghi ra bộ lỗi.

Đội hỏi BTC những chỗ đề chưa rõ và nhận trả lời ngày 2026-12-12:

| Câu hỏi | Trả lời của BTC | Đội làm theo |
|---|---|---|
| Đo 2 phút ở đâu | Trên chính web của đội, từ lúc bấm gửi file tới lúc có output; BTC không cấp máy | Web chạy trên laptop; hạn dừng tính từ lúc server nhận file |
| Bộ vi phạm tính thế nào | Nf = N − Ne: chỉ loại bộ lỗi | Validator kiểm và bỏ đúng bộ lỗi |
| WA bằng nhau thì sao | Thời gian là một tiêu chí chấm | Dừng ngay khi lát xong, không đợi hết giờ (mục 3) |

### Input gồm những gì

Mỗi file input là một JSON:

| Trường | Nghĩa | Ví dụ ở set_000600 |
|---|---|---|
| `L`, `W` | Kích thước tấm vải (mm) | 6000 × 1500 |
| `pieces` | Danh sách loại mảnh của **một** bộ quần | 8 loại mảnh |
| `pieces[i].quantity` | Số mảnh loại đó trong một bộ | piece2 có 3 mảnh |
| `pieces[i].vertices` | Đỉnh đa giác `[x, y]` (mm), có thể lõm | piece2 có 73 đỉnh |

Một bộ ở set_000600 có 22 mảnh, tổng diện tích 0,243 m², nên n_max = 37 bộ. Hình dưới vẽ 8 loại mảnh của bộ đó, cùng tỉ lệ:

![8 loại mảnh của một bộ quần trong set_000600](assets-2026-12-14/input-600-pieces.png)

Thống kê trên 1000 file train (đã kiểm tra trên máy):

| Đại lượng | Giá trị |
|---|---|
| Loại mảnh mỗi bộ | 6 đến 16 |
| Số đỉnh mỗi loại mảnh | trung vị 36, lớn nhất 96 |
| n_max | nhỏ nhất 6, trung vị 21, lớn nhất 44 |
| Tổng số mảnh trên tấm khi đạt n_max | trung vị 483, lớn nhất 1428 |
| Mật độ cần để đạt n_max | trung vị 0,978 |

Mật độ 0,978 gần như không đạt được, nên số bộ thật luôn nằm dưới n_max. Bài báo sparrow đạt 91,73 % trên bộ TROUSERS sau 20 phút với 3 luồng (cited). Đề chỉ cho 2 phút, nên khoảng cách tới n_max là bình thường, không phải lỗi.

## 2. Baseline và cách đo

### Ba mốc so sánh

| Mốc | Là gì | Lấy từ đâu |
|---|---|---|
| n_max | Trần lý thuyết: diện tích tấm chia diện tích một bộ | Tính từ input |
| B0 xếp kệ | Bọc mỗi mảnh trong hình chữ nhật bao rồi xếp thành hàng | Đội tự viết; cũng là nghiệm an toàn của HPFN |
| B1 sparrow cả tấm | Gọi sparrow nguyên bản trên cả tấm, n tăng dần từ nghiệm kệ, giữ n lớn nhất vừa 6000 mm trong 100 s | sparrow mã nguồn mở (arXiv 2509.13329), harness của đội |

B1 là mốc quan trọng nhất. sparrow là thuật toán xếp hình mã nguồn mở mạnh nhất đội tìm được. Nếu HPFN không thắng B1 thì phần đội tự làm không có giá trị.

### Tập đo và máy đo

- Tập 50 file: set_000000, set_000020, …, set_000980 (cách 20 file lấy 1). Tập này chia hai nửa: 25 file "mẫu" để chọn cấu hình, 25 file "kiểm" để xác nhận lại.
- Laptop: AMD Ryzen 7 7840H, 8 nhân 16 luồng, 16 GB RAM. Đây là máy chạy web lúc chấm, nên mọi số đo chính thức lấy trên máy này.
- Máy hỗ trợ: Intel Core i9-12900K, 16 nhân (8 nhân hiệu năng cao, 8 nhân tiết kiệm), 24 luồng, 64 GB RAM, Windows 11. Máy này chạy bộ test lớn và thử nhiều cấu hình. Số đo của hai máy không cộng lẫn.
- Mỗi file chạy tối đa 110 s, đúng như khi chạy trên web. Mọi output đều qua validator strict.

## 3. Giải pháp HPFN

### Ý tưởng: cấu trúc trước, sức máy sau

Đề có một đặc điểm lớn: N bộ giống hệt nhau trên một tấm. Một bố cục tốt vì vậy gần tuần hoàn. HPFN dùng đặc điểm này để thu bài toán 500 đến 1400 mảnh về bài toán vài chục mảnh, rồi dồn sức máy vào bài nhỏ.

```mermaid
flowchart LR
  A[Đọc input] --> B[Xếp kệ an toàn]
  A --> C[Giải viên gạch song song]
  C --> D[Nhân đôi chu kỳ]
  D --> E[Đo bước lặp]
  E --> F[Quy hoạch động lát]
  B --> G[Nghiệm tốt nhất]
  F --> G
  G --> H[Validator f64]
  H --> I[Ghi JSON]
```

1. **Nghiệm an toàn.** Trong vài giây đầu, solver xếp kệ để luôn có một output hợp lệ.
2. **Giải viên gạch.** sparrow xếp k bộ (k = 1 đến 4) vào dải cao 1500 mm, sao cho dải ngắn nhất. Bốn viên gạch chạy song song, mỗi viên trên một lane riêng.
3. **Nhân đôi chu kỳ.** Solver đặt 2 bản của viên gạch tốt nhất sát nhau, rồi cho sparrow nén tiếp từ vị trí đó. Làm 2 lần: k bộ thành 2k, rồi 4k. Ví dụ ở set_000020: viên 2 bộ dài 167,8 mm mỗi bộ, nhân đôi còn 166,4 mm, nhân đôi lần nữa còn 166,3 mm (đã kiểm tra trên máy).
4. **Đo bước lặp.** Với mỗi viên gạch, kể cả viên xoay 180°, solver đo khoảng cách nhỏ nhất giữa hai viên liền nhau mà vẫn giữ khe 1 mm.
5. **Lát.** Quy hoạch động chọn dãy viên gạch có nhiều bộ nhất mà tổng chiều dài không quá 6000 mm.
6. **Validator.** Bộ kiểm f64 xét đủ mảnh, nằm trong vải và khe từ 1 mm. Bộ nào lỗi thì bị bỏ, phần còn lại vẫn được ghi.

Vì sao nhân đôi có ích (tôi đoán): ở mép nối giữa hai bản sao, sparrow được đổi chỗ mảnh của cả hai bản. Mỗi bộ chỉ ngắn đi khoảng 1 %, nhưng nhân với 30 bộ thì đôi khi đủ chỗ cho thêm một bộ.

### Viên gạch là gì: đi từng bước với set_000600

Hãy nghĩ tới việc lát nền nhà. Người thợ không cắt từng viên theo cả căn phòng, mà làm sẵn một loại gạch rồi lát lặp lại. HPFN làm giống vậy trên tấm vải 6000 × 1500 mm.

**Viên gạch** là một dải cao đúng 1500 mm, bằng chiều rộng tấm vải, chứa k bộ quần hoàn chỉnh và càng ngắn càng tốt. Mép trái và mép phải của viên gạch lồi lõm theo hình mảnh, nên hai viên đặt cạnh nhau lồng vào nhau được một chút. Xếp một viên 2 bộ ở set_000600 là bài 44 mảnh, dễ hơn nhiều so với bài 704 mảnh của cả tấm 32 bộ.

Đội chạy lại set_000600 ngày 2026-12-15, bật log chi tiết, với đúng cấu hình bản cuối. Kết quả: 32 bộ trong 92,9 s, 0 bộ lỗi, khe nhỏ nhất 1,010 mm (đã kiểm tra trên máy). Mỗi bộ của file này có 22 mảnh, n_max = 37.

```mermaid
flowchart LR
  A[Input: 22 mảnh/bộ] --> B[Kệ: 23 bộ]
  A --> C[Giải gạch 1-4 bộ]
  C --> D[Chọn gạch 2 bộ]
  D --> E[Nhân đôi: 4 bộ]
  E --> F[Nhân đôi: 8 bộ]
  F --> G[Lát 4 viên]
  G --> H[Validator: 32 bộ]
  B --> H
```

| Bước | Engine làm gì | Số thật ở set_000600 |
|---|---|---|
| 1. Xếp kệ | Bọc mỗi mảnh trong hình chữ nhật rồi xếp thành hàng, để luôn có sẵn một output hợp lệ | 23 bộ, xong sau vài mili giây |
| 2. Giải viên gạch | sparrow giải cùng lúc 4 viên 1, 2, 3 và 4 bộ; mỗi viên chạy 70 s trên 2 luồng | Viên 2 bộ ngắn nhất tính theo mỗi bộ: 187,6 mm (bảng dưới) |
| 3a. Nhân đôi lần 1 | Đặt 2 bản của viên tốt nhất sát nhau; 7 nhánh sparrow nén tiếp 10 s, mỗi nhánh một seed; giữ bản ngắn nhất | 751,5 mm nén còn 742,1 mm: viên 4 bộ, 185,5 mm mỗi bộ |
| 3b. Nhân đôi lần 2 | Làm lại bước 3a với viên vừa được | 1485,2 mm nén còn 1474,8 mm: viên 8 bộ, 184,4 mm mỗi bộ |
| 4. Đo bước lặp | Thêm bản xoay 180° của mỗi viên; đo khoảng cách nhỏ nhất giữa 2 viên liền nhau mà vẫn giữ khe 1 mm | Viên 8 bộ rộng 1474,8 mm nhưng lặp lại sau 1474,4 mm, vì hai viên lồng vào nhau |
| 5. Lát | Quy hoạch động chọn dãy viên gạch có nhiều bộ nhất trong 6000 mm | 3 bản viên 8 bộ, thêm 1 bản xoay 180°: 32 bộ, dài 5897,3 mm |
| 6. Validator | Kiểm đủ mảnh, nằm trong vải, khe từ 1 mm; bỏ đúng bộ lỗi | 32 bộ hợp lệ, 0 bộ lỗi |

Bước 2 cho 4 viên gạch như sau:

| Viên gạch | Chiều dài | Chiều dài mỗi bộ |
|---|---|---|
| 1 bộ | 232,1 mm | 232,1 mm |
| 2 bộ | 375,2 mm | 187,6 mm |
| 3 bộ | 594,2 mm | 198,1 mm |
| 4 bộ | 763,3 mm | 190,8 mm |

Hình dưới tô mỗi viên gạch một màu. Ba viên đầu là cùng một viên 8 bộ, đặt lặp lại sau mỗi 1474,4 mm. Viên cuối là chính viên đó xoay 180° (đã kiểm tra trên máy bằng cách so tọa độ từng bộ). Phần trống cuối tấm là 102,7 mm, còn một bộ cần khoảng 184 mm, nên không thêm được bộ thứ 33.

![set_000600 lát bằng 4 viên gạch 8 bộ, mỗi viên một màu](assets-2026-12-15/tiles-600-final.png)

**Một viên gạch chứa tối đa bao nhiêu bộ?**

- Bước 2 giải viên tối đa 4 bộ, vì mỗi viên chỉ có 70 s.
- Bước 3 nhân đôi 2 lần, nên viên lớn nhất là 4 × 2 × 2 = 16 bộ. Viên gạch không được vượt n_max và không được dài quá 6000 mm.
- Bước 3 nhân đôi viên ngắn nhất tính theo mỗi bộ, không phải viên nhiều bộ nhất. Ở set_000600 đó là viên 2 bộ, nên viên lớn nhất chỉ có 8 bộ.
- Xếp cả tấm thành một viên duy nhất chính là mốc B1: 848 bộ trên 50 file, so với 896 bộ của HPFN.

### Điều làm HPFN khác

Chia tấm thành khối lặp là hướng tự nhiên khi mọi bộ giống nhau, nên đội không coi riêng nó là điểm mới. Điểm mới nằm ở ba chỗ:

- **Nhân đôi chu kỳ:** viên gạch không bị cố định sau khi giải. Mỗi lần nhân đôi, sparrow nén lại cả mép nối, nên viên gạch lớn khít hơn viên gạch nhỏ ghép lại.
- **Chia thời gian theo số đo:** đội ghi lại thời điểm solver đạt từng mức số bộ, rồi chia lại 2 phút dựa trên log đó.
- **Chia việc theo số luồng của máy:** solver đọc số luồng lúc chạy và xếp các viên gạch vào lane cho vừa, để thời gian dành cho mỗi viên gạch lớn nhất có thể.

### Dùng 2 phút cho đúng chỗ

Bản đầu có thêm một pha "race": sau khi lát xong, sparrow thử xếp cả tấm với n + 1 bộ cho tới hết giờ. Log thời điểm trên 50 file cho thấy race **không thêm được bộ nào** ở bất kỳ file nào, qua 2 lần chạy: mọi file đều đạt số bộ cuối cùng ngay khi lát xong (đã kiểm tra trên máy). Đội bỏ race và dành thời gian đó cho bước giải viên gạch. Solver dừng ngay khi lát xong, không đợi hết giờ.

Bước giải viên gạch có một khung cố định 70 s. Cách chia khung này phụ thuộc số lane:

| Máy | Số lane | Cách chạy 4 viên gạch | Thời gian mỗi viên gạch |
|---|---|---|---|
| Bản trước: cố định 8 luồng | 3 | 2 đợt nối tiếp | 35 s |
| Bản cuối trên laptop: 16 luồng | 7 | 1 đợt, cả 4 viên cùng lúc | 70 s |

Tổng thời gian mỗi file gần như giữ nguyên, nhưng mỗi viên gạch được tìm lâu gấp đôi. Nếu máy chấm chỉ có 8 luồng, solver tự quay về 2 đợt × 35 s, tức đúng bản trước đã đo được 890 bộ.

Đội cũng đo xem có nên đổi bộ cho tốc độ không. Rút khung xuống 35 s thì thời gian trung bình còn 60,5 s mỗi file, nhưng mất 6 bộ trên 25 file mẫu (453 so với 459 bộ, đã kiểm tra trên máy). Thời gian chỉ là tiêu chí phụ khi WA bằng nhau, nên đội giữ khung 70 s.

### Validator

Validator đọc lại chính chuỗi JSON sắp ghi và làm theo trình tự của checker:

- Đếm: mỗi set_id có đủ loại và đủ số lượng mảnh.
- Khớp cứng: mỗi mảnh output phải là mảnh gốc sau đúng một phép xoay và một phép dời, sai lệch tối đa 1e-7 mm.
- Trong vải: mọi đỉnh nằm trong [0, L] × [0, W].
- Khe: khoảng cách giữa mọi cặp mảnh gần nhau từ 1 + 1e-5 mm trở lên; bắt cả ca mảnh nằm trong mảnh.

Tọa độ được tính một lần bằng f64 từ đỉnh gốc, và validator kiểm đúng chuỗi sẽ ghi ra file.

## 4. Kết quả đo

### 50 file trên laptop

Bản cuối chạy ngày 2026-12-15 bằng bản build hiện tại. Các dòng B1, "nhân đôi có race" và "bản trước" chạy liền nhau trong đêm 2026-12-14 rạng sáng 2026-12-15. Dòng "không nhân đôi" đo ngày 2026-12-13 và 14.

| Cách | Số bộ | Tỉ lệ so với n_max (1063) | Thời gian TB mỗi file |
|---|---|---|---|
| B0 xếp kệ | 711 | 66,9 % | dưới 2 s |
| B1 sparrow cả tấm | 848 | 79,8 % | 98,6 s |
| HPFN không nhân đôi | 877 | 82,5 % | 100 s |
| HPFN nhân đôi, có race | 887 | 83,4 % | 108,6 s |
| HPFN bản trước: 8 luồng, viên gạch 35 s | 890 | 83,7 % | 91,8 s |
| **HPFN bản cuối: đủ luồng, viên gạch 70 s** | **896** | **84,3 %** | **94,0 s (chậm nhất 101,3 s)** |

- So với B1: hơn 48 bộ (+5,7 %). So từng file: thắng 35, hòa 15, thua 0.
- So với B0: hơn 185 bộ (+26,0 %).
- So với bản trước: hơn 6 bộ. So từng file: thắng 6, hòa 44, thua 0. Xác suất có kết quả đó do may rủi là 3,1 % (kiểm định dấu hai phía).
- Cả 50 output của bản cuối đều qua validator strict, Ne = 0 (đã kiểm tra trên máy).

Theo cỡ file, bản cuối đạt 83,2 % ở 19 file nhỏ (n_max đến 15), 84,3 % ở 27 file vừa và 85,9 % ở 4 file lớn (n_max trên 35).

### Nhân đôi có thật sự giúp không

So từng file trên 25 file kiểm, bản nhân đôi thắng 7 file, hòa 18 file, thua 0 file so với bản không nhân đôi. Xác suất có kết quả đó do may rủi là 1,6 % (kiểm định dấu hai phía, đã kiểm tra trên máy).

### Chạy lại cùng cấu hình lệch bao nhiêu

Cấu hình bản cuối chạy 3 lần trên cùng 25 file mẫu được 456, 459 và 460 bộ: 2 lần trên laptop, 1 lần trên máy hỗ trợ. Mỗi lần lệch nhau ±1 bộ ở vài file. Vì vậy chênh 1 đến 3 bộ trên 25 file là nhiễu, và đội chỉ đổi cấu hình khi có thắng thua từng file rõ ràng.

### Hình: cùng một file, các cách xếp

set_000600 (n_max 37). B1 xếp cả tấm được 29 bộ, mật độ 78,2 %. Các mảnh nằm lộn xộn, để lại khe trống giữa các mảnh lớn.

![B1 sparrow xếp cả tấm set_000600: 29 bộ](assets-2026-12-15/layout-600-b1.png)

HPFN bản cuối được 32 bộ, mật độ 86,3 %. Các mảnh lớn đứng thành cột lặp lại, mảnh nhỏ nằm trong khe giữa chúng. Dải trắng ở mép phải là phần vải không đủ cho thêm một viên gạch.

![HPFN bản cuối set_000600: 32 bộ](assets-2026-12-15/layout-600-final.png)

set_000000 (n_max 35) cho thấy từng bước cải tiến trên cùng một file. B1 được 29 bộ, mật độ 80,9 %:

![B1 sparrow xếp cả tấm set_000000: 29 bộ](assets-2026-12-15/layout-000-b1.png)

HPFN bản trước được 30 bộ, mật độ 83,6 %:

![HPFN bản trước set_000000: 30 bộ](assets-2026-12-15/layout-000-f1.png)

HPFN bản cuối được 31 bộ, mật độ 86,4 %. Viên gạch được tìm lâu hơn nên khít hơn, và tấm vải đủ chỗ cho thêm một bộ:

![HPFN bản cuối set_000000: 31 bộ](assets-2026-12-15/layout-000-final.png)

Cả 5 bố cục trên đều qua validator strict, khe nhỏ nhất từ 1,010 mm trở lên (đã kiểm tra trên máy).

### Thử cấu hình trên máy hỗ trợ

Đội chạy 6 cấu hình trên 25 file mẫu ngày 2026-12-15, từ 15:22 tới 19:13. Máy gần như rảnh trước khi chạy (tải 2 %). Các số dưới đây là của máy hỗ trợ, không so trực tiếp với số laptop.

| Cấu hình | Luồng | Luồng mỗi lane | Số lần giải mỗi viên gạch | Bộ / 541 | TB (s) | Chậm nhất (s) | Thắng / thua so với k1 |
|---|---|---|---|---|---|---|---|
| k1: cấu hình bản cuối | 16 | 2 | 1 | 460 | 92,3 | 96,0 | không áp dụng |
| k2 | 16 | 2 | 2 | 462 | 92,0 | 93,9 | 3 / 1 |
| k3 | 16 | 3 | 1 | 462 | 90,4 | 94,0 | 3 / 1 |
| k4 | 16 | 3 | 2 | 462 | 89,8 | 94,9 | 3 / 1 |
| k5 | 16 | 4 | 2 | 461 | 88,9 | 93,0 | 2 / 1 |
| k6 | 24 | 2 | 3 | 461 | 92,3 | 97,1 | 3 / 2 |

Cả 150 output qua validator strict trên laptop, Ne = 0 (đã kiểm tra trên máy). Mọi cấu hình đều đạt 85,0 % đến 85,4 % n_max. Chênh lệch tối đa 2 bộ, bằng mức nhiễu ở mục trên. Đội giữ k1 làm cấu hình bản cuối vì nó đơn giản nhất và đã có số đo 50 file trên laptop.

### 500 file trên máy hỗ trợ

Shard 0 gồm 500 file (mọi file có số thứ tự chẵn), chạy bản HPFN không nhân đôi trên máy hỗ trợ ngày 2026-12-14:

| Cách | Số bộ | Tỉ lệ so với n_max (11 174) |
|---|---|---|
| B0 xếp kệ | 7 479 | 66,9 % |
| HPFN không nhân đôi | 9 350 | 83,7 % |

Cả 500 output qua validator strict trên laptop (đã kiểm tra trên máy). Không file nào đạt n_max: 15 file thiếu 1 bộ, đa số thiếu 2 đến 4 bộ. Bản này cũ hơn bản cuối hai bước, nên đây là mức sàn trên tập lớn.

### Những ý đã đo nhưng không giúp

| Ý | Kết quả đo | Lý do (tôi đoán) |
|---|---|---|
| Dịch khít cài răng cưa giữa các viên gạch | Có và không có cùng 449 bộ trên 25 file | Mép viên gạch gần thẳng, bước lặp chỉ dài hơn viên khoảng 1 mm |
| Nén tự do cả tấm sau khi lát | 0 file thêm bộ | 110 s không đủ để nén vài trăm mảnh |
| Race: thử n + 1 bộ trên cả tấm | 0 file thêm bộ trên 50 file | Như trên; đã bỏ |
| Bóp viên gạch cho vừa thêm 1 bộ | Được nhận 0 lần khi đã nhân đôi | Nhân đôi đã lấy hết phần dư |
| Chọn cấu hình riêng cho từng file | Thêm 2 bộ trên 25 file mẫu, 0 bộ trên 25 file kiểm | Các cấu hình cho kết quả gần như nhau |
| Giải mỗi viên gạch 2 đến 3 lần với seed khác | +1 đến +2 bộ trên 25 file, trong mức nhiễu | Viên gạch đã gần tốt nhất sau 70 s |
| Dùng cả 24 luồng của máy hỗ trợ | +1 bộ trên 25 file, trong mức nhiễu | Thời gian do khung 70 s quyết định, không do số luồng |
| Dừng viên gạch sớm khi nó ngừng ngắn lại | Không áp dụng: mọi viên còn ngắn lại đến 85 đến 100 % khung 70 s (10 file, 2026-12-16) | Dừng sớm sẽ mất bộ |
| Dùng giờ dư để thử thêm 1 bộ ở cuối tấm, đến giây 100 | Được nhận 0 trên 11 lần thử ở 28 file, tốn thêm khoảng 5 s mỗi file (2026-12-16) | Phần thiếu nằm trong viên gạch, không nằm ở cuối tấm |

Đội giữ bảng này vì nó cho biết đâu là giới hạn thật của cách làm. Mỗi file còn thiếu 2 đến 7 bộ so với n_max. Phần thiếu nằm bên trong viên gạch, mật độ 0,79 đến 0,88, không nằm ở cuối tấm.

## 5. Dữ liệu và công cụ AI

Solver vòng loại không chứa mô hình học máy. sparrow là tìm kiếm metaheuristic, và đó là công cụ đúng cho bài hình học này.

- Đội chọn cấu hình bằng số đo: log thời điểm của 50 file qua 6 lượt chạy trên laptop, 6 cấu hình × 25 file và 500 file trên máy hỗ trợ.
- Bộ chọn cấu hình riêng cho từng file chỉ thêm tối đa 2 bộ trên 25 file, nên đội không làm.
- Input chỉ có hình học rập, không có dữ liệu cá nhân.
- Đội dùng trợ lý AI khi viết mã và tài liệu. Đội khai phạm vi và mục đích theo mẫu của BTC.

## 6. Sản phẩm web

```mermaid
flowchart LR
  U[Trình duyệt] --> A[API axum]
  A --> J[Job id ngay]
  A --> R[Solver HPFN]
  R --> V[Validator f64]
  V --> S[Tiến độ và kết quả]
  S --> U
```

- Máy chủ: server Rust chạy trên laptop của đội. Máy cắm điện, tắt chế độ ngủ, và không chạy ứng dụng nặng khác trong giờ chấm.
- Đưa ra Internet: Tailscale Funnel cho một địa chỉ HTTPS cố định dạng `<tên máy>.<tên tailnet>.ts.net`, miễn phí, không cần mua tên miền (read, tài liệu Tailscale, 2026-12-12).
- Gửi job: `POST /jobs` trả job id ngay, trình duyệt theo dõi tiến độ rồi tải JSON khi xong. Không có request nào bị chặn tới 100 s.
- Kết quả: hình SVG theo đúng hệ tọa độ đề, bảng validator (Nf, Ne, WA, khe nhỏ nhất), nút tải JSON.
- Chi phí hạ tầng 0 đồng: đội chỉ dùng máy và mạng sẵn có.

## 7. Công nghệ và phần đội tự làm

| Thành phần | Công cụ | Giấy phép |
|---|---|---|
| Ngôn ngữ | Rust edition 2024 | MIT/Apache-2.0 |
| Xếp hình | sparrow 0.3.0, ghim theo commit | MIT |
| Va chạm | jagua-rs 2.0.0 | MPL-2.0 |
| Web | axum, tokio, tower-http; HTML và JavaScript thuần | MIT |
| Build | LTO, codegen-units = 1; bản cho máy hỗ trợ dùng tập lệnh x86-64-v3 | không áp dụng |
| Kiểm thử | `cargo test --release`, 168 test; validator strict trên mọi output | MIT/Apache-2.0 |

| Thành phần | Đội tự làm |
|---|---|
| Viên gạch, nhân đôi chu kỳ, đo bước lặp, lát bằng quy hoạch động | Có |
| Chia thời gian theo log, chia lane theo số luồng, dừng khi lát xong | Có |
| Validator f64, nghiệm an toàn xếp kệ | Có |
| Web, job bất đồng bộ, hình bố cục, bảng validator | Có |
| Bộ đo: chạy theo shard, log thời điểm, so từng file, kiểm định dấu | Có |
| Tách chồng lấn và phát hiện va chạm | Không; dùng sparrow và jagua-rs |

Thể lệ yêu cầu mã chung kết viết trong 24+ giờ ở repo mới. Repo vòng loại được công khai trước ngày khai mạc và gắn tag. Ở chung kết, đội dùng nó như mã có sẵn đã khai báo, và chỉ xin điểm cho phần viết mới.

## 8. Rủi ro

| Rủi ro | Hậu quả | Giảm thiểu |
|---|---|---|
| Laptop chạy thêm ứng dụng nặng lúc chấm | Ít bộ hơn: cùng cấu hình được 882 bộ lúc laptop chạy game, 887 bộ lúc rảnh (đã kiểm tra trên máy; nguyên nhân là tải máy, tôi đoán) | Chỉ chạy server trong giờ chấm; cắm điện, tắt ngủ |
| Web vượt 2 phút do mạng hoặc nhiều file cùng lúc | File đó bị tính WA = L·W | Solver chậm nhất ở 101,3 s, hạn cứng 110 s; job bất đồng bộ; đo qua web thật trước ngày nộp |
| Máy có ít luồng hơn laptop | Viên gạch chạy 2 đợt, mỗi viên 35 s | Solver tự chia lại; mức này đã đo được 890 bộ trên 50 file |
| Output có bộ lỗi | Mất bộ đó | Validator strict trước mỗi lần ghi |
| Test chính thức khác train (hình tròn, 256 đỉnh) | Solver gãy | Hình tròn có mã riêng trong validator; bộ test lạ trước ngày nộp |
| Đội khác cũng chia khối lặp | Ý tưởng khó nổi bật | Nhân đôi chu kỳ, chia thời gian theo log và chia lane theo luồng, có số đo và kiểm định |

## 9. Hướng phát triển

| Hướng | Nhắm vào | Lợi ích (tôi đoán) |
|---|---|---|
| Giải lại đoạn cuối tấm | Phần đuôi: ở 14 trên 25 file mẫu, đuôi dài từ nửa bộ trở lên | +3 đến +8 bộ trên 25 file |
| Ghép cặp mảnh ống quần trước khi xếp | Khe hình nêm giữa các ống quần | Chưa ước được |
| Chế độ xưởng: khóa canh sợi, cuộn vải dài | Nhu cầu thật của xưởng may | Dùng lại engine; sparrow nhận góc rời rạc |

## Nguồn

### Đề và dữ liệu

- Đề thi vòng loại và thể lệ IT Hackathon 2026, bản cập nhật (2026-12-12, đã kiểm tra trên máy).
- Trả lời của BTC cho câu hỏi của đội (2026-12-12, theo một nguồn, chưa kiểm).
- Dataset github.com/miqua2308/ITHackathon, 1000 file train (2026-12-04, đã kiểm tra trên máy).

### Số đo của đội

- `results/f4_contest_t16_b70.csv`: bản cuối trên 50 file, laptop (2026-12-15, đã kiểm tra trên máy).
- `results/h1_e0_pick10.csv`, `results/h2_c1_reach_pick10.csv`, `results/h3_c1_reach_b50_partial18.csv`: dừng sớm và dùng giờ dư, 10 file và 18 file, laptop (2026-12-16, đã kiểm tra trên máy).
- `results/f1_contest.csv`, `results/f2_x9_race.csv`, `results/f3_b1_sparrow.csv`: bản trước, bản có race và B1 trên 50 file (2026-12-15, đã kiểm tra trên máy).
- `results/g1_t16_l7_c35.csv` đến `results/g4_t16_l7_k7_c60.csv`: thử khung thời gian và số luồng mỗi lane trên 25 file mẫu, laptop (2026-12-15, đã kiểm tra trên máy).
- `results/school_20261215_k1_l7_s1.csv` đến `results/school_20261215_k6_t24_s3.csv`: 6 cấu hình × 25 file trên máy hỗ trợ (2026-12-15, đã kiểm tra trên máy).
- `results/t1_x9_110.csv`, `results/t2_x9_r0_dbl20.csv`, `results/t3_x9_r0_cell35.csv`: log thời điểm 50 file (2026-12-14 đến 2026-12-15, đã kiểm tra trên máy).
- `results/x*.csv`, `results/c_*.csv`: so cấu hình trên 25 file mẫu và 25 file kiểm (2026-12-13 đến 2026-12-14, đã kiểm tra trên máy).
- `results/school_20261214_shard0_x1_ab_pitch.csv`: 500 file trên máy hỗ trợ (2026-12-14, đã kiểm tra trên máy).
- Ví dụ từng bước set_000600: `HPFN_DEBUG=1 hpfn solve --deadline 110 --double 2 --race-secs 0 --cell-budget 70`, laptop; hình vẽ từ output của lần chạy đó (2026-12-15, đã kiểm tra trên máy).

### Thư viện, bài báo và hạ tầng

- github.com/JeroenGar/sparrow, README: tùy chọn CLI, build tối ưu theo CPU (2026-12-14, read).
- arXiv 2509.13329, bài báo sparrow: TROUSERS 91,73 % trong 20 phút, 3 luồng (2026-12-04, cited).
- github.com/JeroenGar/jagua-rs: giấy phép MPL-2.0, `min_item_separation` (2026-12-07, read).
- tailscale.com/docs, trang Funnel: tên miền ts.net, cổng 443, 8443, 10000 (2026-12-12, read qua context7).
