# Feature Specification: Giả lập màu phim của nhiều hãng máy ảnh

**Feature Branch**: `013-camera-film-looks`

**Created**: 2026-12-29

**Status**: Approved 2026-12-29

**Input**: User description: "dựa vào sdd-tdd hãy làm tiếp phần thêm các giả lập màu film của nhiều hãng máy ảnh nôỉ tiếng"

## Clarifications

### Session 2026-12-29

- Q: Đưa những hãng máy ảnh / dòng giả lập màu nào vào Màu Phim? → A: 6 hãng máy ảnh tiêu biểu gồm Fujifilm (9 màu hiện có), Ricoh GR (5), Leica (5), Nikon (5), Sony (5), Canon (5) — tổng 34 màu phim.
- Q: Khay màu phim dưới ảnh và phím tắt `1…9, 0` hoạt động thế nào khi có nhiều hãng? → A: Có hàng nút chọn hãng ngay trên khay phim; mỗi hãng tối đa 9 màu nên ô Không phim (`0`) luôn đứng đầu và phím `1…9` chọn màu trong hãng đang xem.
- Q: Khi bấm "AI chỉnh ảnh", AI chọn màu phim trong phạm vi nào? → A: AI được chọn màu hợp nhất từ mọi hãng; chọn xong khay tự chuyển sang hãng đó và bảng Màu hiện rõ `"Hãng · Tên màu"`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Duyệt và áp màu phim theo từng hãng máy ảnh (Priority: P1)

Tôi mở ảnh và muốn thử chất màu đặc trưng của nhiều hãng máy ảnh nổi tiếng (Fujifilm, Ricoh GR, Leica, Nikon, Sony, Canon) mà khay dưới ảnh vẫn gọn, dễ hiểu cho người mới. Tôi bấm tên một hãng trên khay để xem trước các màu của hãng đó ngay trên tấm ảnh của mình, rồi chọn bằng chuột hoặc phím số.

**Why this priority**: Đây là giá trị cốt lõi của tính năng: mở rộng kho màu từ 1 hãng lên 6 hãng tiêu biểu mà không làm khay màu trở thành một dải cuộn dài gây choáng ngợp cho người mới.

**Independent Test**: Mở một ảnh, chuyển lần lượt qua 6 hãng trên khay màu phim, kiểm tra ảnh mẫu xem trước, bấm chọn màu bằng chuột và phím `1…9, 0`, kiểm tra tên `"Hãng · Tên màu"` cùng câu giải thích trên bảng Màu, rồi xuất ảnh.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** đang mở một ảnh ở mục Màu, **When** tôi nhìn khay màu dưới ảnh, **Then** thấy hàng nút 6 hãng (`Fujifilm`, `Ricoh GR`, `Leica`, `Nikon`, `Sony`, `Canon`), mặc định đang ở `Fujifilm` với ô `Không phim` đứng đầu kèm 9 màu của hãng đó
2. **US1/AC2** **Given** đang xem một hãng, **When** tôi bấm sang hãng khác (như `Ricoh GR` hay `Leica`), **Then** khay dưới ảnh đổi sang ô `Không phim` kèm 5 màu của hãng vừa bấm, mỗi ô đều có ảnh xem trước từ chính tấm ảnh đang mở
3. **US1/AC3** **Given** đang xem hãng bất kỳ trên khay, **When** tôi bấm một ô màu hoặc nhấn phím `1` tới số màu của hãng đó, **Then** ảnh lớn đổi sang màu phim đó, bảng Màu hiện tiêu đề dạng `"Hãng · Tên màu"` cùng câu mô tả một dòng dễ hiểu, và nhấn `0` đưa ảnh về `Không phim`
4. **US1/AC4** **Given** đã chọn một màu của hãng A rồi bấm sang xem hãng B trên khay (chưa chọn màu mới), **When** tôi nhìn khay và bảng Màu, **Then** ảnh lớn và bảng Màu vẫn giữ màu đang dùng của hãng A, đồng thời nút hãng A có dấu báo đang được dùng
5. **US1/AC5** **Given** đã chọn một màu thuộc hãng mới và kéo thanh Cường độ hoặc Hạt phim, **When** tôi giữ nút xem ảnh gốc hoặc xuất ảnh, **Then** ảnh xem trước khớp với ảnh xuất và thanh Cường độ điều chỉnh mượt từ 0% (như không phim) tới 100%

---

### User Story 2 - Mỗi hãng và mỗi màu có cá tính quang học rõ ràng, tự nhiên (Priority: P1)

Khi tôi chọn một màu của Ricoh GR, Leica, Nikon, Sony hay Canon, màu ảnh ra đúng tinh thần phong cách được mô tả (ví dụ đường phố tương phản mạnh, tráng tẩy bạc màu, chân dung dịu da, lá thu ấm, hay đen trắng giàu sắc độ) mà vùng trắng tinh, đen tuyền và màu da người không bị hỏng.

**Why this priority**: Thêm nhiều tên màu chỉ có ý nghĩa khi mỗi màu thực sự tạo ra sắc thái riêng biệt, an toàn với da người và dải sáng tối trên ảnh thật.

**Independent Test**: Áp toàn bộ 34 màu lên bảng màu chuẩn và ảnh mẫu có da người, bầu trời, vùng sáng trắng và bóng tối để kiểm chứng tính chất màu, độ tương phản, đen trắng và độ an toàn sắc độ.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** bộ 6 hãng máy ảnh, **When** kiểm tra danh mục màu của từng hãng, **Then** có đủ 34 màu gồm:
   - **Fujifilm (9)**: `Provia`, `Velvia`, `Astia`, `Classic Chrome`, `Classic Negative`, `Pro Neg Std`, `Eterna`, `Nostalgic Negative`, `Acros`
   - **Ricoh GR (5)**: `Positive Film`, `Negative Film`, `Bleach Bypass`, `Cross Process`, `High-Contrast B&W`
   - **Leica (5)**: `Classic`, `Contemporary`, `Eternal`, `Blue`, `Monochrome`
   - **Nikon (5)**: `Rich Tone Portrait`, `Dream`, `Melancholic`, `Sunday`, `Charcoal`
   - **Sony (5)**: `FL`, `IN`, `SH`, `VV2`, `BW`
   - **Canon (5)**: `Portrait`, `Landscape`, `Faithful`, `Autumn Hues`, `Monochrome`
2. **US2/AC2** **Given** một ảnh màu bất kỳ, **When** áp các màu đen trắng của từng hãng (`Acros`, `High-Contrast B&W`, `Leica · Monochrome`, `Charcoal`, `BW`, `Canon · Monochrome`) ở cường độ 100%, **Then** ảnh hoàn toàn không còn ám màu nhưng mỗi màu đen trắng vẫn giữ sắc độ xám trơn tru và độ tương phản khác nhau đúng mô tả
3. **US2/AC3** **Given** một ảnh có da người, bầu trời, điểm trắng và điểm đen, **When** áp từng màu trong 28 màu có sắc của 6 hãng, **Then** sắc độ sáng luôn tăng đơn điệu từ tối lên sáng (không bị đảo sáng), trắng giữ trắng, đen giữ đen, màu da không bị ngả xanh lá hay tím dị thường, và từng màu thể hiện đúng đặc trưng so với màu chuẩn (như `Bleach Bypass` bạc màu và tương phản cao, `Blue` và `Melancholic` ngả lạnh, `Autumn Hues` nhấn đỏ-cam-vàng, `SH` sáng dịu)

---

### User Story 3 - AI, kiểu đã lưu và chép kiểu hoạt động xuyên suốt mọi hãng (Priority: P2)

Khi tôi nhờ AI chỉnh ảnh, dán kiểu từ ảnh khác, áp một kiểu đã lưu, hoặc mở lại ảnh đã chỉnh từ trước, ứng dụng nhận diện đúng màu thuộc hãng nào và tự mở đúng hãng đó trên khay để tôi nhìn thấy ngay ô màu đang được chọn.

**Why this priority**: Giữ trải nghiệm liền mạch giữa chọn tay, gợi ý của AI và quản lý kiểu chỉnh trên cả bộ ảnh.

**Independent Test**: Nhờ AI gợi ý một màu không thuộc Fujifilm (hoặc mở lại ảnh / áp kiểu đã lưu mang màu của Leica, Ricoh GR…), kiểm tra khay tự chuyển tới đúng hãng, ô màu sáng viền vàng và hoàn tác đưa về trạng thái trước đó.

**Acceptance Scenarios**:

1. **US3/AC1** **Given** tôi ghi lời nhắn (như muốn ảnh đường phố gai góc hoặc đen trắng tương phản mạnh) và bấm "AI chỉnh ảnh", **When** AI trả về một màu thuộc bất kỳ hãng nào trong 6 hãng, **Then** ảnh áp đúng màu đó, bảng Màu hiện `"Hãng · Tên màu"` kèm lời giải thích của AI, và khay màu tự chuyển sang hãng tương ứng với ô màu được chọn
2. **US3/AC2** **Given** tôi lưu một kiểu chỉnh dùng màu của hãng mới vào "Kiểu của tôi" hoặc chép-dán sang nhiều ảnh, **When** tôi mở lại ảnh hoặc áp kiểu đó cho ảnh khác, **Then** màu phim được giữ nguyên và khay màu tự mở đúng hãng của màu đang dùng

---

### Edge Cases

- **EC1** Đang xem một hãng chỉ có 5 màu (như `Ricoh GR` hay `Leica`) mà nhấn phím `6`, `7`, `8` hoặc `9`: ứng dụng không làm gì và không báo lỗi, giữ nguyên màu hiện tại
- **EC2** Mở lại ảnh hoặc file kiểu chỉnh đã lưu từ các bản trước (9 màu Fujifilm cũ hoặc `Không phim`): màu ảnh hiển thị và ảnh xuất khớp hệt như trước, không bị lệch màu hay mất bản chỉnh
- **EC3** Bản chỉnh chứa mã màu phim lạ không có trong danh mục 6 hãng: ảnh vẫn mở bình thường như `Không phim`, không làm sập ứng dụng
- **EC4** Đổi ảnh sang một tấm đang dùng màu của hãng khác (ví dụ ảnh 1 dùng `Leica · Classic`, ảnh 2 chưa chỉnh): khi mở ảnh 1 khay tự nhảy sang `Leica`; khi sang ảnh 2 chưa có phim thì khay giữ nguyên hãng tôi đang xem để tiện áp tiếp cho cả loạt ảnh
- **EC5** Cửa sổ thu về kích thước nhỏ nhất 960×640 hoặc chuyển đổi qua lại giữa tiếng Việt và tiếng Anh: hàng nút chọn hãng và các ô màu không tràn khỏi khay, cuộn ngang được khi thiếu chỗ, mọi câu mô tả của cả 34 màu đều có đủ hai ngôn ngữ
- **EC6** Đang ở mục khác mục Màu (`Chi tiết`, `Vùng`, `Xoá vết`, `Cắt`) mà nhấn phím số `1…9, 0`: vẫn chọn màu trong hãng đang mở trên khay như hành vi trước đây

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Hệ thống PHẢI cung cấp 34 màu phim chia thành 6 hãng máy ảnh (`Fujifilm`, `Ricoh GR`, `Leica`, `Nikon`, `Sony`, `Canon`), trong đó mỗi hãng có không quá 9 màu để toàn bộ màu trong hãng đang xem đều chọn được bằng phím `1…9` (và `0` cho `Không phim`)
- **FR-002**: 9 màu Fujifilm đã có từ các phiên bản trước PHẢI giữ nguyên mã nhận diện và công thức màu để mọi bản chỉnh đã lưu cho ra kết quả không đổi
- **FR-003**: Toàn bộ 25 màu mới PHẢI được tự dựng theo cảm nhận thị giác về phong cách màu, không sao chép dữ liệu độc quyền, bảng tra màu hay phần mềm của bất kỳ hãng máy ảnh nào; tài liệu sản phẩm nêu rõ tên hãng chỉ dùng để mô tả phong cách và ứng dụng không liên kết với các hãng đó
- **FR-004**: Khay màu dưới ảnh (ở mục Màu) PHẢI có hàng chọn hãng đặt ngay phía trên hàng ô xem trước; nút hãng đang mở dùng nền xám sáng của nhóm công cụ, còn màu vàng bút sáp chỉ dùng cho ô màu phim đang chọn và dấu báo hãng có màu đang áp trên ảnh
- **FR-005**: Khi ảnh đang áp một màu phim (trừ `Không phim`), tiêu đề màu trong bảng Màu PHẢI hiển thị rõ cả tên hãng và tên màu (`"Hãng · Tên màu"`) để người dùng luôn biết mình đang dùng màu của hãng nào ngay cả khi khay đang xem thử hãng khác
- **FR-006**: Mọi tên giao diện và câu giải thích một dòng của cả 34 màu phim PHẢI có đầy đủ tiếng Việt và tiếng Anh tự nhiên, dễ hiểu cho người mới, và mọi nút chọn hãng đều điều khiển được bằng bàn phím cùng nhãn cho trình đọc màn hình
- **FR-007**: Tính năng gợi ý bằng AI và hệ thống thanh menu trên macOS PHẢI bao gồm đầy đủ 34 màu của cả 6 hãng

### Key Entities

- **Hãng màu phim (Film Maker)**: Nhóm phong cách theo một hãng máy ảnh (mã hãng, tên hiển thị, danh sách tối đa 9 màu thuộc hãng đó)
- **Màu phim (Film Look)**: Một phong cách màu cụ thể thuộc một hãng (mã nhận diện duy nhất không đổi theo thời gian, hãng sở hữu, tên màu, câu mô tả ngắn bằng tiếng Việt và tiếng Anh, và bộ đặc tính biến đổi ánh sáng – màu sắc hoặc đen trắng)

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Người mới có thể chuyển sang bất kỳ hãng nào trong 6 hãng và áp thử một màu trong số 34 màu chỉ với tối đa 2 lần bấm chuột (1 lần chọn hãng, 1 lần chọn màu) hoặc 1 lần bấm hãng + 1 phím số
- **SC-002**: 100% ảnh đã chỉnh bằng 9 màu Fujifilm ở các phiên bản trước giữ nguyên kết quả điểm ảnh khi mở lại và xuất ảnh
- **SC-003**: Khi mở một ảnh RAW 24 megapixel hoặc đổi sang hãng khác, bộ ảnh mẫu thu nhỏ của hãng đang xem hiển thị đầy đủ trên khay mà không làm khựng thao tác kéo thanh (vẫn phản hồi tức thì khoảng 0,1 giây)
- **SC-004**: Ở kích thước cửa sổ nhỏ nhất 960×640, cả hàng chọn hãng, hàng ô xem trước màu phim, ảnh chính và nút Xuất ảnh đều hiển thị rõ và dùng được mà không phải cuộn cả cửa sổ

## Assumptions

- Tên riêng của các hãng (`Fujifilm`, `Ricoh GR`, `Leica`, `Nikon`, `Sony`, `Canon`) và tên riêng quốc tế của các chế độ màu (`Velvia`, `Bleach Bypass`, `Rich Tone Portrait`, `FL`…) được giữ nguyên ở cả giao diện tiếng Việt và tiếng Anh để người dùng dễ đối chiếu với máy ảnh thật; phần câu mô tả bên dưới được dịch đầy đủ sang hai ngôn ngữ.
- Hãng đang xem trên khay là trạng thái xem tạm trong phiên làm việc (mặc định mở theo màu của ảnh đang mở, hoặc `Fujifilm` nếu ảnh chưa dùng phim), không cần ghi thêm trường mới vào file bản chỉnh của ảnh.

## Checks *(mandatory)*

- **Data and permissions**: Bản chỉnh trong `.mauphim` và file kiểu chỉnh đã lưu vẫn dùng đúng trường tên mã màu phim dạng chuỗi như hiện tại, không thay đổi phiên bản định dạng lưu trữ và không bao giờ đụng tới ảnh gốc.
- **States**: Khi chưa mở ảnh, đang đọc ảnh hoặc ảnh lỗi thì khay màu phim ẩn như hiện nay; khi ảnh vừa mở mà ảnh mẫu thu nhỏ đang dựng thì các ô màu và nút hãng vẫn bấm chọn ngay được bằng tên; ở cửa sổ 960×640 hàng chọn hãng và hàng ô màu đều không che khuất ảnh hay cắt mất chữ.
- **Compatibility**: Toàn bộ bản chỉnh, kiểu cá nhân và lịch sử gợi ý AI từ bản 0.1.0 tới 0.3.2 mở lại bình thường với kết quả điểm ảnh giữ nguyên 100%.

<!--
  Every acceptance scenario keeps its id (US1/AC1) and every edge case too (EC1), in bold at the start of its list item.
  Give new ones the next free number, and never reuse or renumber an id: scripts/tdd check looks for a test of each.
-->
