# Feature Specification: Màu RAW như máy ảnh

**Feature Branch**: `016-camera-colours`

**Created**: 2026-12-29

**Status**: Approved 2026-12-29 (màu như máy ảnh bật sẵn, làm tới xong)

**Input**: "Màu gần Canon hơn: cân màu theo chính JPEG nằm sẵn trong file CR2, nên không cần dữ liệu của Canon", và người dùng: "có và làm tiếp"

## Vì sao cần

Đo ngày 2026-12-29 trên `samples/m3.CR2`, so ảnh app dựng từ RAW với JPEG máy ghi cùng lúc:

- Màu của app nhạt hơn máy: độ đậm chỉ bằng 0,77 (đỏ), 0,69 (cam, gồm màu da), 0,65 (vàng), 0,67 (lục). Sắc lệch từ 2° đến 6° ở các màu này.
- Sai lệch trung bình là 6,1 (thang OKLab × 100). Khi thử học cách chuyển màu từ nửa ảnh rồi áp cho nửa kia, sai lệch còn 1,0 đến 1,4.
- Bản xem nhanh khi lướt ảnh RAW dùng JPEG của máy, nên hiện nay ảnh nhạt đi thấy rõ lúc bản chính xác thay vào.

Hai giới hạn của số đo: chỉ có **một** ảnh RAW để thử, và cả 190 ảnh của người dùng trong `samples/` là JPEG. Ảnh JPEG đã có màu Canon sẵn nên tính năng này không đổi gì ở chúng.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ảnh RAW mở ra có màu quen thuộc (Priority: P1)

Tôi chụp RAW và mở ảnh trong app. Màu da và màu cảnh giống ảnh tôi đã thấy trên máy, và màu phim được áp lên nền đó.

**Why this priority**: Là điểm bắt đầu của mọi ảnh RAW, và là điều DPP 4 đang hơn app.

**Independent Test**: Mở ảnh RAW mẫu chưa chỉnh và so với JPEG máy ghi: màu gần như nhau, và không đổi màu khi bản chính xác thay bản xem nhanh.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** ảnh RAW chưa chỉnh lần nào, **When** tôi mở ảnh, **Then** sáng và màu gần giống JPEG của máy, theo SC-001
2. **US1/AC2** **Given** bản xem nhanh đang hiện, **When** bản chính xác thay vào, **Then** ảnh không đổi màu thấy rõ
3. **US1/AC3** **Given** ảnh RAW có màu như máy, **When** tôi kéo sáng, cứu vùng sáng hay vùng tối, **Then** vẫn lấy lại được chi tiết của RAW, không kém trước
4. **US1/AC4** **Given** đã chọn màu phim, **When** tôi xem, phóng 100% hoặc xuất, **Then** các bản khớp nhau

---

### User Story 2 - Chọn nền màu (Priority: P2)

Có ảnh tôi muốn nền dịu hơn để tự chỉnh. Tôi tắt "Màu như máy ảnh" và có lại nền cũ.

**Why this priority**: Giữ quyền chọn, và là chỗ cho các ảnh đã chỉnh trước đây.

**Independent Test**: Mở ảnh RAW đã chỉnh bằng bản cũ: ảnh y như trước. Bật rồi tắt lựa chọn, hoàn tác được.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** ảnh RAW, **When** tôi mở mục Chi tiết, **Then** có nút "Màu như máy ảnh" kèm một câu giải thích
2. **US2/AC2** **Given** nút đang bật, **When** tôi tắt, **Then** ảnh về nền dịu trước đây; hoàn tác và mở lại app đều theo đúng
3. **US2/AC3** **Given** ảnh RAW đã chỉnh bằng bản cũ, **When** tôi mở bằng bản mới, **Then** ảnh và file xuất y như cũ, nút đang tắt

### Edge Cases

- **EC1** Ảnh JPEG: không có nút này, và ảnh không đổi
- **EC2** Máy đặt chụp đen trắng: JPEG không còn màu, nên dùng nền cũ, không làm mất màu của RAW
- **EC3** File RAW không có JPEG dùng được, hoặc khớp màu ra kết quả kém: dùng nền cũ, nút khoá kèm lý do
- **EC4** Màu có trong ảnh nhưng quá ít để học, như một chấm lam trong ảnh toàn cam: màu đó không được sai xa hơn nền cũ
- **EC5** Vùng cháy sáng vẫn trắng, vùng đen vẫn đen, và dải sáng không bị gãy bậc
- **EC6** Ảnh RAW đã sửa ống kính: máy đã sửa góc trong JPEG hay chưa thì phần khớp màu cũng không bị lệch vì góc tối
- **EC7** Chép kiểu từ ảnh RAW sang JPEG hoặc ngược lại: các phần khác được áp, lựa chọn này chỉ có tác dụng ở ảnh RAW

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Ảnh RAW chưa có bản chỉnh PHẢI mở với màu như máy ảnh
- **FR-002**: Ảnh đã có bản chỉnh từ các bản trước PHẢI trông và xuất ra y như cũ
- **FR-003**: Màu PHẢI được học từ JPEG trong chính file đó, trên máy, không dùng dữ liệu màu của Canon và không cần mạng
- **FR-004**: Mọi câu chữ PHẢI có tiếng Việt và tiếng Anh. App không được nói đây là màu chính thức của Canon

### Key Entities

- **Nền màu**: như máy ảnh, hoặc nền dịu trước đây; nằm trong bản chỉnh của ảnh
- **Cách chuyển màu của một ảnh**: học từ JPEG trong file, tính lại khi mở, không lưu

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Trên ảnh RAW mẫu, sai lệch trung bình với JPEG của máy từ 6,1 xuống không quá 1,5; độ đậm của đỏ, cam, vàng nằm trong 0,93 đến 1,07 lần của máy
- **SC-002**: Mở ảnh RAW chậm thêm không quá 0,15 giây; kéo thanh vẫn đổi trong 0,1 giây
- **SC-003**: Trên ít nhất ba ảnh RAW khác nhau của người dùng, gồm một ảnh có người, màu gần JPEG của máy hơn hẳn nền cũ, và không ảnh nào có màu lạ

## Assumptions

- JPEG trong file mang theo mọi cài đặt của máy lúc chụp, như Picture Style và cân bằng trắng. "Như máy ảnh" nghĩa là theo cài đặt đó.
- Những gì máy chỉnh riêng từng vùng, như Auto Lighting Optimizer, chỉ khớp được gần đúng.
- Cần người dùng chụp vài ảnh RAW để kiểm SC-003. Không có thì chỉ chứng minh được trên một ảnh mẫu.

### Out of Scope

- Chọn Picture Style sau khi chụp, như Portrait hay Landscape trong DPP 4
- Máy ảnh khác ngoài những máy app đã đọc được

## Checks *(mandatory)*

- **Data and permissions**: Bản chỉnh có thêm một lựa chọn. File RAW không đổi.
- **States**: Đang đọc thì nút khoá. Không khớp được thì có câu giải thích và ảnh vẫn mở được. Ở 960×640 nút và câu này phải hiện đủ.
- **Compatibility**: Ảnh RAW đã chỉnh giữ nguyên màu. Ảnh RAW chưa chỉnh sẽ trông và xuất ra khác bản trước; điều này phải được ghi trong CHANGELOG. App cũ không được ghi đè bản chỉnh có lựa chọn mới.

<!--
  Every acceptance scenario keeps its id (US1/AC1) and every edge case too (EC1), in bold at the start of its list item.
  Give new ones the next free number, and never reuse or renumber an id: scripts/tdd check looks for a test of each.
-->
