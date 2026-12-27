# Feature Specification: Tự chỉnh và tự làm thẳng

**Feature Branch**: `008-auto-fix`

**Created**: 2026-12-28

**Status**: Approved 2026-12-28 (người dùng giao quyền tự duyệt)

**Input**: Hai nút "auto" của RapidRAW (auto adjust, auto-straighten), theo yêu cầu của người dùng: "phải đảm bảo các tính năng hữu ích và phù hợp với người mới bắt đầu". Khác với nhờ AI: chạy ngay trên máy, không gửi ảnh đi, không tốn lượt dùng.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Một nút cho điểm bắt đầu tốt (Priority: P1)

Ảnh hơi tối, hơi ám màu và tôi chưa biết kéo thanh nào. Tôi bấm "Tự chỉnh", thấy ảnh cân lại và thấy các thanh nào đã đổi để học theo.

**Why this priority**: Đây là bước đầu của mọi ảnh, và người mới kẹt nhiều nhất ở đây.

**Independent Test**: Mở ảnh tối, bấm "Tự chỉnh": ảnh sáng lên, thanh Sáng đổi, ⌘Z đưa về như cũ.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** ảnh bị tối hoặc bị cháy, **When** tôi bấm "Tự chỉnh", **Then** ảnh về độ sáng vừa mắt trong chưa tới một giây, không cần mạng, và các thanh hiện đúng số đã đổi
2. **US1/AC2** **Given** ảnh đã có màu phim, khung cắt và vùng, **When** tôi tự chỉnh, **Then** những thứ đó giữ nguyên
3. **US1/AC3** **Given** vừa tự chỉnh, **When** tôi bấm ⌘Z, **Then** mọi thanh về như trước, một bước là đủ
4. **US1/AC4** **Given** ảnh đã cân, **When** tôi tự chỉnh, **Then** app nói ảnh không cần chỉnh thêm thay vì đổi cho có

---

### User Story 2 - Chân trời thẳng lại (Priority: P1)

Ảnh biển bị nghiêng. Tôi bấm một nút, khỏi phải dò từng nửa độ.

**Why this priority**: Nghiêng nhẹ là lỗi hay gặp nhất khi chụp tay, và kéo thanh cho đúng thì khó.

**Independent Test**: Mở ảnh nghiêng 3 độ, bấm "Tự làm thẳng": thanh Làm thẳng về khoảng 3 độ theo chiều ngược lại.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** đang cắt một ảnh nghiêng, **When** tôi bấm "Tự làm thẳng", **Then** đường ngang hoặc dọc rõ nhất trở nên thẳng, sai dưới nửa độ, và khung tự thu lại cho vừa
2. **US2/AC2** **Given** ảnh không có đường nào rõ, **When** tôi bấm, **Then** ảnh giữ nguyên và app nói vì sao, kèm cách tự kéo

### Edge Cases

- **EC1** Ảnh đêm, ảnh tuyết, ảnh toàn đen hoặc toàn trắng: chỉ đổi vừa phải, không biến đêm thành ngày, không ra số lạ
- **EC2** Hoàng hôn hoặc đèn vàng: không cố tẩy hết màu ấm
- **EC3** Bấm hai lần liền, hoặc bấm lại sau đó: kết quả như bấm một lần
- **EC4** Ảnh đã xoay 90 độ hoặc lật: vẫn làm thẳng đúng chiều
- **EC5** Đổi sang ảnh khác khi đang tính: không áp nhầm sang ảnh mới
- **EC6** File mất hoặc hỏng khi đang tính: báo lỗi, không đổi gì

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Không được gửi ảnh đi đâu
- **FR-002**: Kết quả PHẢI chỉ dùng các thanh có sẵn, để người dùng thấy và sửa được
- **FR-003**: Hai việc PHẢI làm được bằng bàn phím, có tiếng Việt và tiếng Anh

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Mỗi nút trả kết quả dưới 1 giây với ảnh 24 megapixel đang mở
- **SC-002**: Ảnh nghiêng tới 8 độ có một đường chân trời rõ được làm thẳng với sai số dưới 0,5 độ

## Out of Scope

- Sửa phối cảnh (toà nhà đổ về sau), tự cắt cho bố cục đẹp, tự chỉnh cả bộ ảnh
