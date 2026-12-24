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

Công cụ mã nguồn mở xếp cặp giải cờ vua theo hệ Thụy Sĩ Hà Lan của FIDE. Nó quyết định ai gặp ai; nó không chơi cờ.

## Điểm mạnh

- **Tối ưu chính xác, không phải thử sai.** Các tiêu chí của hệ Hà Lan được mã hóa theo đúng thứ tự ưu tiên chính thức thành một trọng số cho mỗi cặp có thể có; phép ghép cặp trọng số lớn nhất cho ra vòng đấu tốt nhất.
- **Nhanh.** Thuật toán Edmonds gia tăng tiếp tục từ lời giải trước thay vì làm lại từ đầu. Theo phép đo của chúng tôi, vòng chậm nhất nhanh hơn bbpPairings từ 2.6 đến 8 lần: 5.9 giây so với 49 giây với 1000 kỳ thủ.
- **Chạy ở mọi nơi.** Thuần Rust, không phụ thuộc thư viện nào. Cùng một mã nguồn chạy trong ứng dụng máy tính và, dưới dạng WebAssembly, trong trình duyệt. Mọi tính toán đều tại chỗ, không cần máy chủ.
- **Dành cho giải đấu thật.** Tăng tốc Baku, vắng mặt, miễn đấu, cặp bị cấm và các hệ điểm như 3/1/0.

**Số giây mỗi vòng với 1000 kỳ thủ (thấp hơn là tốt hơn)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Số giây mỗi vòng với 1000 kỳ thủ (thấp hơn là tốt hơn)" width="840">
</picture>

**Vòng chậm nhất: nhanh hơn bbpPairings bao nhiêu lần, theo số kỳ thủ**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Vòng chậm nhất: nhanh hơn bbpPairings bao nhiêu lần, theo số kỳ thủ" width="840">
</picture>

## Được kiểm thử so với gì

- **bbpPairings**, công cụ C++ mã nguồn mở mà nó được chuyển từ đó sang: 4000 giải mô phỏng, 25381 vòng, mọi cặp và màu quân đều giống hệt.
- **Các ca kiểm thử hệ Hà Lan công bố cùng bbpPairings**: đều đạt.
- **Chương trình kiểm tra độc lập của bbpPairings**: 1935 giải ngẫu nhiên, 15482 vòng, không có khác biệt.

Công cụ này không được FIDE công nhận hay chứng nhận.

[Tài liệu đầy đủ (tiếng Anh)](../../README.md)
