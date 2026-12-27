# Feature Specification: Chọn ảnh đẹp sau buổi chụp

**Feature Branch**: `005-choose-photos`

**Created**: 2026-12-28

**Status**: Approved 2026-12-28 (người dùng giao quyền tự duyệt)

**Input**: Người dùng: "khi xong 1 tính năng thì tự dựa vào RapidRAW để làm tiếp tính năng tiếp theo… phải đảm bảo các tính năng hữu ích và phù hợp với người mới bắt đầu". Trước đó người dùng nói sau buổi chụp thường "chọn vài ảnh đẹp nhất".

RapidRAW có chấm 1–5 sao, nhãn màu, lọc và gom nhóm. Người mới chỉ cần trả lời "giữ hay loại", nên ở đây có đúng hai dấu.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Giữ hoặc loại (Priority: P1)

Tôi có 200 ảnh sau một buổi chụp. Tôi xem lần lượt, giữ ảnh đẹp, loại ảnh hỏng, mà không sợ mất ảnh nào.

**Why this priority**: Đây là việc đầu tiên sau mỗi buổi chụp, và app chưa giúp được gì.

**Independent Test**: Đánh dấu vài ảnh bằng phím, đóng app, mở lại vẫn thấy dấu.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** ảnh đang mở, **When** tôi bấm P hoặc nút Giữ, **Then** ảnh có dấu sao trong dải ảnh; bấm lần nữa thì bỏ dấu
2. **US1/AC2** **Given** ảnh đang mở, **When** tôi bấm X hoặc nút Loại, **Then** ảnh trong dải mờ đi và có gạch chéo; file ảnh không bị xoá hay di chuyển
3. **US1/AC3** **Given** nhiều ảnh đang được chọn, **When** tôi bấm P hoặc X, **Then** mọi ảnh đã chọn có cùng dấu
4. **US1/AC4** **Given** các ảnh đã đánh dấu, **When** tôi đóng rồi mở lại app, **Then** các dấu còn nguyên

---

### User Story 2 - Chỉ xem ảnh đã giữ (Priority: P1)

Sau khi chọn, tôi chỉ muốn thấy các ảnh đẹp để chỉnh và xuất.

**Why this priority**: Dấu chỉ có ích khi lọc được theo nó.

**Independent Test**: Giữ 2 trong 5 ảnh, lọc, chọn tất cả và xuất: ra đúng 2 file.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** có ảnh đã giữ và đã loại, **When** tôi chọn Tất cả, Giữ hoặc Loại trên dải ảnh, **Then** dải chỉ có các ảnh đó, kèm số ảnh
2. **US2/AC2** **Given** đang lọc ảnh đã giữ, **When** tôi chọn tất cả rồi xuất, **Then** chỉ các ảnh đang thấy được xuất
3. **US2/AC3** **Given** đang lọc, **When** tôi dùng mũi tên, **Then** tôi chỉ đi qua các ảnh trong bộ lọc

---

### User Story 3 - So hai ảnh cạnh nhau (Priority: P2)

Tôi chụp ba tấm gần giống nhau và muốn giữ tấm đẹp nhất.

**Why this priority**: Khó chọn khi phải nhớ ảnh trước trông thế nào.

**Independent Test**: So ba ảnh giống nhau, chọn một ảnh, giữ nó.

**Acceptance Scenarios**:

1. **US3/AC1** **Given** ảnh đang mở, **When** tôi bấm D hoặc nút So sánh, **Then** ảnh đó ở bên trái, ảnh kế tiếp ở bên phải, cả hai có màu đã chỉnh
2. **US3/AC2** **Given** đang so, **When** tôi bấm ← →, **Then** ảnh bên phải đổi còn ảnh bên trái đứng yên
3. **US3/AC3** **Given** ảnh bên phải đẹp hơn, **When** tôi bấm Enter, **Then** nó sang bên trái và ảnh kế tiếp hiện ở bên phải
4. **US3/AC4** **Given** đang so, **When** tôi bấm Giữ hoặc Loại dưới mỗi ảnh, hoặc P, X cho ảnh bên phải, **Then** đúng ảnh đó được đánh dấu
5. **US3/AC5** **Given** đang so, **When** tôi bấm Esc hoặc D, **Then** ảnh bên trái mở ra để chỉnh

---

### User Story 4 - Ảnh này chụp thế nào (Priority: P3)

Tôi mới học chụp. Tôi muốn thấy tốc độ, khẩu độ, ISO, và biết vì sao ảnh nhiễu hoặc nhoè.

**Why this priority**: Giúp lần sau chụp tốt hơn; không cần cho việc chỉnh ảnh.

**Independent Test**: Mở ảnh có thông tin chụp và đọc dòng giải thích.

**Acceptance Scenarios**:

1. **US4/AC1** **Given** ảnh có thông tin chụp, **When** tôi mở ảnh, **Then** cuối bảng có tốc độ, khẩu độ, ISO và tiêu cự
2. **US4/AC2** **Given** ISO cao hoặc tốc độ quá chậm so với tiêu cự, **When** tôi xem thông tin, **Then** có một câu nói điều đó ảnh hưởng gì và nên thử gì

### Edge Cases

- **EC1** Thư mục khoá ghi: dấu vẫn dùng được tới khi đóng app, và app nói rõ là chưa lưu được
- **EC2** File dấu hỏng thì bắt đầu lại; file của app mới hơn thì không bị ghi đè
- **EC3** Bỏ dấu ảnh đang mở khi đang lọc: ảnh vẫn mở, mũi tên đi tiếp từ đúng chỗ đó
- **EC4** Bộ lọc không có ảnh nào: dải ảnh nói cách đánh dấu, ảnh đang mở vẫn ở đó
- **EC5** Thư mục chỉ có một ảnh, hoặc ảnh bên phải không đọc được: không so được thì nói rõ, không để ô trống
- **EC6** Ảnh không có thông tin chụp: không hiện dòng trống
- **EC7** Đang gõ chữ hoặc đang cắt ảnh: P, X, D không đánh dấu gì

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: App PHẢI không xoá, di chuyển hay sửa file ảnh khi đánh dấu
- **FR-002**: Dấu PHẢI nằm cạnh ảnh như bản chỉnh, để đi theo thư mục
- **FR-003**: Phím mới PHẢI có trong menu và bảng phím tắt
- **FR-004**: Dấu PHẢI phân biệt được mà không cần nhìn màu
- **FR-005**: Mọi câu chữ PHẢI có tiếng Việt và tiếng Anh

### Key Entities

- **Dấu**: giữ hoặc loại, theo tên file trong một thư mục

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Đánh dấu một ảnh hiện trong dải dưới 0,1 giây
- **SC-002**: Ảnh bên phải hiện dưới 1 giây sau khi đổi, với ảnh RAW 24 megapixel
- **SC-003**: Người mới lọc ra và xuất các ảnh đã giữ mà không cần hướng dẫn

## Out of Scope

- Chấm sao, nhãn màu, album, gom ảnh giống nhau, xoá ảnh
- Phóng 100% cả hai ảnh khi so sánh
