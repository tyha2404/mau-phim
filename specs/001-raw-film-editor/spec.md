# Feature Specification: Chỉnh ảnh RAW với màu phim và AI

**Feature Branch**: `001-raw-film-editor`

**Created**: 2026-12-27

**Status**: Approved 2026-12-27

**Input**: User description: "App cá nhân, cho AI vào chỉnh ảnh, giả lập màu tương tự Fujifilm với cảm biến X-Trans, cho ảnh chụp bằng Canon EOS M3"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Mở ảnh RAW, chọn màu phim, xuất JPEG (Priority: P1)

Tôi mở thư mục ảnh vừa chép từ Canon EOS M3, bấm vào một ảnh, thử vài màu phim, so với ảnh chưa áp màu, rồi xuất JPEG để đăng.

**Why this priority**: Đây là lý do app tồn tại. Chỉ riêng phần này đã dùng được mỗi ngày, không cần AI.

**Independent Test**: Mở thư mục có một file CR2 của EOS M3, chọn "Classic Chrome", xuất, rồi kiểm tra file JPEG.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** thư mục có file CR2 và JPEG lẫn file khác, **When** tôi mở thư mục, **Then** tôi thấy ảnh thu nhỏ của mọi file CR2 và JPEG theo tên, không thấy file khác
2. **US1/AC2** **Given** một ảnh CR2 của EOS M3, **When** tôi chọn nó, **Then** ảnh hiện đúng chiều, đủ khung hình, độ sáng gần với ảnh JPEG máy tự tạo trong file
3. **US1/AC3** **Given** ảnh đang mở, **When** tôi chọn một màu phim, **Then** ảnh xem trước đổi theo và màu đang chọn được đánh dấu
4. **US1/AC4** **Given** ảnh có màu phim đang chọn, **When** tôi kéo cường độ về 0%, **Then** ảnh giống hệt khi không chọn màu phim
5. **US1/AC5** **Given** ảnh đang mở, **When** tôi chọn một màu phim đen trắng, **Then** ảnh không còn màu
6. **US1/AC6** **Given** ảnh đã chỉnh, **When** tôi giữ nút "Ảnh gốc", **Then** tôi thấy ảnh chưa chỉnh, và thả ra thì thấy lại ảnh đã chỉnh
7. **US1/AC7** **Given** ảnh đã chọn màu phim, **When** tôi xuất, **Then** có một file JPEG đủ độ phân giải, cùng màu với ảnh xem trước, giữ ngày chụp, máy ảnh, ống kính và thông số chụp
8. **US1/AC8** **Given** một ảnh bất kỳ, **When** tôi chỉnh và xuất, **Then** file gốc không thay đổi một byte nào
9. **US1/AC9** **Given** tôi chỉ có ảnh JPEG, **When** tôi mở, chọn màu phim, chỉnh và xuất, **Then** mọi thứ làm được như với RAW, và khi chưa chỉnh gì thì ảnh giống hệt file gốc

---

### User Story 2 - Tự chỉnh và mở lại sau (Priority: P2)

Tôi chỉnh sáng, tương phản, nhiệt độ màu và hạt phim bằng thanh kéo. Hôm sau mở lại, mọi thứ còn nguyên.

**Why this priority**: Màu phim ít khi vừa ý ngay. Đây cũng là các thông số mà AI sẽ điều chỉnh ở story 3.

**Independent Test**: Chỉnh một ảnh, đóng app, mở lại thư mục và so các thông số.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** ảnh đang mở, **When** tôi tăng phơi sáng, **Then** ảnh sáng lên và không vùng nào tối đi
2. **US2/AC2** **Given** ảnh đang mở, **When** tôi kéo nhiệt độ màu về phía ấm, **Then** ảnh ngả vàng hơn, và về phía lạnh thì ngả xanh hơn
3. **US2/AC3** **Given** ảnh đang mở, **When** tôi tăng vùng tối hoặc giảm vùng sáng, **Then** chủ yếu vùng đó thay đổi, vùng còn lại gần như giữ nguyên
4. **US2/AC4** **Given** ảnh đang mở, **When** tôi tăng hạt phim, **Then** ảnh có hạt, và mỗi lần xuất lại cho đúng cùng một ảnh
5. **US2/AC5** **Given** ảnh đã chỉnh, **When** tôi đóng app rồi mở lại thư mục, **Then** mọi thông số còn nguyên
6. **US2/AC6** **Given** ảnh đã chỉnh, **When** tôi bấm "Đặt lại", **Then** ảnh trở về như lúc mới mở, và tôi hoàn tác được việc đặt lại
7. **US2/AC7** **Given** tôi mới bắt đầu chỉnh ảnh, **When** tôi mở một ảnh, **Then** tôi chỉ thấy màu phim, cường độ, Sáng và Ấm/lạnh; các thanh khác nằm trong "Nâng cao" đang gập, và mỗi thanh có một câu giải thích

---

### User Story 3 - AI đề xuất cách chỉnh (Priority: P3)

Tôi bấm "AI chỉnh ảnh", có thể ghi thêm ý muốn như "ấm, hoài cổ" hoặc đưa một ảnh mẫu. AI chọn màu phim và các thông số, nói ngắn gọn lý do. Tôi giữ, chỉnh tiếp hoặc bỏ.

**Why this priority**: Đây là phần giúp nhanh hơn chỉnh tay, nhưng cần các thông số ở story 1 và 2.

**Independent Test**: Bấm nút trên một ảnh và kiểm tra màu phim cùng các thanh kéo đổi theo đề xuất, rồi hoàn tác.

**Acceptance Scenarios**:

1. **US3/AC1** **Given** ảnh đang mở, **When** tôi nhờ AI chỉnh, **Then** màu phim và các thanh kéo đổi theo đề xuất, kèm lý do bằng tiếng Việt
2. **US3/AC2** **Given** tôi có ghi ý muốn hoặc chọn ảnh mẫu, **When** tôi nhờ AI chỉnh, **Then** ý muốn và ảnh mẫu được gửi cùng ảnh
3. **US3/AC3** **Given** AI vừa chỉnh, **When** tôi hoàn tác, **Then** ảnh trở về đúng các thông số trước đó
4. **US3/AC4** **Given** AI vừa chỉnh, **When** tôi kéo một thanh, **Then** chỉ thông số đó đổi, phần còn lại của đề xuất giữ nguyên
5. **US3/AC5** **Given** tôi chưa từng dùng AI trong app, **When** tôi bấm nút AI, **Then** app nói rõ ảnh nào sẽ được gửi đi đâu và chỉ gửi sau khi tôi đồng ý
6. **US3/AC6** **Given** AI vừa chỉnh, **When** tôi nhìn bảng thông số, **Then** thanh nào AI đã kéo đều được đánh dấu, kể cả khi "Nâng cao" đang gập

---

### User Story 4 - Làm cả bộ ảnh (Priority: P4)

Tôi chỉnh ưng một ảnh, áp cho các ảnh khác cùng buổi chụp, rồi xuất tất cả.

**Why this priority**: Tiết kiệm nhiều thời gian nhất với một buổi chụp, nhưng chỉ có ích khi chỉnh một ảnh đã tốt.

**Independent Test**: Áp thông số của một ảnh cho hai ảnh khác, xuất cả ba, rồi kiểm tra ba file.

**Acceptance Scenarios**:

1. **US4/AC1** **Given** một ảnh đã chỉnh và vài ảnh khác được chọn, **When** tôi áp cho các ảnh đã chọn, **Then** chúng có cùng thông số
2. **US4/AC2** **Given** nhiều ảnh được chọn, **When** tôi xuất, **Then** tôi thấy tiến độ, dừng được giữa chừng, và mỗi ảnh có một file JPEG
3. **US4/AC3** **Given** một ảnh trong bộ bị hỏng, **When** tôi xuất, **Then** các ảnh khác vẫn xuất xong và app nêu tên ảnh lỗi

### Edge Cases

- **EC1** Thư mục không có ảnh nào: app nói rõ và cho chọn thư mục khác
- **EC2** File CR2 hỏng hoặc chép dở: app báo file nào không đọc được, các ảnh khác vẫn dùng bình thường
- **EC3** Tên file đã có ở nơi xuất: app thêm số vào tên mới, không ghi đè
- **EC4** Tên thư mục hoặc file có dấu tiếng Việt và khoảng trắng: mở, lưu và xuất đều được
- **EC5** Ảnh chụp dọc: hiện và xuất đúng chiều
- **EC6** Không lưu được thông số, như thẻ nhớ bị khoá ghi: app báo ngay, vẫn cho chỉnh và xuất ra chỗ khác
- **EC7** AI không dùng được (mất mạng, chưa đăng nhập, quá lâu): app nói cách xử lý, thông số đang có giữ nguyên
- **EC8** AI trả về giá trị ngoài giới hạn hoặc màu phim không có: app đưa về giới hạn hoặc bỏ qua, không hỏng ảnh
- **EC9** Bấm nút AI hoặc xuất hai lần liên tiếp: chỉ chạy một lần
- **EC10** Chuyển sang ảnh khác khi AI đang chạy: đề xuất chỉ áp cho ảnh đã nhờ
- **EC11** Vùng trời cháy sáng: ra màu trắng trung tính, không ám hồng hay xanh
- **EC12** Hết dung lượng khi đang xuất: app báo lỗi và không để lại file dở

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: App PHẢI mở được một thư mục và chỉnh được cả ảnh CR2 của Canon EOS M3 lẫn ảnh JPEG
- **FR-002**: App PHẢI có 9 màu phim, dựng theo đặc điểm của các màu Fujifilm: Provia, Velvia, Astia, Classic Chrome, Classic Negative, Pro Neg Std, Eterna, Nostalgic Negative và Acros (đen trắng)
- **FR-003**: Mỗi màu phim PHẢI chỉnh được cường độ từ 0 đến 100%
- **FR-004**: Người dùng PHẢI chỉnh được: phơi sáng, tương phản, vùng sáng, vùng tối, nhiệt độ màu, sắc xanh lá/hồng, độ bão hoà và hạt phim
- **FR-005**: App PHẢI tự lưu thông số của từng ảnh mà không sửa file gốc
- **FR-006**: App PHẢI hoàn tác và làm lại được mọi thay đổi thông số trong phiên đang mở
- **FR-007**: App PHẢI xuất JPEG đủ độ phân giải, giữ thông tin chụp
- **FR-008**: AI PHẢI tự chọn màu phim và tự kéo sẵn các thanh thông số có trong app; không tự vẽ thêm hay sửa nội dung ảnh
- **FR-009**: App PHẢI chỉ gửi cho AI bản thu nhỏ đã bỏ thông tin chụp và vị trí, và chỉ khi người dùng bấm nút
- **FR-010**: App PHẢI lưu đề xuất của AI bên cạnh bản cuối của người dùng, để sau này học gu chỉnh ảnh
- **FR-011**: Giao diện PHẢI bằng tiếng Việt

### Key Entities

- **Ảnh**: một file CR2 hoặc JPEG trong thư mục, không bao giờ bị sửa
- **Bản chỉnh**: màu phim, cường độ và các thông số của một ảnh, kèm đề xuất AI gần nhất nếu có
- **Màu phim**: tên và cách đổi sáng, màu; giống nhau cho mọi ảnh

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Từ lúc chọn một ảnh RAW tới lúc thấy ảnh chỉnh được: dưới 3 giây trên máy của người dùng
- **SC-002**: Ảnh xem trước đổi trong vòng 0,1 giây khi kéo thanh
- **SC-003**: Xuất một ảnh 24 megapixel dưới 6 giây
- **SC-004**: Với 20 ảnh thật, người dùng giữ ít nhất 12 đề xuất của AI mà chỉ sửa không quá 2 thanh kéo
- **SC-005**: Người dùng phân biệt được từng màu phim khi xem cạnh nhau, và thấy Classic Chrome, Velvia, Acros đúng tinh thần Fujifilm

## Assumptions

- "Canon M3" là Canon EOS M3, ảnh RAW có đuôi `.CR2`
- JPEG đã được máy ảnh xử lý màu và nén, nên cứu vùng cháy sáng, vùng tối và đổi nhiệt độ màu được ít hơn RAW
- App chạy trên máy Mac của người dùng; một người dùng, không cần tài khoản hay đồng bộ
- X-Trans là cách xếp bộ lọc màu trên cảm biến, không tái tạo được từ ảnh của Canon. App giả lập **màu và hạt**, không giả lập cách cảm biến ghi chi tiết
- Màu phim là bản tự dựng, xấp xỉ theo mắt. App không chép dữ liệu màu của Fujifilm và không hứa giống tuyệt đối
- AI dùng tài khoản Claude đã đăng nhập sẵn trên máy, nên ảnh thu nhỏ được gửi tới Anthropic. Phần còn lại chạy không cần mạng
- **Chưa làm ở bản này**: cắt xoay, sửa méo ống kính, khử nhiễu AI, chỉnh từng vùng, xoá vật thể, tự học gu, các máy ảnh khác

## Checks *(mandatory)*

- **Data and permissions**: App chỉ ghi file thông số và file JPEG xuất ra. Không xoá, không sửa, không ghi đè ảnh nào (US1/AC8, EC3). Ghi hỏng giữa chừng không để lại file dở và giữ bản thông số cũ (EC6, EC12)
- **States**: Đang tải khác với thư mục trống (EC1); lỗi có cách xử lý tiếp và nút thử lại (EC2, EC6, EC7); nút AI và xuất khoá khi đang chạy (EC9); mọi nút dùng được ở cửa sổ nhỏ nhất 960×640
- **Compatibility**: Not affected, vì đây là bản đầu. File thông số có ghi số phiên bản để bản sau đọc được
