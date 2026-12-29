# Research: Giả lập màu phim của nhiều hãng máy ảnh

## 1. Mô hình màu cho 5 hãng máy ảnh mới trong `mau-phim-core`

- **Decision**: Giữ nguyên bộ máy biến đổi màu `Film` hiện có trong `crates/core/src/film.rs` (đường cong đơn điệu 5 điểm trong sRGB, xoay sắc / nhân độ đậm / cộng độ sáng trên 8 dải góc sắc `OKLCh`, mật độ màu `density`, cơ chế bảo vệ da và bầu trời `spare`, pha màu vùng tối/sáng `shadows`/`highlights` trong `OKLab`, hoặc trọng số kênh tuyến tính `[r, g, b]` cho đen trắng `Tone::Mono`) để định nghĩa thêm 25 màu mới của 5 hãng (`Ricoh GR`, `Leica`, `Nikon`, `Sony`, `Canon`), nâng tổng danh mục lên 34 màu trên 6 hãng.
- **Rationale**:
  - Bộ máy `OKLab`/`OKLCh` kèm `in_gamut` (co chroma nhị phân thay vì cắt kênh RGB) đã được kiểm chứng trên ảnh RAW 24 MP với tốc độ ~0,01 giây mỗi bước kéo thanh và không làm bệt màu hay gãy chuyển sắc.
  - Tự dựng thông số quang học theo mắt nhìn đảm bảo 100% mã nguồn mở sạch (AGPL-3.0), không chứa LUT hay dữ liệu firmware độc quyền của bất kỳ hãng nào (`FR-003`).
  - Giữ nguyên cấu trúc và thứ tự 9 phần tử đầu của Fujifilm giúp toàn bộ bản chỉnh cũ và bộ golden hash trong `crates/service/tests/compat.rs` khớp tuyệt đối từng điểm ảnh (`FR-002`, `SC-002`).
- **Alternatives considered**:
  - *Nhúng bảng 3D LUT (`.cube`)*: Từ chối vì làm phình kích thước gói cài đặt, khó kiểm chứng nguồn gốc bản quyền từng file LUT và không tận dụng được cơ chế bảo vệ màu da `spare` sẵn có.

## 2. Bố cục khay màu phim theo hãng và kích thước ô ổn định

- **Decision**:
  - Bổ sung `Maker` (`Fujifilm`, `Ricoh`, `Leica`, `Nikon`, `Sony`, `Canon`) gắn vào mỗi `Film` (`pub maker: Maker`).
  - Trong `crates/app/src/films.rs`, đặt hàng 6 nút hãng (`maker-fujifilm`, `maker-ricoh`, `maker-leica`, `maker-nikon`, `maker-sony`, `maker-canon`) cao gọn (`26px`) ngay trên hàng ô xem trước trong cùng khay `TRAY`.
  - Bề rộng mỗi ô xem trước vẫn tính theo lưới chuẩn 10 cột `((room - 8. * 9.) / 10.).max(74.)` và `w(px(cell)).flex_shrink_0()` cho mọi hãng (dù hãng đang xem có 9 màu hay 5 màu).
- **Rationale**:
  - Cố định chiều rộng/cao của ô theo lưới 10 ô giúp chiều cao khay màu không bao giờ giật lên xuống khi chuyển giữa `Fujifilm` (10 ô gồm `Không phim`) và 5 hãng còn lại (6 ô gồm `Không phim`), giữ khung ảnh chính đứng yên.
  - Ở cửa sổ nhỏ nhất `960×640`, bề rộng lòng khay là `532px`, đủ chỗ cho cả 6 nút hãng trên một hàng không cắt chữ cả ở tiếng Việt và tiếng Anh (`SC-004`, `EC5`).
  - Nút hãng đang mở dùng nền xám sáng `FACE` (như tab công cụ ở spec 012), còn dấu chấm tròn vàng `WAX` chỉ hiện trên hãng có màu đang áp lên ảnh (`FR-004`, tuân thủ *The Bút Sáp Rule*).
- **Alternatives considered**:
  - *Chia đều `flex_1` theo số lượng màu của từng hãng*: Từ chối vì khi chuyển từ Fujifilm (10 ô) sang Leica (6 ô), ô ảnh mẫu phình to gấp rưỡi làm ảnh chính bị co nhỏ đột ngột.
  - *Một hộp chọn thả xuống (dropdown) cho hãng*: Từ chối vì tốn 2 lần bấm chỉ để xem có những hãng nào và che mất ảnh khi mở danh sách.

## 3. Dựng ảnh mẫu thu nhỏ theo hãng đang xem (Lazy per-maker samples)

- **Decision**: Khi mở ảnh mới, `Workspace` xoá bộ `samples` của ảnh cũ, đồng bộ `self.maker` sang hãng của màu đang lưu trên ảnh đó (nếu ảnh đang là `none` hoặc mã lạ thì giữ nguyên `self.maker` hiện tại; lúc mới mở app mặc định là `Maker::Fujifilm`), rồi chỉ dựng ảnh mẫu cho `"none"` và các màu thuộc `self.maker`. Khi người dùng bấm sang hãng khác (hoặc AI/menu/paste đổi sang hãng khác), một hàm `ensure_samples(cx)` sẽ dựng bổ sung các màu chưa có trong `self.samples` của hãng mới cho cùng `photo_round`.
- **Rationale**:
  - Mở ảnh RAW 24 MP vẫn chỉ dựng đúng 6–10 ảnh mẫu nhỏ (240 px) thay vì 35 ảnh cùng lúc, giữ nguyên mức bộ nhớ ~0,8 GB và độ mượt khi kéo thanh (`SC-003`).
  - Các ảnh mẫu đã dựng của hãng trước được giữ trong `self.samples` của tấm ảnh đang mở nên bấm quay lại hãng vừa xem sẽ hiện tức thì không phải dựng lại.
- **Alternatives considered**:
  - *Dựng sẵn cả 35 ảnh mẫu ngay khi mở ảnh*: Từ chối vì tốn gấp 3,5 lần CPU nền mỗi lần bấm phím mũi tên lướt nhanh qua dải ảnh.

## 4. Phím tắt `1…9, 0` và thanh menu macOS cho cả 34 màu

- **Decision**:
  - Phím `0` (`PickFilm(0)`) luôn chọn `"none"`; phím `1…9` (`PickFilm(1)..=PickFilm(9)`) chọn màu thứ `1…9` của `self.maker` đang mở trên khay (nếu hãng chỉ có 5 màu thì `PickFilm(6..=9)` không làm gì — `EC1`).
  - Thêm hành động `ChooseFilm(&'static str)` (hoặc chỉ số trong `FILMS`) cho thanh menu macOS `Chỉnh màu → Màu phim`: mục đầu là `Không phim` (`PickFilm(0)`), tiếp theo là 6 menu con theo 6 hãng. Hãng đang mở trên khay gắn `PickFilm(1..=k)` để macOS hiển thị phím `1…k` ngay cạnh tên màu; các hãng còn lại gắn `ChooseFilm` để người dùng có thể chọn bất kỳ màu nào trong 34 màu từ thanh menu (`FR-007`). Khi đổi `self.maker` hoặc ngôn ngữ, cập nhật lại `cx.set_menus(menus(self.settings.language, self.maker))`.
- **Rationale**:
  - Vừa giữ thói quen bấm một phím số duy nhất không cần tổ hợp phím phức tạp cho người mới, vừa đảm bảo thanh menu macOS liệt kê đủ 34 màu và hiển thị đúng phím tắt của hãng đang mở.
- **Alternatives considered**:
  - *Chỉ liệt kê hãng đang mở trong thanh menu macOS*: Từ chối vì trái với `FR-007` và khiến người dùng mở menu không nhìn thấy các hãng còn lại.

## 5. Mở rộng gợi ý AI cho toàn bộ 34 màu

- **Decision**: `crates/service/src/ai.rs` vốn đã sinh JSON Schema `enum` và danh sách mô tả động từ `film::FILMS`; cập nhật phần mô tả gửi cho Claude thành `- <id>: <Hãng> · <Tên màu>. <Mô tả>` để Claude hiểu rõ phong cách từng hãng và chọn tự nhiên trong cả 34 màu. Mở rộng `crates/app/tests/fake-claude.py` để trả về một màu thuộc hãng mới khi lời nhắn có từ khoá thử nghiệm tương ứng (giữ nguyên mặc định `"nostalgic-neg"` cho các lời nhắn hiện có để mọi test AI cũ không đổi).
- **Rationale**:
  - Tận dụng luồng JSON Schema chặt chẽ sẵn có; không cần thay đổi giao thức gọi `claude` hay cấu trúc `Suggestion` lưu trong `.mauphim`.
