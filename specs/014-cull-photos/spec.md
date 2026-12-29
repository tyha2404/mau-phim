# Feature Specification: Lọc ảnh nhanh và dọn ảnh hỏng

**Feature Branch**: `014-cull-photos`

**Created**: 2026-12-29

**Status**: Approved 2026-12-29 (người dùng chọn không chấm sao, và duyệt làm toàn bộ)

**Input**: "Lọc ảnh nhanh (Culling): Dùng ngay Finder Quick Look (bấm phím Space, macOS đọc thẳng file .CR2 của M3 rất mượt) hoặc Adobe Bridge (miễn phí) để gắn sao và xóa ảnh mờ trước khi chỉnh. Có tính năng này chưa, nếu chưa có thì làm thêm"

## Đã có và còn thiếu

Spec 005 đã có: giữ (P) và loại (X), đánh dấu nhiều ảnh, lọc theo dấu, so hai ảnh (D), phóng 100% (Z). Còn thiếu:

- Ảnh đã loại vẫn nằm trên máy; muốn xoá phải tự tìm từng file trong Finder.
- Khi lướt ảnh RAW, phải đợi app đọc xong cả file mới thấy ảnh, nên chậm hơn Quick Look.
- Đánh dấu xong phải bấm thêm mũi tên để sang ảnh kế.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Dọn ảnh đã loại vào Thùng rác (Priority: P1)

Tôi đã loại các ảnh mờ. Tôi muốn bỏ hết chúng khỏi thư mục trong một lần, và vẫn lấy lại được nếu lỡ tay.

**Why this priority**: Đây là bước app chưa làm được, nên người dùng vẫn phải mở Finder hoặc Bridge.

**Independent Test**: Loại 2 trong 5 ảnh, dọn, xác nhận: thư mục còn 3 ảnh, 2 ảnh kia nằm trong Thùng rác.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** có ảnh đã loại, **When** tôi mở bộ lọc "Đã loại", **Then** có nút "Bỏ N ảnh vào Thùng rác" với đúng số ảnh
2. **US1/AC2** **Given** tôi bấm nút đó, **When** hộp thoại hiện ra, **Then** nó nói rõ số ảnh và rằng có thể lấy lại từ Thùng rác; Esc hoặc Huỷ thì không file nào bị đụng tới
3. **US1/AC3** **Given** tôi xác nhận, **When** dọn xong, **Then** đúng các ảnh đã loại rời khỏi thư mục và dải ảnh, nằm trong Thùng rác của macOS, và app báo số ảnh đã dọn
4. **US1/AC4** **Given** ảnh đã dọn từng được chỉnh, **When** tôi trả nó về thư mục cũ rồi mở lại thư mục, **Then** bản chỉnh còn nguyên và ảnh không còn dấu loại

---

### User Story 2 - Lướt và đánh dấu liền tay (Priority: P1)

Tôi có 200 ảnh RAW. Tôi muốn thấy ngay từng ảnh, bấm một phím là đánh dấu và sang ảnh kế.

**Why this priority**: Lọc ảnh chỉ nhanh khi không phải đợi từng ảnh.

**Independent Test**: Lướt qua các ảnh RAW bằng mũi tên: ảnh hiện ngay, sau đó tự chuyển sang bản có thể chỉnh.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** thư mục ảnh RAW, **When** tôi sang ảnh khác, **Then** bản xem nhanh có sẵn trong file hiện trước, rồi được thay bằng bản xem chính xác mà ảnh không nhảy chỗ
2. **US2/AC2** **Given** mới có bản xem nhanh, **When** tôi bấm P, X hoặc mũi tên, **Then** app làm ngay; các công cụ chỉnh vẫn khoá cho tới khi đọc xong ảnh
3. **US2/AC3** **Given** ảnh đang mở, **When** tôi bấm ⇧P hoặc ⇧X, **Then** ảnh được giữ hoặc loại và ảnh kế tiếp mở ra; P và X vẫn ở lại ảnh như trước

---

### Edge Cases

- **EC1** Một vài ảnh không dọn được (thư mục khoá ghi, file đang bị khoá): các ảnh khác vẫn được dọn; ảnh không dọn được ở lại cùng dấu loại, và app nói số ảnh cùng việc nên làm
- **EC2** Ổ đĩa không có Thùng rác, như một số ổ mạng: app không xoá hẳn, mà báo rằng không dọn được
- **EC3** Ảnh đang mở nằm trong số bị dọn: app mở ảnh gần nhất còn lại; không còn ảnh nào thì hiện lời nhắn thư mục trống
- **EC4** File đã bị xoá hoặc đổi tên bên ngoài trước khi xác nhận: app bỏ qua file đó và không báo lỗi
- **EC5** Có cả IMG_1.CR2 và IMG_1.JPG mà chỉ loại một file: chỉ file đó bị dọn
- **EC6** Bấm xác nhận hai lần, hoặc đang xuất ảnh: chỉ dọn một lần; nút dọn bị khoá tới khi xuất xong
- **EC7** Giữ phím mũi tên để lướt nhanh: chỉ ảnh dừng lại sau cùng được hiện, ảnh cũ đọc xong muộn không chen vào
- **EC8** File RAW không có bản xem nhanh, hoặc bản đó hỏng: app đợi đọc cả ảnh như hiện nay
- **EC9** ⇧P hoặc ⇧X ở ảnh cuối, khi đang lọc, khi chọn nhiều ảnh hoặc khi so hai ảnh: không bỏ sót ảnh nào; ở ảnh cuối, khi chọn nhiều và khi so thì chỉ đánh dấu
- **EC10** Giữ hoặc bấm dồn ⇧P, ⇧X nhanh hơn tốc độ hiện ảnh: ảnh nào chưa hiện thì không bị đánh dấu
- **EC11** Mở thư mục khác khi đang dọn: thư mục mới không bị đụng tới, và dấu của ảnh đã dọn ở thư mục cũ vẫn được bỏ

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: App PHẢI chỉ chuyển ảnh vào Thùng rác, không bao giờ xoá hẳn
- **FR-002**: App PHẢI hỏi lại trước mỗi lần dọn; không có phím tắt nào dọn ảnh mà không hỏi
- **FR-003**: Chỉ ảnh có dấu loại trong thư mục đang mở mới bị dọn
- **FR-004**: Bản xem nhanh PHẢI không được dùng để xuất, để gửi AI hay để tính thông số
- **FR-005**: Phím mới PHẢI có trong menu và bảng phím tắt
- **FR-006**: Mọi câu chữ PHẢI có tiếng Việt và tiếng Anh

### Key Entities

- **Dấu**: giữ hoặc loại, như spec 005; bị bỏ khi ảnh vào Thùng rác
- **Bản xem nhanh**: ảnh máy ảnh lưu sẵn trong file RAW, chỉ để ngắm

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Với ảnh RAW 24 megapixel, thấy ảnh dưới 0,2 giây sau khi bấm mũi tên
- **SC-002**: Dọn 100 ảnh dưới 5 giây, và cửa sổ vẫn dùng được trong lúc dọn
- **SC-003**: Mỗi ảnh chỉ cần một lần bấm phím để đánh dấu và sang ảnh kế

## Assumptions

- Ảnh lớn trong app đã thay cho Quick Look, nên phím cách vẫn là chọn ảnh.
- Màu của bản xem nhanh có thể lệch nhẹ so với bản chính xác thay vào sau đó.
- Bản chỉnh của ảnh đã dọn được giữ lại để dùng khi người dùng lấy ảnh về.

### Out of Scope

- Tự tìm ảnh mờ và gom ảnh giống nhau (mục 1 trong `docs/roadmap.md`)
- Chấm 1 đến 5 sao (người dùng quyết định 2026-12-29: Giữ và Loại là đủ), nhãn màu, và đọc hoặc ghi sao của Bridge, Lightroom

## Checks *(mandatory)*

- **Data and permissions**: Đây là lần đầu app di chuyển ảnh gốc. Chỉ xảy ra sau khi người dùng xác nhận, và chỉ vào Thùng rác. Lỗi giữa chừng thì ảnh chưa dọn vẫn ở chỗ cũ.
- **States**: Đang dọn thì khoá nút; không có ảnh loại thì không có nút, chỉ có câu hướng dẫn như hiện nay; lỗi nói việc nên làm. Ở 960×640 nút và hộp thoại phải hiện đủ.
- **Compatibility**: Dấu và bản chỉnh đã lưu dùng tiếp được. P, X, phím cách và phím số giữ nguyên việc đang làm. Câu "không bao giờ sửa ảnh gốc" vẫn đúng; README cần thêm dòng về Thùng rác.

<!--
  Every acceptance scenario keeps its id (US1/AC1) and every edge case too (EC1), in bold at the start of its list item.
  Give new ones the next free number, and never reuse or renumber an id: scripts/tdd check looks for a test of each.
-->
