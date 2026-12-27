# Feature Specification: Xoá vết

**Feature Branch**: `009-heal-spots`

**Created**: 2026-12-28

**Status**: Approved 2026-12-28 (người dùng giao quyền tự duyệt)

**Input**: Phần heal của RapidRAW, theo yêu cầu của người dùng: "phải đảm bảo các tính năng hữu ích và phù hợp với người mới bắt đầu". RapidRAW có cả xoá vật thể bằng AI; đợt này chỉ xoá vết nhỏ bằng cách lấp từ chỗ bên cạnh, chạy trên máy.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Bấm vào vết là nó biến mất (Priority: P1)

Có đốm bụi trên trời, nốt mụn trên má, cọng rác trên cỏ. Tôi bấm vào nó và nó mất, chỗ đó trông tự nhiên.

**Why this priority**: Một vết nhỏ làm hỏng cả ảnh đẹp, và không thanh kéo nào sửa được.

**Independent Test**: Bấm vào một đốm đen trên nền trời: đốm mất, trời vẫn chuyển sắc đều.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** nhóm "Xoá vết" đang mở, **When** tôi bấm vào một vết, **Then** vết được lấp bằng chỗ bên cạnh, khớp sáng và màu xung quanh, phần còn lại của ảnh không đổi
2. **US1/AC2** **Given** đã xoá vài vết, **When** tôi xuất, **Then** ảnh xuất giống bản xem, và ảnh gốc giữ nguyên
3. **US1/AC3** **Given** vừa xoá một vết, **When** tôi bấm ⌘Z, **Then** đúng vết đó trở lại

---

### User Story 2 - Sửa lại khi chưa ưng (Priority: P2)

Chỗ lấp trông lạ, hoặc tôi bấm nhầm.

**Why this priority**: App tự chọn chỗ lấy mẫu nên có lúc sai.

**Independent Test**: Bấm "Lấp bằng chỗ khác": vết được lấp bằng phần khác của ảnh.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** vừa xoá một vết, **When** tôi bấm "Lấp bằng chỗ khác", **Then** app lấy mẫu ở chỗ khác
2. **US2/AC2** **Given** các vòng đánh dấu đang hiện, **When** tôi bấm vào một vòng, **Then** vết đó trở lại như cũ
3. **US2/AC3** **Given** các vết to nhỏ khác nhau, **When** tôi chọn cỡ Nhỏ, Vừa hoặc Lớn, **Then** lần bấm sau dùng cỡ đó, và vòng tròn theo con trỏ cho thấy trước

### Edge Cases

- **EC1** Ảnh đã cắt, xoay, lật hay nghiêng: xoá đúng chỗ đã bấm, và vẫn đúng khi đổi khung sau đó
- **EC2** Đang phóng 100%: bấm vẫn xoá, kéo vẫn dời ảnh
- **EC3** Dán kiểu, áp cho nhiều ảnh, lưu kiểu, nhờ AI: mỗi ảnh giữ vết của riêng nó
- **EC4** App cũ không biết phần này nên không được ghi đè bản chỉnh
- **EC5** File mang số lạ, quá nhiều vết, hoặc chỗ lấy mẫu nằm ngoài ảnh: đưa về giới hạn, không treo
- **EC6** Vết sát mép ảnh: vẫn lấp được
- **EC7** Bấm đúp theo thói quen: chỉ xoá một lần, không xoá rồi bỏ
- **EC8** Đủ số vết tối đa: app nói rõ

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Chỉ dùng điểm ảnh có sẵn trong chính ảnh đó, không gửi đi đâu
- **FR-002**: Khi nhóm gập lại, bấm và bấm đúp vào ảnh PHẢI như trước
- **FR-003**: Mọi câu chữ có tiếng Việt và tiếng Anh; mọi nút bấm được bằng bàn phím

### Key Entities

- **Vết**: chỗ trên ảnh gốc, bán kính, và chỗ lấy mẫu

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Bấm một vết, ảnh đổi trong 0,3 giây với ảnh 24 megapixel
- **SC-002**: Kéo thanh khi ảnh có 20 vết vẫn dưới 0,1 giây

## Out of Scope

- Xoá người hay vật lớn, tô vùng tự do, tự tìm vết, kéo chỗ lấy mẫu bằng tay
