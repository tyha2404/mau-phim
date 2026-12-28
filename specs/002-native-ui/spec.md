# Feature Specification: Giao diện gốc của máy, phím tắt và thông báo rõ hơn

**Feature Branch**: `002-native-ui`

**Created**: 2026-12-27

**Status**: Approved 2026-12-27

**Input**: User description: "Hãy build lại UI bằng cách chuyển qua GPUI tương tự như rowlens (dự án build chuẩn nhất của tôi), thêm các phím tắt thao tác nhanh và notify dễ quan sát hơn, v.v..."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Mọi việc cũ trong giao diện mới (Priority: P1)

Tôi mở app mới và làm được mọi thứ như bản cũ: chọn màu phim, kéo thanh, nhờ AI, làm cả bộ, xuất ảnh. Ảnh đã chỉnh ở bản cũ vẫn còn nguyên.

**Why this priority**: Giao diện mới chỉ thay được bản cũ khi không mất gì. Mọi phần khác dựa trên phần này.

**Independent Test**: Mở một thư mục đã chỉnh bằng bản cũ, chỉnh tiếp, nhờ AI, rồi xuất một ảnh và một bộ ảnh.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** thư mục có ảnh CR2 và JPEG, **When** tôi mở thư mục, **Then** tôi thấy dải ảnh thu nhỏ, ảnh lớn, 9 màu phim thử trên chính ảnh đó và bảng thông số
2. **US1/AC2** **Given** ảnh đang mở, **When** tôi chọn màu phim hoặc kéo một thanh, **Then** ảnh đổi theo, bản chỉnh tự lưu, và mở lại app thì còn nguyên
3. **US1/AC3** **Given** ảnh đã chỉnh, **When** tôi hoàn tác, làm lại, đặt lại hoặc giữ xem ảnh gốc, **Then** kết quả giống bản cũ
4. **US1/AC4** **Given** ảnh đang mở, **When** tôi nhờ AI chỉnh, **Then** app hỏi đồng ý ở lần đầu, các thanh chạy tới vị trí mới, có dấu AI, lý do và cách hoàn tác
5. **US1/AC5** **Given** nhiều ảnh được chọn, **When** tôi áp một kiểu chỉnh rồi xuất, **Then** các ảnh có cùng thông số, tôi thấy tiến độ và dừng được giữa chừng
6. **US1/AC6** **Given** ảnh đã chỉnh bằng bản cũ, **When** tôi mở nó trong bản mới, **Then** màu phim, các thanh và dấu AI giống như đã lưu
7. **US1/AC7** **Given** cùng một ảnh và cùng thông số, **When** tôi xuất bằng bản cũ và bản mới, **Then** hai file có cùng điểm ảnh

---

### User Story 2 - Làm nhanh bằng bàn phím (Priority: P2)

Tôi lướt qua cả buổi chụp mà tay không rời bàn phím: đổi ảnh, thử màu phim, chỉnh sáng, nhờ AI, xuất.

**Why this priority**: Tiết kiệm nhiều thao tác nhất mỗi ngày, và chỉ có ích khi các việc ở story 1 đã chạy.

**Independent Test**: Chỉ dùng bàn phím để mở ảnh thứ hai, chọn Velvia, tăng sáng, hoàn tác một bước rồi xuất.

**Phím tắt**:

| Phím | Việc |
|---|---|
| ← → | Ảnh trước, ảnh sau |
| 1 … 9, 0 | Màu phim thứ 1 tới 9, bỏ màu phim |
| [ ] | Tối đi, sáng lên một nấc |
| ; ' | Lạnh hơn, ấm hơn một nấc |
| giữ \ | Xem ảnh gốc |
| Z | Phóng to 100%, về vừa khung |
| ⌘↩ | AI chỉnh ảnh |
| ⌘Z, ⇧⌘Z | Hoàn tác, làm lại |
| ⌘⌫ | Đặt lại ảnh |
| ⌘C, ⌘V | Chép kiểu chỉnh, dán vào ảnh đang mở hoặc các ảnh đã chọn |
| Dấu cách | Chọn hoặc bỏ chọn ảnh đang mở |
| ⌘A, Esc | Chọn tất cả, thôi chọn |
| ⌘E | Xuất ảnh đang mở, hoặc các ảnh đã chọn |
| ⌘O | Mở thư mục ảnh |
| ⌘/ | Bảng phím tắt |

**Acceptance Scenarios**:

1. **US2/AC1** **Given** ảnh đang mở, **When** tôi bấm từng phím trong bảng trên, **Then** app làm đúng việc đó, giống như bấm chuột
2. **US2/AC2** **Given** ảnh đang mở, **When** tôi bấm ⌘/, **Then** tôi thấy mọi phím tắt chia theo nhóm, và Esc đóng bảng
3. **US2/AC3** **Given** tôi chưa nhớ phím, **When** tôi mở menu của app hoặc rê chuột vào một nút, **Then** tôi thấy phím tắt của việc đó
4. **US2/AC4** **Given** tôi đã chép kiểu chỉnh của một ảnh, **When** tôi chọn vài ảnh và dán, **Then** các ảnh đó có cùng thông số, và một lần hoàn tác trả lại tất cả

---

### User Story 3 - Thông báo dễ thấy (Priority: P2)

Khi một việc xong hay lỗi, tôi thấy ngay mà không phải tìm dòng chữ nhỏ ở góc bảng. Khi đang ở app khác, máy báo cho tôi.

**Why this priority**: Bản hiện tại báo bằng dòng chữ nhỏ ở đáy bảng thông số, dễ bỏ lỡ.

**Independent Test**: Xuất một bộ có một ảnh hỏng, chuyển sang app khác trong lúc chờ, rồi quay lại.

**Acceptance Scenarios**:

1. **US3/AC1** **Given** tôi vừa xuất ảnh, **When** xuất xong, **Then** một thông báo nổi hiện trên vùng ảnh, nói đã xuất gì và có nút "Hiện trong Finder"
2. **US3/AC2** **Given** một thông báo thành công, **When** tôi không làm gì, **Then** nó tự mất sau vài giây, và không mất khi chuột đang ở trên nó
3. **US3/AC3** **Given** một việc bị lỗi, **When** thông báo hiện ra, **Then** nó khác hẳn thông báo thành công bằng cả biểu tượng, chữ và màu, ở lại tới khi tôi đóng hoặc lỗi được xử lý, và có nút làm tiếp như "Thử lại"
4. **US3/AC4** **Given** đang xuất nhiều ảnh, **When** tôi tiếp tục chỉnh ảnh khác, **Then** tiến độ và nút Dừng vẫn luôn nhìn thấy được
5. **US3/AC5** **Given** AI hoặc việc xuất đang chạy và tôi đang ở app khác, **When** việc đó xong hoặc lỗi, **Then** máy hiện thông báo của hệ thống, và bấm vào thì mở lại app
6. **US3/AC6** **Given** tôi vừa áp hoặc dán kiểu chỉnh cho nhiều ảnh, **When** thông báo hiện ra, **Then** nó có nút hoàn tác cho cả nhóm

---

### User Story 4 - Phóng to 100% để soi nét (Priority: P3)

Tôi phóng ảnh lên đúng kích thước thật để xem chỗ lấy nét, nhiễu và hạt phim, kéo ảnh để xem chỗ khác, rồi quay lại xem cả ảnh.

**Why this priority**: Hạt phim và độ nét không đánh giá được trên bản thu nhỏ, nhưng các việc khác không cần nó.

**Independent Test**: Phóng to một ảnh 24 megapixel, so một vùng với file xuất ra cùng thông số.

**Acceptance Scenarios**:

1. **US4/AC1** **Given** cả ảnh đang hiện vừa khung, **When** tôi bấm đúp vào một chỗ trên ảnh, **Then** chỗ đó hiện ở 100%, mỗi điểm ảnh của file ứng với một điểm của màn hình; bấm đúp lần nữa thì về vừa khung
2. **US4/AC2** **Given** ảnh đang vừa khung, **When** tôi bấm Z, **Then** giữa ảnh hiện ở 100%, và Z lần nữa thì về vừa khung
3. **US4/AC3** **Given** ảnh ở 100%, **When** tôi kéo chuột hoặc cuộn bằng hai ngón tay, **Then** ảnh di chuyển theo và không đi quá mép ảnh
4. **US4/AC4** **Given** ảnh ở 100%, **When** tôi đổi màu phim, kéo thanh hoặc giữ xem ảnh gốc, **Then** vùng đang xem đổi theo và giữ nguyên chỗ
5. **US4/AC5** **Given** ảnh ở 100%, **When** tôi xuất với cùng thông số, **Then** vùng đang xem có cùng điểm ảnh với file xuất, chỉ khác phần nén JPEG
6. **US4/AC6** **Given** ảnh đang mở, **When** tôi chụm hoặc xoè hai ngón trên trackpad, lăn bánh xe chuột, hoặc giữ ⌘ và cuộn, **Then** ảnh to nhỏ dần tại chỗ con trỏ, từ vừa khung tới 400%, và nhãn ghi đang ở bao nhiêu phần trăm (thêm 2026-12-28 theo yêu cầu của người dùng)
7. **US4/AC7** **Given** ảnh đang phóng ở mức bất kỳ, **When** tôi thu nhỏ hết cỡ, bấm đúp hoặc bấm Z, **Then** ảnh về vừa khung

### Edge Cases

- **EC1** Đang gõ ý muốn cho AI: các phím tắt không phải ⌘ là chữ bình thường, không đổi ảnh hay màu phim; ⌘Z, ⌘A, ⌘C và ⌘V là của ô chữ
- **EC2** Bộ gõ tiếng Việt đang bật (Telex, VNI): gõ ý muốn đúng dấu, Enter lúc đang ghép chữ không gửi đi, và phím tắt vẫn chạy khi không ở trong ô chữ
- **EC3** Hộp hỏi đồng ý hoặc bảng phím tắt đang mở: phím tắt không tác động tới ảnh phía sau
- **EC4** Bấm nhanh hoặc giữ ⌘E, ⌘↩: mỗi việc chỉ chạy một lần
- **EC5** Nhiều thông báo liền nhau: cùng một việc thì thay thông báo cũ, khác việc thì xếp chồng tối đa ba cái, và lỗi không bị thông báo thành công che mất
- **EC6** Cửa sổ nhỏ nhất 960×640, tên file rất dài: thông báo không che các nút chính, chữ được rút gọn
- **EC7** Người dùng không cho app hiện thông báo hệ thống: app vẫn báo trong cửa sổ và không hỏi lại
- **EC8** Thư mục trống, thư mục đã mất, ảnh hỏng, thẻ nhớ khoá ghi, thiếu Claude: mỗi trường hợp vẫn có câu hướng dẫn và nút xử lý như bản cũ
- **EC9** Chuyển qua thật nhanh giữa các ảnh bằng cách giữ → : app không đứng, và ảnh hiện ra cuối cùng đúng là ảnh đang chọn
- **EC11** Ảnh nhỏ hơn khung ở 100%: ảnh nằm giữa khung, không kéo được, không bị phóng quá kích thước thật
- **EC12** Đổi sang ảnh khác khi đang ở 100%: ảnh mới hiện vừa khung
- **EC10** Đóng app ngay sau khi chỉnh: lần chỉnh cuối vẫn được lưu

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: App PHẢI làm được mọi việc trong spec `001-raw-film-editor`; kịch bản và edge case của spec đó vẫn có hiệu lực
- **FR-002**: App PHẢI đọc và ghi cùng loại file bản chỉnh như bản cũ, không cần chuyển đổi
- **FR-003**: App PHẢI giữ hướng thiết kế "Bút sáp vàng": nền xám trung tính, màu vàng chỉ cho lựa chọn, việc chính và dấu AI
- **FR-004**: Mỗi phím tắt PHẢI hiện ở bảng phím tắt và ở menu hoặc chú thích của nút tương ứng, lấy từ cùng một nguồn để không lệch nhau
- **FR-005**: App PHẢI có thanh menu của macOS với các việc chính
- **FR-006**: Mọi việc PHẢI làm được bằng chuột; phím tắt chỉ là cách nhanh hơn
- **FR-007**: Thông báo PHẢI bằng tiếng Việt và nói người dùng làm gì tiếp; chi tiết kỹ thuật chỉ vào log
- **FR-008**: Khi giao diện mới đạt đủ story 1, dự án PHẢI bỏ giao diện cũ, không giữ hai bản song song

### Key Entities

- **Lệnh**: một việc người dùng làm được, có tên, nhóm và phím tắt; nút, menu và bảng phím tắt cùng dùng
- **Thông báo**: loại (thành công, đang chạy, lỗi), câu chính, nút làm tiếp, và việc sinh ra nó

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Chỉ bằng bàn phím, từ một ảnh đang mở: sang ảnh kế, chọn màu phim và ra lệnh xuất trong tối đa 3 lần bấm phím
- **SC-002**: Ảnh đổi trong vòng 0,1 giây khi kéo thanh, kể cả lần chậm nhất trong 100 lần đo
- **SC-003**: App mở ra và dùng được trong 1 giây, chưa tính thời gian đọc ảnh
- **SC-004**: Mở ảnh RAW dưới 3 giây và xuất một ảnh 24 megapixel dưới 6 giây, không chậm hơn bản cũ
- **SC-006**: Từ lúc bấm phóng to tới lúc thấy đủ nét ở 100%: dưới 0,5 giây với ảnh 24 megapixel
- **SC-005**: Người dùng nhận ra việc xuất đã xong hay lỗi mà không phải tìm, khi thử với 5 lần xuất

## Assumptions

- Người dùng yêu cầu dùng GPUI theo cách của dự án Rowlens. Yêu cầu này thay cho quy định chung về Tailwind ở dự án này
- Phần lõi đọc ảnh, màu phim, xuất file và gọi AI giữ nguyên; chỉ giao diện được viết lại
- Bố cục và màu giữ như bản hiện tại, vì người dùng đã chọn hướng này
- App chạy trên macOS của người dùng; chưa hỗ trợ hệ khác
- **Chưa làm ở bản này**: tự đổi phím tắt, bảng tìm lệnh, giao diện sáng, và những phần `001` đã để lại

## Checks *(mandatory)*

- **Data and permissions**: Như bản cũ: chỉ ghi file bản chỉnh và JPEG xuất ra, không đụng ảnh gốc. Dán kiểu cho nhiều ảnh hoàn tác được cả nhóm (US2/AC4). Ảnh chỉ gửi tới AI khi người dùng ra lệnh và đã đồng ý; vì là app mới nên có thể hỏi đồng ý lại một lần
- **States**: Đang tải khác với trống; lỗi luôn có cách làm tiếp (EC8, US3/AC3); mọi nút và thông báo dùng được ở 960×640 (EC6)
- **Compatibility**: Bản chỉnh đã lưu trong `.mauphim` mở được ngay (US1/AC6), ảnh xuất ra không đổi (US1/AC7)
