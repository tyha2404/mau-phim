# Implementation Plan: Sửa ống kính

**Branch**: `015-lens-correction` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-29 (gồm EC5 mới, làm tới xong)

## Summary

Thêm nút "Sửa ống kính" trong mục Chi tiết cho lens EF-M 15-45mm trên EOS M3: nắn đường cong, làm sáng góc và bớt viền màu theo số đo của Lensfun, bỏ qua phần máy ảnh đã sửa. Việc nắn gộp vào bước cắt, nên ảnh chỉ được lấy mẫu một lần.

## Technical Context

**Language/Version**: Rust, edition 2024, theo `rust-toolchain.toml`

**Primary Dependencies**: không thêm; dùng `kamadak-exif`, `serde_json`, `rayon` đã có

**Storage**: thêm một trường vào bản chỉnh và kiểu đã lưu (`data-model.md`)

**Testing**: suite `@rust` (unit, integration) và `@app` (e2e trong cửa sổ test GPUI)

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: bật nút thấy kết quả dưới 0,5 giây với ảnh 24 MP; kéo thanh khi đang bật dưới 0,1 giây

**Constraints**: chạy không cần mạng; dùng được ở 960×640; mọi câu có hai ngôn ngữ; ảnh chỉnh bằng bản cũ không đổi một điểm ảnh nào

**Scale/Scope**: một lens, một máy ảnh

## Constitution Check

- **I. Spec First**: spec đã duyệt. EC5 phải viết lại vì bản đầu đòi điều không làm được (research R5); người dùng duyệt cùng kế hoạch này.
- **II. Test First**: đạt, đủ ba cấp test và mỗi story có e2e.
- **III. Safe by Default**: đạt. MakerNote là dữ liệu từ ngoài nên mọi vị trí đều được kiểm tra giới hạn; hỏng thì coi như không có. Không gửi gì ra mạng.

Sau thiết kế: không đổi.

## Design

- `crates/core/src/lens.rs` (mới): đọc số đo, nội suy, `Fix::source(kênh, điểm)` từ ảnh đã sửa về ảnh gốc, chiều ngược lại bằng chia đôi khoảng, `Fix::light(điểm)` cho tối góc, và `help(...)` quyết định ảnh có sửa được không.
- `crates/core/src/photo.rs`: `Photo` mang `lens: Option<Fix>`. `open` coi RAW là chưa sửa gì; `open_small` coi bản JPEG trong RAW như JPEG. Tính theo tâm nên xoay ảnh không ảnh hưởng (EC6).
- `crates/core/src/crop.rs`: `cut` và `Map` nhận thêm `Option<&Fix>`. Không có `Fix` thì chạy đúng đường cũ (FR-002). JPEG chỉ cần một lần lấy mẫu mỗi điểm; RAW cần ba vì mỗi kênh lệch khác nhau.
- `crates/core/src/{edits,looks}.rs`: trường `lens` và số phiên bản. `with_look` chép nó, `with_suggested` giữ nguyên.
- `crates/service/src/lib.rs`: thêm `lens` vào khoá của các bản lưu tạm; bỏ đường tắt "không cắt" khi đang sửa; `colour_at`, `auto_tone`, `auto_level` và ảnh gửi AI dùng cùng ảnh đã sửa mà người dùng đang thấy. `Opened` thêm `lens_help`.
- `crates/app/src/lens_view.rs` (mới): nút trong mục Chi tiết, nằm ngoài các nhóm gập để mở mục là thấy (US1/AC1), kèm tên lens và câu nói sẽ sửa gì; bị khoá kèm lý do theo bảng trong `data-model.md`. Đổi qua đường chỉnh sửa chung nên hoàn tác, đặt lại, tự lưu và xem ảnh gốc chạy sẵn.
- `crates/app/src/{areas_view,heal_view}.rs`: `Map` nhận `Fix` của ảnh đang mở, nên bấm và tay nắm vẫn trúng vật.
- Giấy phép: thêm Lensfun vào `scripts/third-party-licenses.py`, `THIRD_PARTY_LICENSES.txt` và README.

Câu chữ dự kiến:

| Lúc | Tiếng Việt | Tiếng Anh |
|---|---|---|
| JPEG | Làm thẳng đường bị cong ở rìa ảnh. Máy ảnh đã sửa góc tối và viền màu. | Straightens lines that bend near the edges. The camera already fixed dark corners and colour fringes. |
| RAW | Làm thẳng đường bị cong, làm sáng bốn góc và bớt viền màu. | Straightens bent lines, brightens the corners and reduces colour fringes. |
| EC1 | Chưa có số đo cho ống kính này. | There are no measurements for this lens yet. |
| EC4 | Máy ảnh đã sửa ống kính cho ảnh này rồi. | The camera already corrected the lens in this photo. |
| EC8 | Ảnh này đã bị cắt hoặc đổi cỡ, nên không sửa ống kính được. Hãy dùng ảnh gốc từ máy. | This photo was cropped or resized, so the lens cannot be corrected. Use the original from the camera. |

## Project Structure

```text
crates/core/data/ef-m-15-45.json
crates/core/src/lens.rs
crates/core/src/{photo,crop,develop,edits,looks,areas}.rs
crates/core/tests/lens.rs
crates/service/src/lib.rs, crates/service/tests/{lens,speed}.rs
crates/app/src/lens_view.rs, crates/app/src/lens_ui_tests.rs
crates/app/src/{sliders,tools,areas_view,heal_view,workspace,test_support}.rs
scripts/third-party-licenses.py, THIRD_PARTY_LICENSES.txt
```

**Structure Decision**: giữ ba crate, thêm một file ở core và một ở app.

## Test Strategy *(mandatory)*

Ảnh thử là JPEG tự tạo cỡ 720×480 (một cỡ thật của M3, nên nhanh), có thông tin chụp và MakerNote như máy ghi, và bị làm méo bằng công thức viết riêng trong test. Ảnh RAW thử là bản sao tạm của `samples/m3.CR2` được ghi thêm tên lens, tiêu cự và khẩu độ.

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| EC2 nội suy không nhảy; đi ngược về đúng chỗ; không lấy mẫu ngoài ảnh | unit | @rust | crates/core/src/lens.rs | – |
| EC1, EC3, EC4, EC8 chọn phần cần sửa; MakerNote hỏng không làm app dừng | unit | @rust | crates/core/src/lens.rs | – |
| Số phiên bản 6 và 3; bản chỉnh không bật thì ghi như cũ | unit | @rust | crates/core/src/edits.rs, looks.rs | – |
| US1/AC2 lưới thẳng lại (SC-001), EC6 ảnh xoay dọc | integration | @rust | crates/core/tests/lens.rs | – |
| US2/AC1 góc sáng đều (SC-002) và bớt viền màu trên ảnh thử; US2/AC2 góc JPEG giữ nguyên; US2/AC3 | integration | @rust | crates/core/tests/lens.rs | – |
| US1/AC3 bản xem, 100% và file xuất khớp nhau; US1/AC5 mỗi ảnh theo tiêu cự của nó; EC5; EC7 | integration | @rust | crates/service/tests/lens.rs | – |
| US2/AC1 đường đi của RAW: sửa cả ba phần | integration | @rust | crates/service/tests/lens.rs | `samples/m3.CR2` |
| US1 main path, US1/AC1, US1/AC2, US1/AC3, US1/AC4, US1/AC5, EC5, EC7 | e2e | @app | crates/app/src/lens_ui_tests.rs | – |
| US2 main path, US2/AC1, US2/AC2, US2/AC3 | e2e | @app | crates/app/src/lens_ui_tests.rs | `samples/m3.CR2` |
| EC1, EC4, EC8 nút khoá kèm lý do, vừa ở 960×640 | e2e | @app | crates/app/src/lens_ui_tests.rs | – |

Làm tay: SC-003 đo bằng `speed.rs`, SC-004 người dùng xem trên ảnh thật.

## Complexity Tracking

Không có.
