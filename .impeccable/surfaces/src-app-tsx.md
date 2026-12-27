---
version: 1
slug: "src-app-tsx"
primary_target: "src/App.tsx"
related_targets: []
---

Scope: cửa sổ chính của Màu Phim. Mode: operate. Chi tiết công việc: specs/001-raw-film-editor/ui-brief.md.
Người dùng chọn hướng này ngày 2026-12-27 trên trang chọn giao diện; bản phác: .impeccable/mocks/decision/contact.html

## Direction contract

- **THESIS:** Bàn chọn ảnh có một cây bút sáp vàng: chỗ nào có nét vàng là chỗ đã được chọn hoặc được AI chỉnh. Không làm bảng xám với một màu nhấn rải khắp nơi.
- **OWN-WORLD:** Xám than trung tính (#3a3a3a quanh ảnh, #2a2a2a bảng, #0e0e0e dải ảnh), chữ Archivo gần trắng, vàng bút sáp #ffd21f chỉ dành cho lựa chọn, việc chính và dấu AI. Nét vẽ tay bằng SVG; các điều khiển vẫn là loại quen thuộc.
- **STORY:** Chọn một ảnh, thử màu phim ngay trên chính ảnh đó, để AI kéo thanh hoặc tự kéo, so với ảnh gốc, rồi xuất.
- **FIRST VIEWPORT:** Dải ảnh hai cột bên trái, ảnh lớn ở giữa, chín màu phim dưới ảnh, bảng thông số bên phải với nút chính ở trên và Xuất ảnh ở đáy. Vòng bút sáp quanh ảnh đang mở được vẽ ra khi chọn.
- **FORM:** Ứng viên số 1 (tờ in thử đánh dấu bút sáp), seed:6e108f9e3076a114
- **FINISH:** "unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance"
