# Feature Specification: Xuất ảnh để chia sẻ

**Feature Branch**: `007-export-to-share`

**Created**: 2026-12-28

**Status**: Approved 2026-12-28 (người dùng giao quyền tự duyệt)

**Input**: Phần xuất của RapidRAW (đổi cỡ, giữ hoặc bỏ thông tin chụp, nhớ lần xuất trước), theo yêu cầu của người dùng: "phải đảm bảo các tính năng hữu ích và phù hợp với người mới bắt đầu". RapidRAW có nhiều loại file, độ nén, hệ màu và chữ chìm. Đợt này chỉ hỏi ảnh dùng để làm gì.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Chọn cỡ theo việc sẽ làm (Priority: P1)

Ảnh 24 megapixel nặng, gửi chậm, và mạng xã hội tự thu nhỏ theo cách của họ. Tôi chọn ảnh để làm gì, app lo cỡ.

**Why this priority**: Ảnh nào chỉnh xong cũng phải xuất, và phần lớn là để đăng hoặc gửi.

**Independent Test**: Chọn "Đăng mạng" rồi xuất: file mới có cạnh dài 2048 điểm ảnh.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** ảnh đang mở, **When** tôi chọn "Đăng mạng" hoặc "Gửi nhanh" rồi xuất, **Then** ảnh xuất có cạnh dài 2048 hoặc 1280 điểm ảnh, đúng tỷ lệ và màu của bản xem
2. **US1/AC2** **Given** đang chọn cỡ nhỏ, **When** tôi nhìn nút xuất, **Then** nút nói rõ cỡ đó, để tôi không vô ý xuất ảnh nhỏ
3. **US1/AC3** **Given** tôi đã chọn một cỡ, **When** tôi mở lại app, **Then** lựa chọn vẫn còn

---

### User Story 2 - Không kèm thông tin chụp (Priority: P2)

Tôi đăng ảnh công khai và không muốn người lạ biết ngày giờ chụp hay máy của tôi.

**Why this priority**: Riêng tư, nhưng vị trí vốn đã không bao giờ được ghi vào ảnh xuất.

**Independent Test**: Tắt "Kèm thông tin chụp" rồi xuất: file không còn ngày chụp và tên máy.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** đã tắt "Kèm thông tin chụp", **When** tôi xuất, **Then** file không có thông tin chụp nào, và ảnh gốc giữ nguyên

### Edge Cases

- **EC1** Ảnh vốn nhỏ hơn cỡ đã chọn: giữ cỡ của nó, không phóng to
- **EC2** Xuất cả bộ: mọi ảnh cùng cỡ và cùng lựa chọn thông tin
- **EC3** Cài đặt cũ chưa có phần này, hoặc có cỡ mà bản này không biết: dùng cỡ đầy đủ, không mất cài đặt khác

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Khi chưa chọn gì, ảnh xuất PHẢI giống hệt trước đây: cỡ đầy đủ, kèm thông tin chụp
- **FR-002**: Vị trí chụp KHÔNG BAO GIỜ được ghi vào ảnh xuất
- **FR-003**: Mọi lựa chọn PHẢI làm được bằng bàn phím, có tiếng Việt và tiếng Anh

### Key Entities

- **Cách xuất**: cỡ (đầy đủ, đăng mạng, gửi nhanh) và có kèm thông tin chụp hay không

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Ảnh 24 megapixel xuất cỡ "Gửi nhanh" nặng dưới 1 MB
- **SC-002**: Xuất cỡ nhỏ không chậm hơn xuất cỡ đầy đủ

## Out of Scope

- Loại file khác JPEG, tự nhập cỡ hay độ nén, chữ chìm, viền ảnh
