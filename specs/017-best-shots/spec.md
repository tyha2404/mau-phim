# Feature Specification: Tìm ảnh đẹp nhất trong loạt ảnh giống nhau

**Feature Branch**: `017-best-shots`

**Created**: 2026-12-29

**Status**: Làm theo yêu cầu "làm tất cả" ngày 2026-12-29; các lựa chọn về giao diện chưa được người dùng xem riêng

**Input**: "Tìm ảnh đẹp nhất trong loạt ảnh giống nhau: app gom các tấm chụp liền nhau, chỉ ra tấm nét nhất và tấm mờ" (mục 1 trong `docs/roadmap.md`), và người dùng: "làm tất cả"

## Vì sao cần

Chụp một cảnh hai ba tấm là chuyện thường: trong 190 ảnh thật của người dùng có 17 loạt như vậy, gồm khoảng 40 ảnh. Spec 014 đã giúp đánh dấu và dọn nhanh, nhưng người dùng vẫn phải tự phóng 100% từng tấm để so nét.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Thấy ngay tấm nét nhất mỗi loạt (Priority: P1)

Tôi mở một buổi chụp và bấm một nút. App xem cả thư mục trên máy, rồi ghi trên từng ảnh tấm nào nét nhất loạt, tấm nào kém nét hơn, tấm nào có thể bị mờ.

**Why this priority**: Là phần tốn công nhất khi lọc ảnh, và mắt khó so nhất.

**Independent Test**: Thư mục có một loạt ba tấm giống nhau, một tấm nhoè, và vài ảnh khác nhau: chỉ loạt đó có nhãn, và nhãn đúng tấm.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** thư mục có từ hai ảnh, **When** tôi bấm "Tìm ảnh nét nhất", **Then** app cho thấy đã xem bao nhiêu ảnh, và tôi vẫn xem, chỉnh, đánh dấu được trong lúc đó
2. **US1/AC2** **Given** app đã xem xong, **When** tôi nhìn dải ảnh, **Then** mỗi loạt ảnh giống nhau có đúng một ảnh "Nét nhất"; ảnh kém nét rõ rệt ghi "Kém nét"; ảnh còn lại của loạt ghi "Tương tự"; ảnh mờ nặng ghi "Có thể mờ"
3. **US1/AC3** **Given** đang xem dở, **When** tôi bấm "Thôi", **Then** app dừng và không để lại nhãn nào

---

### User Story 2 - Chỉ xem những ảnh đáng xem (Priority: P1)

Tôi muốn lướt một lượt những ảnh đáng xem, rồi xem nhanh phần còn lại để loại.

**Why this priority**: Nhãn chỉ có ích khi giúp xem ít ảnh hơn.

**Independent Test**: Sau khi app xem xong, hai bộ lọc chia thư mục thành hai phần không trùng nhau và không sót ảnh nào.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** đã có nhãn, **When** tôi chọn "Nên xem", **Then** dải ảnh còn ảnh nét nhất của mỗi loạt và các ảnh đứng riêng không bị mờ
2. **US2/AC2** **Given** đã có nhãn, **When** tôi chọn "Xem lại", **Then** dải ảnh còn đúng các ảnh kia: tương tự, kém nét, có thể mờ
3. **US2/AC3** **Given** đang ở "Xem lại", **When** tôi loại ảnh bằng X hoặc ⇧X, **Then** dấu được đặt như thường và ảnh vẫn ở trong bộ lọc; app không tự loại hay dọn ảnh nào

### Edge Cases

- **EC1** Cả loạt nét như nhau: vẫn chọn một tấm, các tấm khác chỉ ghi "Tương tự", không nói chúng kém nét
- **EC2** Cả loạt đều mờ: mọi tấm ghi "Có thể mờ", không tấm nào được gọi là nét nhất
- **EC3** Cùng một tấm có cả CR2 và JPG: hai file là một ảnh, cùng nhãn, không thành một loạt
- **EC4** Nền mờ có chủ ý, hoặc ảnh ít chi tiết như trời và tường: không bị ghi là mờ
- **EC5** File không đọc được: không có nhãn, nằm trong "Nên xem" để không bị bỏ quên; app nói có bao nhiêu file như vậy
- **EC6** Không có loạt nào và không ảnh nào mờ: app nói vậy, và không hiện hai bộ lọc
- **EC7** Mở thư mục khác khi đang xem: việc cũ dừng, kết quả cũ không hiện ở thư mục mới
- **EC8** Bấm nút hai lần: chỉ chạy một lần
- **EC9** Dọn ảnh đã loại sau khi có nhãn: nhãn của ảnh còn lại được tính lại, nên loạt còn một tấm thì không còn nhãn
- **EC10** Hai cảnh giống nhau nhưng chụp cách xa nhau, hoặc cùng cảnh mà một ngang một dọc: không gom

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: App PHẢI chỉ gợi ý: không tự đánh dấu, loại, xoá hay di chuyển ảnh
- **FR-002**: Mọi việc PHẢI chạy trên máy, không gửi ảnh đi đâu
- **FR-003**: App PHẢI chỉ xem thư mục khi người dùng bấm
- **FR-004**: Mọi câu chữ PHẢI có tiếng Việt và tiếng Anh, và nói về độ nét, không nói ảnh nào đẹp hay xấu

### Key Entities

- **Loạt**: các ảnh liền nhau theo tên, chụp cách nhau không quá hai phút, và trông gần như nhau
- **Nhãn**: nét nhất, tương tự, kém nét, có thể mờ; chỉ giữ tới khi đóng thư mục

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 200 ảnh 24 megapixel xem xong dưới 30 giây trên máy M1 Pro, và cửa sổ vẫn dùng được
- **SC-002**: Ảnh bị rung 5 điểm ảnh trở lên được ghi kém nét so với bản không rung, ở ít nhất 9 trong 10 ảnh thật
- **SC-003**: Không ảnh nào trong 190 ảnh thật bị ghi "Có thể mờ" khi chưa làm nhoè; ảnh mất nét nặng được ghi ở ít nhất 9 trong 10 ảnh

## Assumptions

- App chỉ đo độ nét. Mắt nhắm, nụ cười hay bố cục thì người dùng tự xem.
- Ảnh mờ nhẹ đứng một mình không bị phát hiện, vì không có gì để so.
- Ảnh RAW được đo trên JPEG máy cất trong file.

### Out of Scope

- Nhận ra khuôn mặt, mắt nhắm
- Nhớ nhãn sau khi đóng thư mục

## Checks *(mandatory)*

- **Data and permissions**: Chỉ đọc ảnh. Không ghi gì ra đĩa.
- **States**: Đang xem thì nút thành tiến độ kèm "Thôi". Không tìm thấy gì, đọc lỗi, và xem xong đều có câu báo. Ở 960×640 nút, bộ lọc và nhãn phải hiện đủ.
- **Compatibility**: Dấu, bộ lọc cũ và phím tắt giữ nguyên.

<!--
  Every acceptance scenario keeps its id (US1/AC1) and every edge case too (EC1), in bold at the start of its list item.
  Give new ones the next free number, and never reuse or renumber an id: scripts/tdd check looks for a test of each.
-->
