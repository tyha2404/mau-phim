# Feature Specification: Sắp xếp lại giao diện

**Feature Branch**: `012-tool-tabs`

**Created**: 2026-12-28

**Status**: Approved 2026-12-28 (người dùng duyệt bố cục và bản vẽ)

**Input**: "Hãy setup lại UI/UX của ứng dụng (sau khi đã thêm nhiều tính năng mới)"

**Bản vẽ**: `mockup/index.html`, mở bằng trình duyệt; bấm được các mục và đổi được cỡ cửa sổ. Bản vẽ chỉ để xem bố cục; spec này là phần quyết định.

## Vì sao phải sắp xếp lại

Nhìn trên app thật ngày 2026-12-28:

- Mười tính năng nằm chung một cột cuộn. Ở 1440×900 không thấy "Kiểu của tôi" và "Cách xuất"; ở 960×640 thanh thứ ba bị che và không thấy nhóm nào.
- Nút dùng cho cả ảnh (hoàn tác, đặt lại, cắt, xem gốc) chiếm ba hàng ở đáy bảng.
- "So sánh" và "Giữ xem ảnh gốc" nghe giống nhau nhưng là hai việc khác nhau.
- Phóng to và làm lại chỉ có phím hoặc cử chỉ, không có nút.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Mỗi việc một mục (Priority: P1)

Bảng bên phải có năm mục luôn thấy: Màu, Chi tiết, Vùng, Xoá vết, Cắt. Tôi bấm mục nào thì chỉ thấy phần của việc đó.

**Why this priority**: Đây là chỗ rối nhất. Người mới phải cuộn mới biết app làm được gì.

**Independent Test**: Ở 960×640, đi tới từng tính năng chỉ bằng một lần bấm mục, rồi cuộn trong mục đó nếu cần.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** đang mở ảnh, **When** tôi bấm một mục hoặc bấm ⌘1 tới ⌘5, **Then** bảng chỉ hiện phần của mục đó và mục được tô sáng
2. **US1/AC2** **Given** tôi mở app, **When** ảnh hiện ra, **Then** mục Màu đang mở, có AI, Tự chỉnh, tên màu phim, ba thanh cơ bản và "Kiểu của tôi"
3. **US1/AC3** **Given** tôi mở Chi tiết, **When** nhìn bảng, **Then** thấy các thanh sáng tối, Từng màu, Đường cong, Nét và nhiễu, Biểu đồ, và thông tin chụp
4. **US1/AC4** **Given** đã chỉnh ở một mục, **When** tôi ở mục khác, **Then** mục đã chỉnh có một chấm; chấm vàng khi có thanh do AI kéo và chưa bị sửa
5. **US1/AC5** **Given** đang ở Vùng hoặc Xoá vết, **When** tôi bấm vào ảnh, **Then** đó là việc của mục đang mở; sang mục khác thì thôi
6. **US1/AC6** **Given** đang ở mục khác Màu, **When** nhìn ảnh, **Then** khay phim ẩn và ảnh lớn hơn; phím số vẫn chọn được màu phim

### User Story 2 - Nút dùng luôn nằm trên ảnh (Priority: P2)

Những việc tôi làm ở mọi mục nằm ở một thanh trên ảnh: Giữ, Loại, So hai ảnh, phóng to, xem ảnh gốc, hoàn tác, làm lại.

**Why this priority**: Trả lại chỗ cho bảng, và cho thấy những việc trước đây chỉ có phím.

**Independent Test**: Từ mục bất kỳ, hoàn tác, làm lại, phóng to và xem ảnh gốc bằng chuột.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** vừa kéo một thanh, **When** tôi bấm Hoàn tác rồi Làm lại, **Then** chỉnh sửa mất đi rồi trở lại; nút nào không có gì để làm thì bị khoá
2. **US2/AC2** **Given** ảnh vừa khung, **When** tôi bấm + hoặc −, **Then** ảnh to nhỏ quanh giữa khung; nút ở giữa ghi "Vừa" hoặc số phần trăm, bấm vào thì chuyển giữa vừa khung và 100%
3. **US2/AC3** **Given** ảnh đã chỉnh, **When** tôi giữ nút "Ảnh gốc", **Then** thấy ảnh gốc tới khi thả
4. **US2/AC4** **Given** cửa sổ hẹp, **When** nhìn thanh trên ảnh, **Then** nút chỉ còn hình, rê chuột thì hiện tên và phím

### User Story 3 - Xuất ảnh ở một chỗ (Priority: P2)

Ngay trên nút "Xuất ảnh" có một dòng nói ảnh sẽ được xuất ra sao. Bấm vào dòng đó để đổi.

**Independent Test**: Đổi sang "Đăng mạng" rồi xuất, từ mục bất kỳ, không phải cuộn.

**Acceptance Scenarios**:

1. **US3/AC1** **Given** đang ở mục bất kỳ trừ Cắt, **When** nhìn đáy bảng, **Then** thấy cách xuất hiện tại, "Đặt lại" và "Xuất ảnh"
2. **US3/AC2** **Given** tôi bấm dòng cách xuất, **When** chọn cỡ khác hoặc bỏ thông tin chụp, **Then** dòng đó đổi theo và lần xuất sau dùng lựa chọn mới

### User Story 4 - Dải ảnh gọn (Priority: P3)

Dải ảnh bên trái có tên thư mục với hình thư mục, bộ lọc, ảnh, rồi "Chọn nhiều ảnh". Phím tắt và VI/EN nằm chung một hàng ở đáy.

**Acceptance Scenarios**:

1. **US4/AC1** **Given** thư mục có nhiều ảnh, **When** tôi mở app ở 960×640, **Then** thấy ít nhất ba ảnh trọn vẹn, và vẫn bấm được đổi thư mục, chọn nhiều, phím tắt, ngôn ngữ

### Edge Cases

- **EC1** Đang cắt dở mà bấm mục khác: giữ khung cắt như bấm Xong; Hoàn tác thì lấy lại
- **EC2** Đang chọn nhiều ảnh: đáy bảng vẫn có "Áp kiểu này cho N ảnh" và "Xuất N ảnh"
- **EC3** Đổi sang ảnh khác: mục đang mở giữ nguyên, riêng Cắt thì về Màu
- **EC4** Chưa có ảnh, đang đọc hoặc ảnh hỏng: các mục bị khoá, không hiện thanh kéo giả
- **EC5** AI chỉnh xong khi tôi ở mục khác: không tự nhảy mục; chấm và thông báo cho biết đã xong
- **EC6** Khay phim ở cửa sổ hẹp là một hàng cuộn ngang; màu đang chọn luôn được cuộn vào tầm nhìn

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Không bỏ tính năng hay phím tắt nào đang có
- **FR-002**: Ảnh xuất và bản chỉnh đã lưu PHẢI giữ nguyên; đợt này chỉ đổi giao diện
- **FR-003**: Hình trên nút vẽ cùng một kiểu nét, không dùng ký tự hay emoji; nút chỉ có hình PHẢI có tên cho trình đọc màn hình và lời nhắc khi rê chuột
- **FR-004**: Mọi câu chữ có tiếng Việt và tiếng Anh, không bị cắt ở 960×640
- **FR-005**: Mục đang mở dùng nền xám sáng, không dùng vàng; vàng vẫn chỉ cho lựa chọn trên ảnh, việc chính và AI

## Success Criteria *(mandatory)*

- **SC-001**: Ở 960×640, mọi tính năng cách màn hình chính một lần bấm, cộng nhiều nhất một lần mở nhóm
- **SC-002**: Ở 1440×900, mục Màu không cần cuộn khi có hai kiểu đã lưu
- **SC-003**: Ở 960×640, ảnh trong mục Màu cao hơn hiện nay ít nhất 40 điểm khi ảnh dọc
- **SC-004**: Đổi mục không làm chậm việc kéo thanh

## Out of Scope

- Tính năng chỉnh ảnh mới, giao diện sáng, tự sắp xếp mục, đổi màu sắc hay phông chữ của app
