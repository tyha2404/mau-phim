# Implementation Plan: Chỉnh màu nâng cao và bố cục

**Branch**: `004-colour-and-crop` | **Date**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-27 (người dùng giao quyền tự duyệt)

## Summary

Thêm thông số mới vào `Params` với mặc định "không đổi gì", và chia việc dựng ảnh thành hai bước: **chuẩn bị** (cắt, xoay, khử nhiễu: đổi điểm ảnh, được giữ lại trong bộ nhớ) và **rửa** (tone, màu, nét, rõ, tối góc, hạt). Kéo thanh màu chỉ chạy lại bước rửa. Cắt ảnh là một chế độ riêng của cửa sổ; kết quả vào lịch sử như một bước.

## Technical Context

**Language/Version**: Rust, edition 2024, toolchain 1.100

**Primary Dependencies**: không thêm. Công thức tự viết, không chép code của RapidRAW

**Storage**: `.mauphim/<ảnh>.json` có thêm trường, chỉ ghi khi khác mặc định; `looks/<mã>.json` trong thư mục dữ liệu của app cho kiểu chỉnh

**Testing**: `cargo test`; test giao diện trong cửa sổ test của GPUI

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: kéo thanh dưới 0,1 giây mỗi lần đổi; xuất 24 MP dưới 8 giây

**Constraints**: bộ nhớ dưới 1,5 GB với ảnh 24 MP; dùng được ở 960×640; bản xem trước khớp ảnh xuất

**Scale/Scope**: 5 story, khoảng 35 thông số mới

## Constitution Check

- **Spec First**: đạt. Spec duyệt 2026-12-27.
- **Test First**: đạt, đủ ba mức.
- **Safe by Default**: đạt. File có thông số mới mang `version: 2` nên app cũ không ghi đè; file kiểu nhập vào được đưa về giới hạn trước khi dùng.

## Design

### Thông số

| Trường | Kiểu | Mặc định |
|---|---|---|
| `crop` | `turns` 0..3, `flip`, `angle` −45..45, khung `x y w h` theo 0..1 của ảnh đã xoay | cả ảnh |
| `mixer` | 8 màu × (sắc, đậm, sáng) −100..100 | 0 |
| `curves` | 4 kênh, mỗi kênh danh sách điểm; rỗng là thẳng | rỗng |
| `noise`, `sharpness`, `clarity` | 0..100, 0..100, −100..100 | 0 |
| `vignette` | −100..100, dương là tối | 0 |

Khung cắt thuộc riêng từng ảnh: dán kiểu, áp cho nhiều ảnh, kiểu đã lưu và AI đều giữ khung của ảnh nhận. AI chỉ đổi màu phim và chín thanh nó biết.

### Dựng ảnh

1. **Cắt**: lấy mẫu Catmull-Rom khi có góc nghiêng, chép thẳng khi không.
2. **Khử nhiễu**: lọc có dẫn hướng (guided filter) trên độ sáng với cửa sổ nhỏ, trên màu với cửa sổ lớn. Chạy theo dải ngang nên không tốn thêm nhiều bộ nhớ.
3. **Tone**: như cũ, rồi đường cong. **Màu**: từng màu, rồi phim, rồi độ đậm. Từng màu đứng trước phim, nên với Acros nó đổi độ sáng của màu đó (EC7).
4. **Rõ**: so với nền làm mượt giữ cạnh, tính ở cỡ nhỏ. **Nét**: unsharp trên độ sáng, có giới hạn để không ra viền.
5. **Tối góc** theo khung đã cắt, rồi **hạt**.

Cỡ của mọi bộ lọc tính theo cạnh dài của ảnh chưa cắt, để cắt không làm đổi độ nét. `Service` giữ kết quả của bước 1 và 2.

### Giao diện

- Nút **Cắt và xoay** (C) dưới tên màu phim. Trong chế độ cắt, bảng bên phải chỉ có việc cắt; Enter là xong, Esc là bỏ. Đổi ảnh, xuất hay nhờ AI khi đang cắt thì khung được nhận trước.
- "Nâng cao" có sáu thanh cũ, rồi bốn nhóm gập: Từng màu, Đường cong, Nét và nhiễu, Biểu đồ. Nhóm có thay đổi ghi "đã chỉnh".
- "Kiểu của tôi" là một nhóm gập riêng dưới "Nâng cao".
- J bật cảnh báo cháy sáng: đỏ là trắng tinh, xanh là đen kịt; được vẽ vào bản xem, không vào ảnh xuất.

## Project Structure

```text
crates/core/src/crop.rs       # khung cắt và lấy mẫu
crates/core/src/detail.rs     # khử nhiễu, rõ, nét
crates/core/src/curves.rs     # đường cong qua các điểm
crates/core/src/looks.rs      # kiểu chỉnh đã lưu
crates/app/src/crop_view.rs   # chế độ cắt
crates/app/src/curve_view.rs  # ô đường cong
crates/app/src/light.rs       # biểu đồ và cảnh báo
crates/app/src/looks_panel.rs
crates/app/src/{crop,colour,looks}_ui_tests.rs
```

**Structure Decision**: phần tính toán ở `core`, phần giữ kết quả ở `service`, không thêm crate.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| US1 main path, US1/AC1, US1/AC2, US1/AC5, US1/AC6, US1/AC7 | e2e | @app | crates/app/src/crop_ui_tests.rs | – |
| US1/AC3, EC3 | unit | @rust | crates/core/src/crop.rs | – |
| US1/AC4 | unit | @rust | crates/core/src/crop.rs | – |
| US2 main path, US2/AC1, US2/AC3, US2/AC4, US2/AC5 | e2e | @app | crates/app/src/colour_ui_tests.rs | – |
| US2/AC2, EC7 | unit | @rust | crates/core/src/film.rs | – |
| US2/AC3 | unit | @rust | crates/core/src/curves.rs | – |
| US3 main path | e2e | @app | crates/app/src/colour_ui_tests.rs | – |
| US3/AC1, US3/AC2 | unit | @rust | crates/core/src/detail.rs | – |
| US3/AC3 | unit | @rust | crates/core/src/develop.rs | – |
| US3/AC4 | integration | @rust | crates/service/tests/pixels.rs | – |
| US4 main path, US4/AC1, US4/AC2 | e2e | @app | crates/app/src/colour_ui_tests.rs | – |
| US5 main path, US5/AC1, US5/AC2, US5/AC3, US5/AC4 | e2e | @app | crates/app/src/looks_ui_tests.rs | – |
| EC1, EC2 | integration | @rust | crates/service/tests/compat.rs | – |
| EC4 | e2e | @app | crates/app/src/crop_ui_tests.rs | claude giả |
| EC5, EC6 | e2e | @app | crates/app/src/crop_ui_tests.rs | – |
| EC8 | unit | @rust | crates/core/src/looks.rs | – |
| EC9 | e2e | @app | crates/app/src/colour_ui_tests.rs | – |
| EC10 | integration | @rust | crates/service/tests/speed.rs | ảnh mẫu, bản release |
