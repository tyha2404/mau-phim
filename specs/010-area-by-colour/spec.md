# Feature Specification: Vùng theo màu

**Feature Branch**: `010-area-by-colour`

**Created**: 2026-12-28

**Status**: Approved 2026-12-28 (người dùng giao quyền tự duyệt)

**Input**: Color mask của RapidRAW, theo yêu cầu của người dùng: "phải đảm bảo các tính năng hữu ích và phù hợp với người mới bắt đầu".

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Chỉ đổi trời, không đổi cây (Priority: P1)

Tôi bấm "Trời đậm hơn" nhưng ngọn cây và mái nhà cũng tối theo. Tôi bấm vào trời để app chỉ đổi màu đó.

**Why this priority**: Đây là chỗ dải chuyển và vòng tròn trông giả nhất, và tô tay bằng cọ thì khó với người mới.

**Independent Test**: Ảnh có trời xanh và cây nằm chung một vùng: sau khi bấm vào trời, trời đổi còn cây giữ nguyên.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** đang có một vùng, **When** tôi bấm "Chỉ đổi màu tôi chọn" rồi bấm vào trời, **Then** trong vùng đó chỉ phần có màu gần giống đổi, chuyển dần chứ không răng cưa
2. **US1/AC2** **Given** đã chọn màu, **When** tôi kéo thanh "Lấy màu gần giống", **Then** sang phải thì nhiều màu hơn được đổi, sang trái thì ít hơn
3. **US1/AC3** **Given** đã chọn màu, **When** tôi bấm "Đổi mọi màu", **Then** vùng trở lại như trước khi chọn màu
4. **US1/AC4** **Given** đã chọn màu, **When** tôi xuất, **Then** ảnh xuất giống bản xem

### Edge Cases

- **EC1** Đang chờ bấm màu mà đổi ý: bấm "Thôi" hoặc Esc; đổi ảnh hay gập nhóm thì tự thôi
- **EC2** App cũ không biết phần này nên không được ghi đè bản chỉnh
- **EC3** File mang số lạ: đưa về giới hạn
- **EC4** Bấm màu khi đang phóng 100%: vẫn chọn được
- **EC5** Kéo các thanh khác, đổi màu phim: phần được chọn không nhảy, vì màu so trên ảnh gốc

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Mỗi vùng có màu riêng của nó; vùng không chọn màu PHẢI cho ra ảnh như trước
- **FR-002**: Mọi câu chữ có tiếng Việt và tiếng Anh; mọi nút bấm được bằng bàn phím

### Key Entities

- **Màu của vùng**: màu đã bấm, và mức gần giống

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Kéo thanh khi có ba vùng theo màu vẫn khoảng 0,1 giây với ảnh 24 megapixel

## Out of Scope

- Cọ vẽ, nhận ra trời hay người bằng AI, hiện mặt nạ màu đỏ phủ lên ảnh
