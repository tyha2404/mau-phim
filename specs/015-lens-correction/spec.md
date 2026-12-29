# Feature Specification: Sửa ống kính

**Feature Branch**: `015-lens-correction`

**Created**: 2026-12-29

**Status**: Approved 2026-12-29 (nút tắt sẵn); EC5 sửa lại và được duyệt cùng kế hoạch

**Input**: "Sửa méo và tối góc cho lens 15-45mm: có ích cho mọi ảnh RAW chụp bằng lens này", và người dùng: "có, làm tiếp"

## Vì sao cần

Đọc thông tin ảnh trên máy ngày 2026-12-29:

- 190 trên 190 ảnh JPEG trong `samples/` chụp bằng EOS M3 với lens EF-M 15-45mm. 22 ảnh ở 15mm và 74 ảnh ở 45mm, là hai đầu mà lens này méo nhiều nhất.
- Ở cả 190 ảnh, máy đã sửa tối góc và viền màu, nhưng chưa sửa méo. Vậy sửa méo có ích cho cả JPEG; sửa thêm tối góc cho JPEG thì góc ảnh sẽ sáng quá.
- Ảnh RAW chưa được sửa gì. Theo số đo của Lensfun, góc ảnh ở 15mm tối đi khoảng 0,6 EV; ảnh phồng khoảng 2,5% ở 15mm và 1% ở 45mm.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Đường thẳng trông thẳng (Priority: P1)

Tôi chụp nhà cửa ở 15mm và cạnh tường bị cong. Tôi bấm một nút và tường thẳng lại, dù ảnh là RAW hay JPEG.

**Why this priority**: Có ích cho cả ảnh JPEG đang có, và chưa công cụ nào trong app làm được.

**Independent Test**: Mở ảnh lưới ô vuông bị méo như lens 15-45mm ở 15mm, bật sửa: các đường lưới thẳng, cả khi xem lẫn trong file xuất.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** ảnh chụp bằng lens 15-45mm, **When** tôi mở mục Chi tiết, **Then** có nút "Sửa ống kính", kèm tên lens và một câu nói nút này làm gì
2. **US1/AC2** **Given** nút đang tắt, **When** tôi bật, **Then** đường cong ở rìa ảnh thẳng lại, không có mép đen, và ảnh giữ nguyên cỡ
3. **US1/AC3** **Given** đã bật, **When** tôi xuất ảnh hoặc phóng 100%, **Then** kết quả khớp với bản xem trước
4. **US1/AC4** **Given** đã bật, **When** tôi giữ xem ảnh gốc, hoàn tác, đặt lại, hoặc mở lại app, **Then** nút theo đúng như mọi chỉnh sửa khác
5. **US1/AC5** **Given** nhiều ảnh ở các tiêu cự khác nhau, **When** tôi chép kiểu chỉnh sang chúng, **Then** mỗi ảnh được sửa theo tiêu cự và khẩu độ của chính nó

---

### User Story 2 - Bốn góc sáng đều (Priority: P2)

Tôi chụp trời bằng RAW và bốn góc bị tối. Nút đó cũng làm góc sáng đều, và bớt viền tím, viền xanh ở cạnh tương phản.

**Why this priority**: Chỉ ảnh RAW cần; JPEG đã được máy làm.

**Independent Test**: Bật sửa trên một ảnh RAW nền đều bị tối góc: góc sáng gần bằng giữa ảnh. Làm vậy với JPEG đã được máy sửa: độ sáng góc không đổi.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** ảnh RAW, **When** tôi bật sửa, **Then** tối góc và viền màu do lens giảm đi, theo tiêu cự và khẩu độ lúc chụp
2. **US2/AC2** **Given** ảnh JPEG mà máy đã sửa phần nào, **When** tôi bật sửa, **Then** app chỉ sửa phần máy chưa làm, và nói rõ đã sửa những gì
3. **US2/AC3** **Given** tôi muốn góc tối cho đẹp, **When** tôi kéo thanh tối góc, **Then** thanh đó vẫn chạy như trước, tính trên ảnh đã sửa

### Edge Cases

- **EC1** Lens khác, hoặc ảnh không ghi tên lens: nút bị khoá, kèm câu nói app chưa có số đo cho lens này
- **EC2** Tiêu cự nằm giữa hai mức đã đo: phần sửa đổi dần, không nhảy
- **EC3** JPEG không còn ghi máy đã sửa gì (đã qua app khác): chỉ sửa méo, không đụng tới góc
- **EC4** Máy đã sửa đủ mọi thứ: nút bị khoá, và app nói không cần sửa nữa
- **EC5** Đã xoá vết, chọn vùng hoặc cắt ảnh rồi mới bật: vết và vùng vẫn nằm trên đúng vật trong ảnh; khung cắt giữ nguyên chỗ, nên cảnh trong khung có thể xê dịch, nhiều nhất 2% cạnh dài
- **EC6** Ảnh xoay dọc, đã xoay hay lật trong app: phần sửa vẫn đúng tâm và đúng chiều
- **EC7** Dán kiểu có bật sửa vào ảnh chụp bằng lens khác: các phần khác của kiểu vẫn được áp, phần sửa ống kính được bỏ qua
- **EC8** Ảnh JPEG đã bị cắt trước khi đưa vào app: tâm ảnh không còn đúng, nên coi như EC1 khi tỉ lệ hoặc cỡ ảnh không khớp máy ảnh

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Nút PHẢI tắt sẵn; app không tự sửa ảnh nào khi người dùng chưa bấm
- **FR-002**: Ảnh đã chỉnh bằng các bản trước PHẢI trông và xuất ra y như cũ
- **FR-003**: App PHẢI không sửa lại phần mà máy ảnh đã sửa
- **FR-004**: Mọi việc PHẢI chạy trên máy, không cần mạng
- **FR-005**: Số đo của Lensfun PHẢI được ghi nguồn và giấy phép (CC BY-SA 3.0) trong app phát hành, và nằm ở file riêng
- **FR-006**: Mọi câu chữ PHẢI có tiếng Việt và tiếng Anh, và nói bằng lời người mới hiểu

### Key Entities

- **Số đo của lens**: độ méo, tối góc và viền màu, theo tiêu cự và khẩu độ
- **Phần máy đã sửa**: méo, tối góc, viền màu; đọc từ thông tin trong ảnh
- **Lựa chọn sửa ống kính**: bật hoặc tắt, nằm trong bản chỉnh của ảnh

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Trên ảnh lưới thử có độ méo đã biết, đường thẳng lệch không quá 0,1% bề rộng ảnh sau khi sửa
- **SC-002**: Trên ảnh thử nền đều có tối góc đã biết, góc sáng lệch không quá 0,1 EV so với giữa ảnh
- **SC-003**: Bật nút thấy kết quả dưới 0,5 giây với ảnh 24 megapixel; khi đã bật, kéo thanh vẫn đổi trong 0,1 giây
- **SC-004**: Trên năm ảnh thật ở 15mm có cạnh thẳng, người dùng thấy đường thẳng hơn và không thấy chỗ nào xấu đi

## Assumptions

- Dùng số đo của Lensfun cho "Canon EF-M 15-45mm f/3.5-6.3 IS STM" trên EOS M3: méo và viền màu ở 6 tiêu cự (15 đến 45mm), tối góc theo khẩu độ.
- Sửa méo kéo giãn nhẹ phần rìa, nên mất một dải mỏng ở mép và rìa có thể mềm đi rất ít.
- `samples/` chưa có ảnh RAW nào từ lens này; file RAW mẫu dùng lens khác. US2 được kiểm bằng ảnh thử tự tạo; muốn xác nhận trên ảnh thật thì cần người dùng chụp một file RAW ở 15mm.

### Out of Scope

- Làm nét theo ống kính như Digital Lens Optimizer
- Các lens khác, và chỉnh tay mức sửa
- Dựng thẳng nhà bị chụm do ngước máy (mục 3 trong `docs/roadmap.md`)

## Checks *(mandatory)*

- **Data and permissions**: Bản chỉnh có thêm một lựa chọn, chỉ ghi khi được bật. Ảnh gốc không đổi.
- **States**: Đang đọc ảnh hoặc ảnh hỏng thì nút bị khoá như các công cụ khác. Lens chưa hỗ trợ thì có câu giải thích. Ở 960×640 nút và câu này phải hiện đủ.
- **Compatibility**: Bản chỉnh, kiểu đã lưu và ảnh xuất từ các bản trước giữ nguyên. App cũ không được ghi đè bản chỉnh có lựa chọn mới.

<!--
  Every acceptance scenario keeps its id (US1/AC1) and every edge case too (EC1), in bold at the start of its list item.
  Give new ones the next free number, and never reuse or renumber an id: scripts/tdd check looks for a test of each.
-->
