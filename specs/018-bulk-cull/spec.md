# Feature Specification: Lọc hàng loạt và tìm ảnh nét tốt hơn

**Feature Branch**: `018-bulk-cull`

**Created**: 2027-01-02

**Status**: Duyệt 2027-01-02

**Input**: "Cho phép xoá ảnh hàng loạt, giữ hoặc loại hàng loạt. Tăng tối ưu việc tách ảnh nét." Người dùng nói rõ thêm ngày 2027-01-02: chấm nét chưa đúng, gom loạt chưa đúng, chạy chậm, khó xử lý kết quả; xoá ảnh là bỏ vào Thùng rác.

## Đã có và còn thiếu

- Spec 005: chọn nhiều ảnh rồi bấm P hoặc X đã đánh dấu được cả nhóm, nhưng chỉ bằng phím. Không có nút nào cho cả nhóm, và hai nút Giữ, Loại trên ảnh lớn chỉ đánh dấu ảnh đang mở.
- Spec 014: chỉ dọn được ảnh đã đánh dấu Loại, từ bộ lọc "Đã loại".
- Spec 017: tìm ra tấm nét nhất và tấm mờ, nhưng sau đó phải đánh dấu từng tấm; nhãn mất khi đóng thư mục; người dùng thấy chấm nét và gom loạt còn sai, và chạy chậm.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Giữ hoặc loại cả nhóm bằng một nút (Priority: P1)

Tôi chọn nhiều ảnh và muốn giữ, loại hoặc bỏ dấu tất cả mà không cần nhớ phím.

**Why this priority**: Là điều được yêu cầu trực tiếp, và người mới không biết là phím P, X làm được cho cả nhóm.

**Independent Test**: Chọn 3 trong 5 ảnh, bấm nút Loại của nhóm: đúng 3 ảnh đó bị loại.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** có ảnh đang được chọn, **When** tôi nhìn bảng bên phải, **Then** thấy các nút Giữ, Loại, Bỏ dấu cho các ảnh đã chọn, kèm số ảnh
2. **US1/AC2** **Given** chọn nhiều ảnh, **When** tôi bấm Giữ hoặc Loại của nhóm, **Then** mọi ảnh đã chọn có đúng dấu đó, kể cả ảnh vốn đã có dấu đó
3. **US1/AC3** **Given** chọn nhiều ảnh có dấu, **When** tôi bấm Bỏ dấu, **Then** không ảnh nào trong nhóm còn dấu
4. **US1/AC4** **Given** vừa đánh dấu cả nhóm, **When** tôi bấm Hoàn tác trên câu báo, **Then** từng ảnh trở lại đúng dấu trước đó

---

### User Story 2 - Bỏ các ảnh đã chọn vào Thùng rác (Priority: P1)

Tôi chọn các ảnh không cần và bỏ chúng đi ngay, không phải đánh dấu Loại rồi mở bộ lọc.

**Why this priority**: Là điều được yêu cầu trực tiếp.

**Independent Test**: Chọn 2 trong 5 ảnh, bấm Delete, xác nhận: 2 ảnh đó nằm trong Thùng rác, 3 ảnh còn lại ở nguyên.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** có ảnh đang được chọn, **When** tôi bấm nút "Bỏ N ảnh vào Thùng rác" hoặc phím Delete, **Then** hộp thoại nói rõ số ảnh và rằng lấy lại được từ Thùng rác
2. **US2/AC2** **Given** hộp thoại đang hiện, **When** tôi bấm Esc hoặc Huỷ, **Then** không file nào bị đụng tới, và các ảnh vẫn đang được chọn
3. **US2/AC3** **Given** tôi xác nhận, **When** dọn xong, **Then** đúng các ảnh đã chọn vào Thùng rác và rời dải ảnh, và app báo số ảnh đã dọn
4. **US2/AC4** **Given** không chọn nhiều ảnh, **When** tôi bấm Delete, **Then** app hỏi y như trên cho riêng ảnh đang mở
5. **US2/AC5** **Given** trong nhóm đã chọn có ảnh đang được giữ, **When** hộp thoại hiện, **Then** nó nói có bao nhiêu ảnh đã giữ trong số đó

---

### User Story 3 - Loại cả ảnh kém nét và mờ bằng một nút (Priority: P1)

App đã chỉ ra ảnh kém nét và ảnh mờ. Tôi muốn loại hết chúng một lần, xem lại, rồi dọn.

**Why this priority**: Biến nhãn thành việc đã làm; hiện phải bấm từng tấm.

**Independent Test**: Thư mục có một loạt ba tấm và một tấm mờ: bấm một nút, đúng các tấm kém nét và mờ bị loại.

**Acceptance Scenarios**:

1. **US3/AC1** **Given** đã tìm xong và có ảnh kém nét hoặc mờ, **When** tôi nhìn dải ảnh, **Then** có nút "Loại N ảnh kém nét và mờ" với đúng số ảnh
2. **US3/AC2** **Given** tôi bấm nút đó, **When** xong, **Then** đúng các ảnh ghi "Kém nét" và "Có thể mờ" bị loại; ảnh "Tương tự", "Nét nhất" và ảnh đã giữ không đổi; không file nào bị di chuyển
3. **US3/AC3** **Given** vừa loại xong, **When** tôi bấm Hoàn tác trên câu báo, **Then** từng ảnh trở lại đúng dấu trước đó
4. **US3/AC4** **Given** app vừa tìm xong và tôi chưa bấm gì, **When** tôi nhìn dải ảnh, **Then** không ảnh nào bị đánh dấu

---

### User Story 4 - Gom đúng loạt (Priority: P2)

Các tấm chụp cùng một cảnh phải vào một loạt, kể cả khi tôi xê dịch máy, phóng nhẹ, hoặc chen một tấm khác vào giữa. Hai cảnh khác nhau không được vào chung.

**Why this priority**: Gom sai thì nhãn "Nét nhất" và "Kém nét" đều vô nghĩa.

**Independent Test**: Trên bộ ảnh thật đã được người dùng chia loạt bằng tay, so kết quả của app với cách chia đó.

**Acceptance Scenarios**:

1. **US4/AC1** **Given** hai tấm cùng cảnh, khung hình xê dịch nhẹ, **When** tìm xong, **Then** chúng cùng một loạt
2. **US4/AC2** **Given** giữa hai tấm cùng cảnh có một tấm chụp thứ khác, **When** tìm xong, **Then** hai tấm kia vẫn cùng loạt, tấm chen giữa đứng riêng
3. **US4/AC3** **Given** hai cảnh khác nhau chụp liền nhau, **When** tìm xong, **Then** chúng không chung loạt

---

### User Story 5 - Chấm nét vào đúng chủ thể (Priority: P2)

Tấm được ghi "Nét nhất" phải là tấm nét ở chỗ tôi định chụp, không phải tấm nét vào nền.

**Why this priority**: Nhãn sai khiến người dùng loại nhầm ảnh đẹp, nhất là khi đã có nút loại cả loạt ở US3.

**Independent Test**: Một loạt gồm tấm nét vào chủ thể và tấm nét vào nền: tấm đầu được ghi "Nét nhất".

**Acceptance Scenarios**:

1. **US5/AC1** **Given** một loạt có tấm nét vào chủ thể và tấm nét vào nền, **When** tìm xong, **Then** tấm nét vào chủ thể là "Nét nhất", tấm kia là "Kém nét"
2. **US5/AC2** **Given** một loạt có tấm rung nhẹ, **When** tìm xong, **Then** tấm rung được ghi "Kém nét"
3. **US5/AC3** **Given** ảnh nền mờ có chủ ý hoặc ảnh ít chi tiết, **When** tìm xong, **Then** nó không bị ghi "Có thể mờ"

---

### User Story 6 - Nhanh hơn, và không phải làm lại (Priority: P2)

Tôi tìm ảnh nét một lần. Mở lại thư mục hôm sau, nhãn vẫn còn.

**Why this priority**: Đợi lại từ đầu mỗi lần mở khiến người dùng ngại dùng.

**Independent Test**: Tìm xong, đóng app, mở lại: nhãn hiện mà không phải bấm tìm.

**Acceptance Scenarios**:

1. **US6/AC1** **Given** đã tìm xong một thư mục, **When** tôi đóng app hoặc sang thư mục khác rồi mở lại, **Then** nhãn và hai bộ lọc có sẵn
2. **US6/AC2** **Given** thư mục có thêm ảnh hoặc có ảnh bị thay sau lần tìm trước, **When** tôi mở lại, **Then** app cho biết còn bao nhiêu ảnh chưa xem và có nút xem tiếp; chỉ các ảnh đó được đọc
3. **US6/AC3** **Given** đang tìm dở, **When** tôi bấm "Thôi" rồi tìm lại, **Then** app tiếp tục từ các ảnh chưa xem

### Edge Cases

- **EC1** Nhóm đã chọn đang bị bộ lọc che một phần sau khi đổi dấu: ảnh ra khỏi bộ lọc thì không còn được chọn; Hoàn tác vẫn trả đúng dấu cho mọi ảnh
- **EC2** Một vài ảnh không dọn được, hoặc ổ đĩa không có Thùng rác: như spec 014, không xoá hẳn, các ảnh khác vẫn được dọn, app nói số ảnh và việc nên làm
- **EC3** Đang dọn, đang xuất hoặc đang áp kiểu: các nút nhóm bị khoá; bấm xác nhận hai lần chỉ dọn một lần
- **EC4** Có cả CR2 và JPG cùng tên: Thùng rác chỉ nhận file đã chọn; nhãn và nút loại ở US3 áp cho cả hai file
- **EC5** Đang gõ chữ, đang cắt ảnh hoặc đang có hộp thoại: phím Delete không dọn ảnh
- **EC6** Loại hoặc dọn khiến loạt chỉ còn một tấm: nhãn được tính lại như spec 017
- **EC7** Không đọc hoặc không ghi được phần nhãn đã nhớ (hỏng, của bản app mới hơn, đầy đĩa): app coi như chưa tìm, không ghi đè bản mới hơn, và vẫn dùng được
- **EC8** Thư mục khoá ghi: nhãn vẫn được nhớ, và không file nào được thêm vào thư mục ảnh
- **EC9** Cả loạt đều mờ: không tấm nào "Nét nhất"; nút ở US3 vẫn loại được, và hộp báo nói loạt đó không còn tấm nào
- **EC12** Các tấm của một loạt lấy nét cùng một chỗ: so trên cả ảnh, để người hay máy xê dịch một chút không biến ảnh nét thành "Kém nét"
- **EC11** Vật ở chỗ máy lấy nét vẫn nét còn hậu cảnh mờ chiếm gần hết khung: không ghi "Có thể mờ"
- **EC10** Đang so hai ảnh: phím Delete không dọn ảnh

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: App PHẢI chỉ chuyển ảnh vào Thùng rác, không bao giờ xoá hẳn, và PHẢI hỏi lại mỗi lần
- **FR-002**: App PHẢI không tự đánh dấu hay di chuyển ảnh; mọi đổi dấu là do người dùng bấm
- **FR-003**: Mỗi lần đánh dấu cả nhóm PHẢI hoàn tác được bằng một bấm
- **FR-004**: Mọi việc PHẢI chạy trên máy, không gửi ảnh đi đâu
- **FR-005**: App PHẢI không ghi vào ảnh; phần nhớ nhãn nằm trong dữ liệu của app
- **FR-006**: Nhãn đã nhớ của một ảnh PHẢI bị bỏ khi file ảnh đổi
- **FR-007**: Phím mới PHẢI có trong menu và bảng phím tắt; mọi câu chữ có tiếng Việt và tiếng Anh

### Key Entities

- **Loạt**: các ảnh của cùng một cảnh chụp gần nhau về thời gian
- **Nhãn**: nét nhất, tương tự, kém nét, có thể mờ, như spec 017
- **Phần đã xem**: những gì app đo được ở từng ảnh, đủ để tính lại nhãn mà không đọc lại ảnh

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Giữ, loại hoặc dọn 100 ảnh đã chọn cần tối đa 3 bấm, dọn xong dưới 5 giây
- **SC-002**: Trên các loạt ảnh thật người dùng đã chia tay, ít nhất 95% cặp ảnh được gom đúng (chung hoặc không chung loạt)
- **SC-003**: Trên các loạt đó, tấm "Nét nhất" là một trong các tấm người dùng chọn là nét ở ít nhất 9 trong 10 loạt
- **SC-004**: Trong một loạt, ảnh rung 3 điểm trở lên được ghi "Kém nét" ở ít nhất 9 trong 10 ảnh thật (spec 017: từ 5 điểm)
- **SC-005**: Không ảnh nào trong bộ ảnh thật bị ghi "Có thể mờ" khi người dùng thấy nó nét
- **SC-006**: Lần tìm đầu nhanh ít nhất gấp đôi bản hiện tại trên cùng máy và cùng thư mục
- **SC-007**: Mở lại thư mục 200 ảnh đã tìm, nhãn hiện trong dưới 2 giây

## Assumptions

- "Xoá" là bỏ vào Thùng rác (người dùng chọn 2027-01-02).
- "Ảnh kém nét và mờ" không gồm ảnh "Tương tự", vì chúng gần nét bằng tấm nét nhất.
- Phím Delete (⌫) chưa dùng cho việc gì; ⌘⌫ vẫn là đặt lại ảnh.
- SC-002, SC-003 và SC-005 cần người dùng cho biết, trên ảnh của mình, tấm nào cùng loạt, tấm nào nét và các trường hợp app đang chấm sai. Ảnh chỉ được đọc trên máy, không đưa lên git.
- Ảnh mờ nhẹ đứng một mình vẫn có thể không bị phát hiện, vì không có gì để so.
- SC-006 là mục tiêu; bước kế hoạch đo tốc độ hiện tại, và nếu không đạt được thì hỏi lại trước khi đổi.

- Vùng máy đã lấy nét chỉ được dùng cho máy đã kiểm tra (Canon EOS M3); máy khác chấm nét trên cả ảnh.

### Out of Scope

- Nhận ra khuôn mặt, mắt nhắm
- Tự sửa loạt bằng tay (tách, gộp)
- Xoá hẳn ảnh
- Lấy ảnh lại từ Thùng rác trong app

## Checks *(mandatory)*

- **Data and permissions**: Thùng rác chỉ nhận ảnh sau khi xác nhận; lỗi giữa chừng thì ảnh chưa dọn ở nguyên chỗ. Dấu đổi như cũ. Thêm một phần dữ liệu mới: những gì đã xem của mỗi thư mục, mất đi thì chỉ phải tìm lại.
- **States**: Đang dọn thì khoá các nút nhóm; không chọn ảnh nào thì không có nút nhóm; không có ảnh kém nét hay mờ thì không có nút loại; lỗi nói việc nên làm. Ở 960×640 mọi nút và hộp thoại hiện đủ.
- **Compatibility**: Dấu và bản chỉnh đã lưu dùng tiếp được. P, X, ⇧P, ⇧X, phím cách, ⌘⌫ giữ nguyên. Nút dọn trong bộ lọc "Đã loại" giữ nguyên.

<!--
  Every acceptance scenario keeps its id (US1/AC1) and every edge case too (EC1), in bold at the start of its list item.
  Give new ones the next free number, and never reuse or renumber an id: scripts/tdd check looks for a test of each.
-->
