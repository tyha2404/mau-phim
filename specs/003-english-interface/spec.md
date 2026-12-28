# Feature Specification: Giao diện tiếng Anh và tiếng Việt

**Feature Branch**: `003-english-interface`

**Created**: 2026-12-27

**Status**: Approved 2026-12-27

**Input**: User description: "biến dự án hiện tại thành Opensource tương tự https://github.com/CyberTimon/RapidRAW" và lựa chọn "Việt và Anh: app theo ngôn ngữ của máy và đổi được; README có cả hai"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Dùng app bằng ngôn ngữ của mình (Priority: P1)

Một người không biết tiếng Việt mở app lần đầu và hiểu ngay phải làm gì. Tôi mở app trên máy tiếng Việt thì thấy tiếng Việt như trước.

**Why this priority**: Khi mở mã nguồn, người nước ngoài không dùng được app nếu chỉ có tiếng Việt.

**Independent Test**: Mở app trên máy đặt tiếng Anh, làm trọn một ảnh từ mở thư mục tới xuất, không gặp chữ tiếng Việt nào ngoài tên app.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** máy đặt tiếng Việt là ngôn ngữ đầu tiên, **When** tôi mở app, **Then** app hiện tiếng Việt
2. **US1/AC2** **Given** máy đặt ngôn ngữ khác, **When** tôi mở app, **Then** app hiện tiếng Anh
3. **US1/AC3** **Given** app đang ở tiếng Anh, **When** tôi chỉnh ảnh, xuất ảnh hoặc gặp lỗi, **Then** nút, menu, chú thích, thông báo, câu lỗi và thông báo của macOS đều bằng tiếng Anh
4. **US1/AC4** **Given** app đang ở tiếng Anh, **When** AI chỉnh ảnh, **Then** lý do của AI cũng bằng tiếng Anh

---

### User Story 2 - Tự chọn ngôn ngữ (Priority: P2)

Tôi dùng máy tiếng Anh nhưng muốn app bằng tiếng Việt.

**Why this priority**: Nhiều người Việt để máy tiếng Anh, nhưng họ vẫn dùng được app trước khi có phần này.

**Independent Test**: Đổi ngôn ngữ trong menu, đóng rồi mở lại app.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** app đang mở, **When** tôi chọn ngôn ngữ khác trong menu của app, **Then** mọi chữ đổi ngay, ảnh đang mở và bản chỉnh không đổi
2. **US2/AC2** **Given** tôi đã chọn một ngôn ngữ, **When** tôi mở lại app, **Then** app giữ lựa chọn đó, kể cả khi ngôn ngữ của máy khác
3. **US2/AC3** **Given** tôi chọn "Theo máy", **When** tôi mở lại app, **Then** app theo ngôn ngữ của máy như lần đầu
4. **US2/AC4** **Given** tôi không để ý thanh menu, **When** tôi nhìn cuối dải ảnh hoặc màn hình chọn thư mục, **Then** có hai nút Tiếng Việt và English, bấm một lần là đổi (thêm 2026-12-28 theo yêu cầu của người dùng)

### Edge Cases

- **EC1** Câu tiếng Anh dài hơn tiếng Việt: ở cửa sổ 960×640 không nút nào bị đẩy ra ngoài, chữ được rút gọn hoặc xuống dòng
- **EC2** Đổi ngôn ngữ khi đang xuất hoặc đang chờ AI: việc đó chạy tiếp, thông báo sau đó dùng ngôn ngữ mới
- **EC3** File cài đặt của bản trước chưa có ngôn ngữ: app theo máy, và giữ nguyên thư mục cùng việc đã đồng ý dùng AI
- **EC4** Số: tiếng Việt dùng dấu phẩy thập phân, tiếng Anh dùng dấu chấm; số nhiều tiếng Anh đúng ("1 photo", "3 photos")

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Mỗi câu chữ trong app PHẢI có cả hai ngôn ngữ; thiếu một bản dịch thì kiểm tra tự động phải báo lỗi
- **FR-002**: Câu chữ tiếng Anh PHẢI viết cho người mới chỉnh ảnh, như bản tiếng Việt: mỗi thanh có một câu giúp ngắn
- **FR-003**: Câu chữ tiếng Việt hiện có PHẢI giữ nguyên
- **FR-004**: Tên app và tên màu phim PHẢI giống nhau ở cả hai ngôn ngữ

### Key Entities

- **Ngôn ngữ**: Theo máy, Tiếng Việt hoặc English; được nhớ trong cài đặt

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% câu chữ người dùng nhìn thấy có đủ hai ngôn ngữ
- **SC-002**: Đổi ngôn ngữ có hiệu lực trong dưới 0,2 giây, không phải mở lại app

## Assumptions

- Bản dịch tiếng Anh do AI viết, người dùng duyệt lại khi thử
- Bản mô tả và lý do AI đã lưu trong ảnh cũ giữ ngôn ngữ lúc nó được viết
- Chú thích trong code vẫn bằng tiếng Việt
- **Chưa làm ở bản này**: ngôn ngữ thứ ba

## Checks *(mandatory)*

- **Data and permissions**: Chỉ thêm một mục trong file cài đặt. Không gửi thêm gì tới AI ngoài yêu cầu trả lời bằng ngôn ngữ nào
- **States**: Mọi trạng thái trống, đang tải và lỗi của spec 001 và 002 có đủ hai ngôn ngữ (US1/AC3)
- **Compatibility**: Cài đặt và bản chỉnh cũ mở được ngay (EC3)
