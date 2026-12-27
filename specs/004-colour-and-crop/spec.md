# Feature Specification: Chỉnh màu nâng cao và bố cục

**Feature Branch**: `004-colour-and-crop`

**Created**: 2026-12-27

**Status**: Approved 2026-12-27

**Input**: User description: "làm tiếp tính năng nâng cao tương tự https://github.com/CyberTimon/RapidRAW" và lựa chọn đợt đầu "Chỉnh màu và bố cục: cắt, xoay, làm thẳng; đường cong tone; chỉnh riêng từng màu (HSL); nét, rõ, khử nhiễu, tối góc; biểu đồ histogram; lưu kiểu chỉnh riêng"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Cắt, xoay và làm thẳng (Priority: P1)

Tôi chụp hơi nghiêng hoặc dư khung. Tôi cắt theo tỉ lệ để đăng, kéo cho đường chân trời thẳng, và sau này vẫn đổi lại được.

**Why this priority**: Gần như ảnh nào đem đăng cũng cần, và hiện app chưa làm được.

**Independent Test**: Cắt một ảnh nghiêng về 4:5, làm thẳng, xuất, rồi mở lại và bỏ cắt.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** ảnh đang mở, **When** tôi vào chế độ cắt bằng nút hoặc phím C, **Then** tôi thấy cả ảnh, khung cắt có lưới chia ba, và các tỉ lệ: tự do, gốc, 1:1, 4:5, 3:2, 16:9
2. **US1/AC2** **Given** chế độ cắt, **When** tôi kéo góc, kéo cạnh hoặc kéo cả khung, **Then** khung đổi theo, giữ tỉ lệ đã chọn và không ra ngoài ảnh
3. **US1/AC3** **Given** chế độ cắt, **When** tôi kéo thanh làm thẳng, **Then** ảnh nghiêng theo tới 45° mỗi bên và khung tự thu lại để không có góc trống
4. **US1/AC4** **Given** ảnh đang mở, **When** tôi xoay 90° hoặc lật ngang, **Then** ảnh lớn, khung cắt và ảnh xuất đều đổi theo
5. **US1/AC5** **Given** chế độ cắt, **When** tôi bấm Enter, **Then** ảnh hiện phần đã cắt; bấm Esc thì mọi thứ về như trước khi vào
6. **US1/AC6** **Given** ảnh đã cắt, **When** tôi mở lại chế độ cắt ở lần sau, **Then** phần bị cắt vẫn còn và tôi đổi khung được
7. **US1/AC7** **Given** ảnh đã cắt và làm thẳng, **When** tôi xuất, **Then** file có đúng phần tôi thấy

---

### User Story 2 - Đường cong và từng màu (Priority: P2)

Trời chưa đủ xanh, da hơi đỏ, hoặc ảnh cần độ tương phản riêng. Tôi chỉnh đúng màu đó mà không làm đổi màu khác.

**Why this priority**: Đây là phần chỉnh màu mạnh nhất mà các thanh hiện có không thay được.

**Independent Test**: Với một ảnh có trời xanh và cỏ xanh, làm trời đậm hơn mà cỏ gần như không đổi.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** ảnh đang mở, **When** tôi chọn một trong 8 màu (đỏ, cam, vàng, lục, lam ngọc, lam, tím, hồng), **Then** tôi có ba thanh cho màu đó: đổi màu, độ đậm, độ sáng, mỗi thanh có một câu giúp
2. **US2/AC2** **Given** ảnh có nhiều màu, **When** tôi kéo thanh của một màu, **Then** chỉ vùng có màu gần đó đổi, chuyển tiếp mềm, và vùng xám đứng yên
3. **US2/AC3** **Given** đường cong đang thẳng, **When** tôi bấm vào đường để thêm điểm, kéo điểm, hoặc bấm đúp để xoá điểm, **Then** ảnh đổi theo ngay
4. **US2/AC4** **Given** đường cong, **When** tôi chọn kênh chung, đỏ, lục hoặc lam, **Then** tôi chỉnh riêng từng kênh
5. **US2/AC5** **Given** tôi là người mới, **When** tôi mở app, **Then** hai phần này đang gập trong "Nâng cao" và không làm bảng dài thêm

---

### User Story 3 - Nét, rõ, khử nhiễu, tối góc (Priority: P2)

Ảnh ISO cao bị nhiễu, ảnh hơi mềm, hoặc tôi muốn mắt người xem dồn vào giữa.

**Why this priority**: Ảnh trong nhà của EOS M3 thường nhiễu. Các thanh này độc lập nên làm được từng cái.

**Independent Test**: Khử nhiễu một ảnh ISO cao ở 100%, tăng nét, rồi so với file xuất.

**Acceptance Scenarios**:

1. **US3/AC1** **Given** ảnh nhiễu, **When** tôi tăng khử nhiễu, **Then** đốm màu và hạt ở vùng phẳng giảm, còn các cạnh rõ vẫn giữ
2. **US3/AC2** **Given** ảnh đang mở, **When** tôi tăng nét hoặc rõ, **Then** cạnh nhỏ hoặc khối lớn nổi hơn, không có viền sáng thấy rõ ở mức vừa phải
3. **US3/AC3** **Given** ảnh đã cắt, **When** tôi kéo tối góc, **Then** góc của phần đã cắt tối hoặc sáng dần, không phải góc của ảnh gốc
4. **US3/AC4** **Given** một thanh trong nhóm này khác 0, **When** tôi xem ở 100% rồi xuất, **Then** vùng đang xem có cùng điểm ảnh với file xuất, chỉ khác phần nén JPEG

---

### User Story 4 - Biểu đồ sáng tối (Priority: P3)

Tôi muốn biết trời có bị cháy trắng hay vùng tối có mất chi tiết không, thay vì đoán bằng mắt.

**Why this priority**: Giúp chỉnh đúng hơn, nhưng vẫn chỉnh được khi không có.

**Independent Test**: Mở một ảnh có trời cháy, bật cảnh báo, giảm sáng tới khi hết.

**Acceptance Scenarios**:

1. **US4/AC1** **Given** ảnh đang mở, **When** tôi mở phần biểu đồ, **Then** tôi thấy phân bố sáng tối của ba màu và nó đổi theo khi tôi chỉnh
2. **US4/AC2** **Given** ảnh có vùng cháy trắng hoặc đen kịt, **When** tôi bật cảnh báo bằng nút hoặc phím J, **Then** các vùng đó được tô dấu trên ảnh, và dấu không có trong file xuất

---

### User Story 5 - Kiểu chỉnh của tôi (Priority: P3)

Tôi lưu một cách chỉnh ưng ý, đặt tên, rồi dùng lại cho buổi chụp sau.

**Why this priority**: ⌘C và ⌘V đã làm được việc này trong một buổi; phần này giữ kiểu chỉnh lâu dài.

**Independent Test**: Lưu một kiểu, đóng app, mở thư mục khác và áp cho năm ảnh.

**Acceptance Scenarios**:

1. **US5/AC1** **Given** ảnh đã chỉnh, **When** tôi lưu kiểu và đặt tên, **Then** nó nằm trong danh sách kiểu của tôi ở mọi thư mục và sau khi mở lại app
2. **US5/AC2** **Given** một kiểu đã lưu, **When** tôi áp cho ảnh đang mở hoặc các ảnh đã chọn, **Then** các ảnh có cùng màu, khung cắt của từng ảnh giữ nguyên, và một lần hoàn tác trả lại tất cả
3. **US5/AC3** **Given** một kiểu đã lưu, **When** tôi đổi tên, ghi đè hoặc xoá, **Then** các ảnh đã chỉnh bằng kiểu đó không đổi, và xoá thì hoàn tác được
4. **US5/AC4** **Given** một kiểu đã lưu, **When** tôi xuất nó ra file hoặc nhập file của người khác, **Then** kiểu đó dùng được trên máy khác

### Edge Cases

- **EC1** Bản chỉnh của phiên bản trước: mở ra giống hệt, ảnh xuất có cùng điểm ảnh
- **EC2** Bản chỉnh có tính năng mới được mở bằng app cũ: app cũ không ghi đè lên nó
- **EC3** Khung cắt rất nhỏ, hoặc ảnh dọc và ảnh vuông: khung không nhỏ hơn 64 điểm ảnh, tỉ lệ đổi chiều được
- **EC4** Dán kiểu chỉnh hoặc nhờ AI cho ảnh đã cắt: khung cắt giữ nguyên
- **EC5** Đang ở 100% rồi vào chế độ cắt, hoặc đổi ảnh khi đang cắt: khung cắt đang làm được giữ, ảnh mới hiện vừa khung
- **EC6** Phím tắt trong chế độ cắt: Enter và Esc thuộc về việc cắt, và phím số không đổi màu phim
- **EC7** Ảnh đen trắng (Acros): phần từng màu vẫn đổi độ sáng của màu đó trong ảnh đen trắng
- **EC8** File kiểu chỉnh hỏng, của bản mới hơn, hoặc trùng tên: báo rõ và không mất kiểu đang có
- **EC9** Cửa sổ 960×640 khi mở mọi phần nâng cao: bảng cuộn được, nút Xuất luôn thấy
- **EC10** Kéo các thanh mới thật nhanh trên ảnh 24 megapixel: ảnh theo kịp, kết quả cuối đúng với vị trí thả tay

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Mọi phần mới PHẢI hoàn tác, làm lại, đặt lại, tự lưu và xem ảnh gốc được như các thanh hiện có
- **FR-002**: Ảnh xem trước PHẢI khớp ảnh xuất với mọi phần mới
- **FR-003**: Ảnh gốc PHẢI không bị sửa; phần bị cắt chỉ bị giấu đi
- **FR-004**: Khi mọi phần mới ở mặc định, ảnh PHẢI giống hệt bản trước
- **FR-005**: Bảng mặc định PHẢI vẫn chỉ có ba thanh cơ bản; phần mới nằm trong các nhóm gập, và nhóm có thay đổi thì ghi rõ
- **FR-006**: Mỗi thanh mới PHẢI có một câu giúp bằng cả tiếng Việt và tiếng Anh
- **FR-007**: Phím tắt mới PHẢI có trong menu và bảng phím tắt
- **FR-008**: Code hoặc công thức lấy từ RapidRAW hay dự án khác PHẢI được ghi nguồn và có giấy phép hợp với AGPL-3.0

### Key Entities

- **Khung cắt**: vị trí, kích thước, tỉ lệ, góc làm thẳng, số lần xoay 90°, lật; thuộc riêng từng ảnh
- **Chỉnh từng màu**: 8 màu, mỗi màu ba số
- **Đường cong**: bốn kênh, mỗi kênh là danh sách điểm
- **Kiểu chỉnh**: tên và mọi thông số trừ khung cắt

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Kéo bất kỳ thanh nào trên ảnh 24 megapixel: ảnh đổi trong 0,1 giây, kể cả lần chậm nhất trong 100 lần
- **SC-002**: Xuất một ảnh 24 megapixel với mọi phần mới đang bật dưới 8 giây
- **SC-003**: Bộ nhớ khi chỉnh một ảnh 24 megapixel không quá 1,5 GB
- **SC-004**: Người mới cắt và làm thẳng một ảnh trong dưới 20 giây mà không cần hướng dẫn
- **SC-005**: Trong 5 ảnh có trời, chỉnh màu lam làm cỏ và da đổi ít tới mức người dùng không nhận ra

## Assumptions

- Làm sau spec `003-english-interface`, để câu chữ mới có ngay hai ngôn ngữ
- Khử nhiễu ở bản này là cách tính thông thường, không dùng mô hình AI
- AI vẫn chỉ chọn màu phim và kéo các thanh cũ; cho AI dùng phần mới là việc của spec sau
- **Để lại cho các đợt sau, theo thứ tự**: chỉnh từng vùng; quản lý và chấm điểm ảnh; sửa méo ống kính và thêm định dạng; rồi mới tới ghép ảnh, tẩy vật thể, khử nhiễu bằng AI
- **Không dự định làm**: chỉnh video, chụp nối máy, đồng bộ máy chủ ảnh

## Checks *(mandatory)*

- **Data and permissions**: Ghi file bản chỉnh như cũ và thêm một thư mục kiểu chỉnh trong dữ liệu của app. File kiểu nhập từ ngoài chỉ chứa số và tên, được kiểm tra giới hạn trước khi dùng (EC8)
- **States**: Chưa có kiểu nào thì có câu hướng dẫn lưu kiểu đầu tiên; lỗi nhập và lỗi ghi có cách làm tiếp (EC8); dùng được ở 960×640 (EC9)
- **Compatibility**: Bản chỉnh cũ mở được và cho cùng điểm ảnh (EC1); app cũ không phá bản chỉnh mới (EC2)
