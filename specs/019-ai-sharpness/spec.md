# Feature Specification: App và AI cùng chấm nét

**Feature Branch**: `018-bulk-cull` · **Created**: 2027-01-02 · **Status**: Duyệt (người dùng chốt bảng kết hợp và dặn làm thẳng tới code)

**Input**: "Tôi muốn kết hợp cả App và AI" để chấm ảnh nét hay không nét.

## User Scenarios & Testing

### User Story 1 - Hỏi AI thêm ý kiến về các loạt (Priority: P1)

Người dùng chỉ bấm một nút "Tìm ảnh nét nhất". App đo trên máy, rồi hỏi đồng ý lần đầu và gửi phần cắt quanh chỗ lấy nét của từng loạt cho Claude, và kết hợp câu trả lời với nhãn của app.

**Independent Test**: thư mục có một loạt; bấm "Tìm ảnh nét nhất", đồng ý; nhãn đổi theo bảng và có lý do của AI.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** đã có nhãn và có loạt, **When** bấm "Tìm ảnh nét nhất" và đồng ý, **Then** tấm app ghi "Kém nét" mà AI thấy nét thành "Tương tự", và nút "Loại" không đụng tới nó
2. **US1/AC2** **Given** AI thấy một tấm mờ hẳn mà app không ghi kém, **When** có câu trả lời, **Then** tấm đó thành "Kém nét", tấm khác thành "Nét nhất", và lý do của AI hiện cạnh ảnh
3. **US1/AC3** **Given** AI thấy hơi mờ một tấm app coi là nét, **When** có câu trả lời, **Then** nhãn giữ nguyên, chỉ hiện lý do của AI
4. **US1/AC4** **Given** chưa đồng ý lần nào, **When** bấm nút rồi chọn "Không gửi", **Then** không có gì được gửi, có nhãn của app, và nút vẫn còn để bấm lại

### User Story 2 - Không hỏi lại điều đã hỏi (Priority: P2)

**Acceptance Scenarios**:

1. **US2/AC1** **Given** đã hỏi AI, **When** mở lại thư mục, **Then** nhãn kết hợp và lý do còn đó, không gửi gì, và không còn nút tìm
2. **US2/AC2** **Given** một ảnh bị thay đổi sau khi hỏi, **When** xem tiếp, **Then** chỉ loạt có ảnh đó được hỏi lại, không cần bấm thêm

### User Story 3 - Dừng được, lỗi không làm mất gì (Priority: P2)

**Acceptance Scenarios**:

1. **US3/AC1** **Given** đang hỏi, **When** bấm "Thôi", **Then** không gửi loạt tiếp theo, câu trả lời đã có được giữ
2. **US3/AC2** **Given** Claude lỗi (chưa cài, chưa đăng nhập, quá giờ, trả lời hỏng), **When** đang hỏi, **Then** dừng, nhãn của app giữ nguyên, báo việc nên làm và có "Thử lại" chỉ hỏi phần còn thiếu

### User Story 4 - Tìm lại khi muốn (P2)

Tìm xong rồi vẫn tìm lại được: app đo lại cả thư mục và hỏi lại AI mọi loạt. Người dùng yêu cầu ngày 2027-01-02.

**Acceptance Scenarios**:

1. **US4/AC1** **Given** đã tìm và đã hỏi AI xong, **When** bấm "Tìm lại", **Then** mỗi loạt được hỏi lại và nhãn theo câu trả lời mới
2. **US4/AC2** **Given** một ảnh đổi nội dung mà kích thước và giờ sửa giữ nguyên, **When** tìm lại, **Then** ảnh được đo lại thay vì lấy kết quả đã nhớ

### Edge Cases

- **EC1** Loạt hơn 8 tấm: chia thành nhiều lần hỏi
- **EC2** CR2 và JPG cùng tên: gửi một file, ý kiến áp cho cả hai
- **EC3** Câu trả lời không đủ số ảnh: coi là lỗi, không ghép nhầm ý kiến cho ảnh khác
- **EC4** Phần gửi đi không mang ngày chụp, máy ảnh, vị trí
- **EC5** Sang thư mục khác giữa chừng: dừng, không áp nhãn cũ vào thư mục mới
- **EC6**: Bấm "Thôi" khi đang tìm lại: nhãn và ý kiến cũ còn nguyên, không gửi gì.
- **EC7**: AI lỗi khi tìm lại: ý kiến cũ còn nguyên, và nút "Tìm ảnh nét nhất" hỏi lại phần còn thiếu.

## Requirements

- **FR-001**: Một nút cho cả app và AI. Không ảnh nào được gửi đi khi người dùng chưa bấm; lần đầu phải đồng ý riêng, vì lần này gửi phần cắt ở độ phân giải thật
- **FR-002**: Chỉ gửi ảnh thuộc loạt; ảnh đứng riêng vẫn do app tự đo
- **FR-003**: Kết hợp: AI thấy nét thì xoá "Kém nét"/"Có thể mờ" thành "Tương tự"; AI thấy mờ hẳn thì tấm app coi là nét thành "Kém nét"; các trường hợp khác giữ nhãn app
- **FR-004**: Loạt mất tấm "Nét nhất" vì AI thì tấm nét nhất còn lại được chọn
- **FR-005**: Ý kiến của AI được nhớ cùng phần đã xem, mất đi khi file đổi
- **FR-006**: AI chỉ gợi ý; không tự đánh dấu, không dọn ảnh

## Success Criteria

- **SC-001**: Không ảnh nào được người dùng thấy là nét bị nút "Loại" đụng tới khi AI đã thấy nó nét
- **SC-002**: Thư mục 23 loạt hỏi xong trong dưới 5 phút

## Assumptions

- Bảng chốt không nói tới "app: Có thể mờ, AI: nét": làm như "Kém nét", tức thành "Tương tự"
- Thử ngày 2027-01-02 trên 14 ảnh: AI bắt mờ rõ và nét vào nền, nhưng bắt rung nhẹ thất thường, nên AI không thay phép đo của app
