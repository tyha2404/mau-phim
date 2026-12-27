# Feature Specification: Chỉnh từng vùng

**Feature Branch**: `006-parts-of-a-photo`

**Created**: 2026-12-28

**Status**: Approved 2026-12-28 (người dùng giao quyền tự duyệt)

**Input**: Lộ trình lấy từ RapidRAW (masks), theo yêu cầu của người dùng: "phải đảm bảo các tính năng hữu ích và phù hợp với người mới bắt đầu". RapidRAW có cọ, dải chuyển, vòng tròn, chọn theo màu và chọn bằng AI. Đợt này làm hai loại dễ hiểu nhất, gọi bằng việc chúng làm được chứ không bằng tên "mask".

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Bấm một nút, một vùng đẹp lên (Priority: P1)

Trời trong ảnh bị nhạt, mặt người bị tối, hoặc tôi muốn mắt người xem vào giữa ảnh. Tôi bấm tên việc đó và thấy kết quả ngay.

**Why this priority**: Đây là lỗi hay gặp nhất mà chỉnh cả ảnh không sửa được: cứu trời thì đất tối theo.

**Independent Test**: Bấm "Trời đậm hơn": phía trên ảnh đổi, phía dưới giữ nguyên.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** ảnh đang mở, **When** tôi bấm "Trời đậm hơn", "Làm sáng một chỗ" hoặc "Tối xung quanh", **Then** ảnh đổi ngay ở vùng đó, phần còn lại giữ nguyên, và ranh giới chuyển dần
2. **US1/AC2** **Given** một vùng đang chọn, **When** tôi kéo Sáng, Ấm / lạnh hoặc Độ đậm màu của vùng, **Then** chỉ vùng đó đổi
3. **US1/AC3** **Given** ảnh có vùng đã chỉnh, **When** tôi xuất, **Then** ảnh xuất giống bản xem

---

### User Story 2 - Đặt vùng đúng chỗ (Priority: P1)

Vùng app đặt sẵn chưa trúng khuôn mặt. Tôi kéo nó tới đúng chỗ.

**Why this priority**: Không dời được thì nút bấm chỉ đúng khi may mắn.

**Independent Test**: Kéo vòng tròn sang góc khác: chỗ sáng đi theo.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** vòng tròn đang hiện, **When** tôi kéo bên trong hoặc kéo vòng, **Then** vùng dời hoặc đổi cỡ, ảnh đổi theo tay
2. **US2/AC2** **Given** dải chuyển đang hiện, **When** tôi kéo một trong hai chấm hoặc đường nối, **Then** hướng, độ rộng hoặc chỗ của dải đổi theo
3. **US2/AC3** **Given** một lần kéo vùng, **When** tôi bấm ⌘Z, **Then** vùng về chỗ trước lần kéo đó
4. **US2/AC4** **Given** một vùng, **When** tôi bấm "Đảo vùng", **Then** phần đang đổi và phần giữ nguyên đổi chỗ cho nhau

---

### User Story 3 - Vài vùng trên một ảnh (Priority: P2)

Ảnh cần cả trời đậm và mặt sáng.

**Why this priority**: Hay gặp, nhưng một vùng đã có ích.

**Independent Test**: Thêm hai vùng, chọn từng vùng để chỉnh, xoá một vùng.

**Acceptance Scenarios**:

1. **US3/AC1** **Given** hai vùng, **When** tôi chọn một vùng trong danh sách, **Then** thanh kéo và hình trên ảnh là của vùng đó
2. **US3/AC2** **Given** nhiều vùng, **When** tôi xoá một vùng, **Then** chỉ nó mất, và ⌘Z lấy lại được

### Edge Cases

- **EC1** Ảnh bị cắt, xoay, lật hoặc làm thẳng sau khi đặt vùng: vùng vẫn nằm trên đúng chỗ của cảnh
- **EC2** App cũ không biết vùng nên không được ghi đè bản chỉnh có vùng
- **EC3** File mang số lạ hoặc quá nhiều vùng: đưa về giới hạn, không treo
- **EC4** Dán kiểu, áp cho nhiều ảnh, lưu kiểu và nhờ AI: mỗi ảnh giữ vùng của riêng nó, vì khuôn mặt mỗi ảnh ở một chỗ
- **EC5** Đang phóng 100%, đang cắt, đang so ảnh, hoặc nhóm đang gập: không hiện hình vùng và kéo ảnh không làm dời vùng
- **EC6** Đủ số vùng tối đa: nút thêm tắt và app nói vì sao
- **EC7** Làm sáng một chỗ vốn đã sáng: dồn dần về trắng, không cháy thành mảng

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Nút thêm vùng PHẢI gọi tên việc, không dùng chữ "mask"
- **FR-002**: Kéo vùng PHẢI vào lịch sử như một bước mỗi lần kéo
- **FR-003**: Mọi việc trừ kéo hình trên ảnh PHẢI làm được bằng bàn phím
- **FR-004**: Mọi câu chữ PHẢI có tiếng Việt và tiếng Anh

### Key Entities

- **Vùng**: hình (dải chuyển, hoặc trong hay ngoài một vòng tròn) và ba thay đổi: sáng, ấm lạnh, độ đậm màu

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Kéo vùng hoặc kéo thanh của vùng: ảnh theo tay dưới 0,1 giây với ảnh 24 megapixel
- **SC-002**: Xuất ảnh 24 megapixel có ba vùng dưới 8 giây
- **SC-003**: Người mới làm trời đậm hơn mà đất không tối trong 10 giây

## Out of Scope

- Cọ, chọn theo màu hoặc độ sáng, chọn chủ thể bằng AI: để đợt sau
- Đổi độ mềm của ranh giới, vòng bầu dục
