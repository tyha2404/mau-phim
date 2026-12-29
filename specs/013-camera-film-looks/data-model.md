# Data Model: Giả lập màu phim của nhiều hãng máy ảnh

## 1. `Maker` (`crates/core/src/film.rs`)

Đại diện cho một hãng máy ảnh sở hữu nhóm phong cách màu phim.

| Field / Variant | Type | Rules & Invariants |
|---|---|---|
| `Maker::Fujifilm` | enum variant | `id() = "fujifilm"`, `name() = "Fujifilm"` — 9 màu (mặc định khi khởi động) |
| `Maker::Ricoh` | enum variant | `id() = "ricoh"`, `name() = "Ricoh GR"` — 5 màu |
| `Maker::Leica` | enum variant | `id() = "leica"`, `name() = "Leica"` — 5 màu |
| `Maker::Nikon` | enum variant | `id() = "nikon"`, `name() = "Nikon"` — 5 màu |
| `Maker::Sony` | enum variant | `id() = "sony"`, `name() = "Sony"` — 5 màu |
| `Maker::Canon` | enum variant | `id() = "canon"`, `name() = "Canon"` — 5 màu |
| `Maker::ALL` | `[Maker; 6]` | Thứ tự cố định trên hàng nút chọn hãng và thanh menu macOS |

**Validation rules**:
- Mỗi `Maker` có từ 1 đến tối đa 9 `Film` trong `FILMS` (`1 <= films_of(maker).count() <= 9`) để toàn bộ màu trong hãng đều gán được vào phím `1…9`.

## 2. `Film` (`crates/core/src/film.rs`)

Một phong cách giả lập màu phim cụ thể.

| Field | Type | Rules & Invariants |
|---|---|---|
| `id` | `&'static str` | Chuỗi định danh ổn định dùng trong `Params.film`, file `.mauphim`, file kiểu chỉnh và JSON Schema của AI. Duy nhất trên toàn bộ `FILMS`, khác `"none"`. |
| `maker` | `Maker` | Hãng sở hữu phong cách màu này. |
| `name` | `&'static str` | Tên ngắn hiển thị dưới ô xem trước trên khay (ví dụ `"Velvia"`, `"Bleach Bypass"`, `"Classic"`, `"FL"`). |
| `description` | `Both` | Câu giải thích một dòng cho người mới bằng cả tiếng Việt (`vi`) và tiếng Anh (`en`), đều không rỗng. |
| `curve` | `[f32; 5]` | 5 mốc đường cong sáng tại `0, ¼, ½, ¾, 1`, tăng nghiêm ngặt để độ sáng đầu ra luôn đơn điệu. |
| `tone` | `Tone` | `Tone::Colour(Colours)` (28 màu có sắc) hoặc `Tone::Mono([f32; 3])` (6 màu đen trắng, mỗi hãng có đúng 1 màu đen trắng ở cuối nhóm). |

**Derived presentation**:
- `Film::title(&self) -> String`: `format!("{} · {}", self.maker.name(), self.name)` — hiển thị ở tiêu đề màu trong bảng Màu (`FR-005`).

### Danh mục 34 `Film` cố định

1. **Fujifilm (9)** *(giữ nguyên ID và thông số quang học từ v0.1.0–v0.3.2)*:
   `provia`, `velvia`, `astia`, `classic-chrome`, `classic-neg`, `pro-neg-std`, `eterna`, `nostalgic-neg`, `acros`
2. **Ricoh GR (5)**:
   `ricoh-positive` (*Positive Film*), `ricoh-negative` (*Negative Film*), `ricoh-bleach` (*Bleach Bypass*), `ricoh-cross` (*Cross Process*), `ricoh-bw` (*High-Contrast B&W*)
3. **Leica (5)**:
   `leica-classic` (*Classic*), `leica-contemporary` (*Contemporary*), `leica-eternal` (*Eternal*), `leica-blue` (*Blue*), `leica-monochrome` (*Monochrome*)
4. **Nikon (5)**:
   `nikon-rich-portrait` (*Rich Tone Portrait*), `nikon-dream` (*Dream*), `nikon-melancholic` (*Melancholic*), `nikon-sunday` (*Sunday*), `nikon-charcoal` (*Charcoal*)
5. **Sony (5)**:
   `sony-fl` (*FL*), `sony-in` (*IN*), `sony-sh` (*SH*), `sony-vv2` (*VV2*), `sony-bw` (*BW*)
6. **Canon (5)**:
   `canon-portrait` (*Portrait*), `canon-landscape` (*Landscape*), `canon-faithful` (*Faithful*), `canon-autumn` (*Autumn Hues*), `canon-monochrome` (*Monochrome*)

## 3. Trạng thái giao diện & Lưu trữ (`Workspace` & `Params`)

- **`Params.film: String`** *(không đổi định dạng JSON)*:
  - `"none"` hoặc `Film.id`.
  - Không tăng `Edit.version`: bản chỉnh chỉ đổi màu phim vẫn lưu ở `version: 1` (hoặc phiên bản tương ứng với các công cụ khác đang dùng trên ảnh).
  - Nếu `film::by_id(&params.film)` trả về `None` (ví dụ `"none"` hoặc mã lạ từ bản khác), phần lõi coi như không áp màu phim (`EC3`).
- **`Workspace.maker: Maker`** *(trạng thái phiên trong bộ nhớ, không ghi đĩa)*:
  - Khởi tạo là `Maker::Fujifilm`.
  - **Chuyển trạng thái**:
    1. Bấm nút hãng `M` trên khay → `self.maker = M` (không đổi `params.film`, kích hoạt dựng mẫu còn thiếu của `M` — `US1/AC2`, `US1/AC4`).
    2. Mở ảnh mới, hoàn tác/làm lại, nhận kết quả AI, dán kiểu chỉnh, chọn kiểu đã lưu, hoặc chọn màu từ thanh menu macOS: nếu `params.film` khớp một `Film` có `film.maker = M` thì cập nhật `self.maker = M` để khay hiện đúng hãng đang áp; nếu `params.film == "none"` thì giữ nguyên `self.maker` đang xem (`US3/AC1`, `US3/AC2`, `EC4`).
