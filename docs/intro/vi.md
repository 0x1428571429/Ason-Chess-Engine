# Ason-Chess-Engine

[English](../../README.md) ·
[简体中文](zh-Hans.md) ·
[繁體中文](zh-Hant.md) ·
[Español](es.md) ·
[Français](fr.md) ·
[Deutsch](de.md) ·
[Italiano](it.md) ·
[Português](pt.md) ·
[Русский](ru.md) ·
[Українська](uk.md) ·
[Polski](pl.md) ·
[Nederlands](nl.md) ·
[Svenska](sv.md) ·
[Čeština](cs.md) ·
[Magyar](hu.md) ·
[Română](ro.md) ·
[Ελληνικά](el.md) ·
[Türkçe](tr.md) ·
[العربية](ar.md) ·
[हिन्दी](hi.md) ·
[Bahasa Indonesia](id.md) ·
**Tiếng Việt** ·
[日本語](ja.md) ·
[한국어](ko.md)

## Tóm tắt

Ason-Chess-Engine là công cụ xếp cặp mã nguồn mở dành cho các giải cờ vua. Công cụ triển khai hệ Hà Lan của FIDE (C.04.3), xác định các cặp đấu và màu quân của mỗi vòng. Đây không phải là phần mềm chơi cờ.

## 1. Đặc điểm

- **Tối ưu chính xác.** Các tiêu chí của hệ Hà Lan được mã hóa theo thứ tự ưu tiên chính thức vào một trọng số duy nhất cho mỗi cặp có thể có. Kết quả xếp cặp của vòng đấu là phép ghép cặp có trọng số lớn nhất, được tính bằng dạng gia tăng của thuật toán Edmonds.
- **Tính khả chuyển.** Được viết bằng Rust, không có phụ thuộc bên ngoài. Cùng một mã nguồn chạy trong ứng dụng máy tính và, khi biên dịch sang WebAssembly, trong trình duyệt web. Mọi tính toán được thực hiện tại chỗ; không cần máy chủ.
- **Quy tắc giải đấu.** Hỗ trợ tăng tốc Baku, vắng mặt, miễn đấu, cặp bị cấm và các hệ điểm có thể cấu hình như 3/1/0.
- **Tính tất định và an toàn.** Dữ liệu đầu vào giống nhau luôn cho kết quả xếp cặp giống nhau. Thư viện không chứa mã unsafe và không xử lý tên kỳ thủ.
- **Hỗ trợ trọng tài.** Cung cấp ưu tiên màu quân và tình trạng trôi nhóm của từng kỳ thủ để kiểm tra, đồng thời tạo dữ liệu TRF cho các chương trình xếp cặp khác.
- **Giấy phép.** Apache License 2.0, cho phép sử dụng thương mại.

## 2. Hiệu năng

So sánh với bbpPairings trên máy ảo Linux x86-64 (Intel Xeon, 2.1 GHz, dùng một nhân), qua 51 vòng với 64 đến 2000 kỳ thủ (với 2000 là 4 vòng đầu). Kết quả ghép cặp giống hệt nhau ở cả 51 vòng và engine này nhanh hơn ở mọi vòng. Ở vòng chậm nhất của mỗi quy mô, mức tăng tốc từ 2.9 đến 7.3. Bộ nhớ đỉnh thấp hơn ở mọi quy mô: 19.7 MB so với 129.9 MB với 1000 kỳ thủ, và 58.8 MB so với 335.7 MB với 2000.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Thời gian mỗi vòng với 1000 kỳ thủ, tính bằng giây" width="840">
</picture>

*Hình 1. Thời gian mỗi vòng với 1000 kỳ thủ, tính bằng giây*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Tổng thời gian xếp cặp của giải 11 vòng với 1000 kỳ thủ" width="840">
</picture>

*Hình 2. Tổng thời gian xếp cặp của giải 11 vòng với 1000 kỳ thủ*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Mức tăng tốc so với bbpPairings ở vòng chậm nhất, theo số kỳ thủ" width="840">
</picture>

*Hình 3. Mức tăng tốc so với bbpPairings ở vòng chậm nhất, theo số kỳ thủ*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Mức tăng tốc so với bbpPairings ở vòng đầu tiên, theo số kỳ thủ" width="840">
</picture>

*Hình 4. Mức tăng tốc so với bbpPairings ở vòng đầu tiên, theo số kỳ thủ*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="Bộ nhớ đỉnh (MB) theo số kỳ thủ" width="840">
</picture>

*Hình 5. Bộ nhớ đỉnh (MB) theo số kỳ thủ*

## 3. Kiểm chứng

- **So sánh với bbpPairings**, engine C++ mã nguồn mở mà engine này được chuyển từ đó: 9999 giải mô phỏng, 63538 vòng; mọi cặp đấu và màu quân giống hệt.
- **Bộ kiểm thử công bố**: 498 trường hợp kèm kết quả ghép cặp mong đợi; 486 trường hợp (tối đa 12 kỳ thủ) được đối chiếu với trình kiểm tra luật và bbpPairings, 12 trường hợp lớn hơn với bbpPairings.
- **Kiểm tra độc lập**: chương trình viết theo văn bản luật, không dùng chung mã với engine; 60000 giải từ 2 đến 12 kỳ thủ, 268472 vòng, không có sai khác.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Tỷ lệ vòng có kết quả ghép cặp giống hệt: so với bbpPairings (trái) và với trình kiểm tra luật (phải)" width="840">
</picture>

*Hình 6. Tỷ lệ vòng có kết quả ghép cặp giống hệt: so với bbpPairings (trái) và với trình kiểm tra luật (phải)*

Công cụ này chưa được FIDE công nhận hoặc chứng nhận.

## Tài liệu tham khảo

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[Tài liệu đầy đủ (bằng tiếng Anh)](../../README.md)
