# Implementation Plan: Giả lập màu phim của nhiều hãng máy ảnh

**Branch**: `013-camera-film-looks` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-29

## Summary

Mở rộng kho giả lập màu phim từ 9 màu Fujifilm lên **34 màu của 6 hãng máy ảnh nổi tiếng** (`Fujifilm` 9, `Ricoh GR` 5, `Leica` 5, `Nikon` 5, `Sony` 5, `Canon` 5). Phần lõi (`crates/core`) gắn `Maker` cho từng `Film` và định nghĩa 25 công thức màu/đen trắng mới trên không gian `OKLab`/`OKLCh` mà không động tới công thức và ID của 9 màu cũ. Phần dịch vụ (`crates/service`) đưa cả 34 màu kèm tên hãng vào lời nhắc và JSON Schema của AI. Phần giao diện (`crates/app`) thêm hàng chọn hãng ngay trên hàng ô xem trước trong khay phim, dựng ảnh mẫu theo hãng đang mở để giữ tốc độ, giữ phím `0` (`Không phim`) và `1…9` cho các màu của hãng đang xem, cập nhật tiêu đề bảng Màu thành `"Hãng · Tên màu"` và đưa đủ 6 nhóm hãng lên thanh menu macOS.

## Technical Context

**Language/Version**: Rust, edition 2024, toolchain theo `rust-toolchain.toml`

**Primary Dependencies**: không thêm thư viện ngoài mới (`gpui-kit`, `rawler`, `image`, `rayon`, `serde`, `serde_json` giữ nguyên)

**Storage**: giữ nguyên JSON trong `.mauphim/<ảnh>.json` và thư mục kiểu cá nhân (`Params.film` vẫn là chuỗi `id`, không tăng `Edit.version`); hãng đang xem trên khay là trạng thái trong phiên làm việc

**Testing**: `cargo test` qua hai suite trong `.specify/tdd.json`: `@rust` (unit + integration) và `@app` (GPUI E2E `*_ui_tests.rs` với `fake-claude.py`)

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: mở ảnh RAW 24 MP chỉ dựng bộ mẫu của hãng đang xem (6–10 mẫu 240 px); đổi hãng dựng 5 mẫu mới trong nền không chặn giao diện; kéo thanh vẫn phản hồi khoảng 0,1 giây

**Constraints**: dùng trọn vẹn ở cửa sổ `960×640`; mọi câu chữ hiển thị có đủ tiếng Việt và tiếng Anh (`every_text_has_two_languages`); tuân thủ *The Xám Trung Tính Rule* và *The Bút Sáp Rule* trong `DESIGN.md`; 100% ảnh xuất của 9 màu cũ khớp golden hash

**Scale/Scope**: 6 hãng máy ảnh, 34 màu phim (28 màu có sắc, 6 màu đen trắng), mỗi hãng tối đa 9 màu

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Spec First**: Đạt — `spec.md` đã được người dùng duyệt ngày 2026-12-29 với đầy đủ mã `US1/AC1..5`, `US2/AC1..3`, `US3/AC1..2` và `EC1..6`.
- **II. Test First (NON-NEGOTIABLE)**: Đạt — Kế hoạch kiểm thử bao phủ đủ cả 3 cấp (`unit`, `integration`, `e2e`), có ít nhất một E2E test cho từng user story (`US1`, `US2`, `US3`), và mọi kịch bản / edge case đều gắn với test tự động thực sự qua `scripts/tdd red` → `green`.
- **III. Safe by Default**: Đạt — Toàn bộ công thức màu tự dựng theo mắt nhìn, không sao chép dữ liệu độc quyền của hãng; không gửi thêm thông tin cá nhân nào cho AI; mã màu lạ từ bên ngoài được xử lý an toàn như không phim (`EC3`); không bao giờ chạm tới ảnh gốc.

## Design

- **Phần lõi (`crates/core/src/film.rs`)**:
  - Thêm `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)] pub enum Maker { #[default] Fujifilm, Ricoh, Leica, Nikon, Sony, Canon }` với `Maker::ALL`, `Maker::id(self)` và `Maker::name(self)`.
  - Thêm trường `pub maker: Maker` và hàm `pub fn title(&self) -> String` (`"{maker} · {name}"`) trên `Film`; thêm `pub fn by_maker(maker: Maker) -> impl Iterator<Item = &'static Film>`.
  - Mở rộng `FILMS` thành `[Film; 34]`: 9 phần tử đầu giữ nguyên từng con số của Fujifilm; tiếp theo là 5 màu `Ricoh GR`, 5 màu `Leica`, 5 màu `Nikon`, 5 màu `Sony`, 5 màu `Canon` (mỗi hãng kết thúc bằng 1 màu đen trắng đặc trưng).
  - Cập nhật ví dụ trực quan `crates/core/examples/contact_sheet.rs` để xuất được bảng mẫu nhiều hàng cho cả 34 màu.
- **Phần dịch vụ (`crates/service/src/ai.rs` & `crates/app/tests/fake-claude.py`)**:
  - Trong `ai::prompt`, ghi rõ hãng kèm tên và mô tả (`- {id}: {} · {}. {}`, `f.maker.name()`, `f.name`, `f.description.vi`) để AI phân biệt các màu trùng tên ngắn giữa các hãng (như `Leica · Monochrome` và `Canon · Monochrome`).
  - Trong `fake-claude.py`, khi lời nhắn chứa từ khoá thử nghiệm của hãng mới (ví dụ `"ricoh"` hoặc `"đường phố"`), trả về `"ricoh-positive"`; các lời nhắn khác giữ nguyên `"nostalgic-neg"` để không ảnh hưởng test cũ.
- **Phần giao diện (`crates/app`)**:
  - `Workspace` giữ `pub(crate) maker: Maker` (mặc định `Maker::Fujifilm`).
  - Hàm đồng bộ hãng `sync_maker(&mut self, cx)`: nếu `film::by_id(&self.params().film)` trả về `Some(f)` và `self.maker != f.maker` thì đổi `self.maker = f.maker`, cập nhật thanh menu macOS và gọi `ensure_samples(cx)`. Gọi `sync_maker` khi mở ảnh xong, nhận kết quả AI, hoàn tác/làm lại, đặt lại, dán kiểu, áp kiểu đã lưu hoặc chọn màu từ menu. Khi ảnh mở ra có `film == "none"`, giữ nguyên `self.maker` đang xem (`EC4`).
  - `pick_maker(&mut self, maker: Maker, cx)`: đổi `self.maker = maker`, đưa thanh cuộn ngang của hàng ô màu về đầu, cập nhật menu macOS và gọi `ensure_samples(cx)` để dựng bổ sung những mẫu của hãng đó chưa có trong `self.samples`.
  - `crates/app/src/films.rs`:
    - `for_maker(maker: Maker)` trả về `"none"` kèm các màu của `maker` (tối đa 1 + 9 = 10 ô).
    - Vẽ hàng nút 6 hãng (`id = "maker-{maker.id()}"`, `Role::Tab`) ngay trên hàng ô xem trước: hãng đang mở có nền `FACE` và chữ `INK` đậm; hãng chứa màu đang áp trên ảnh có chấm tròn vàng `WAX` (`5px`) và chú thích trình đọc màn hình.
    - Giữ kích thước mỗi ô xem trước cố định theo lưới 10 cột `((room - 8. * 9.) / 10.).max(74.)` để chiều cao khay không đổi khi chuyển giữa hãng 9 màu và hãng 5 màu.
  - Tiêu đề màu trong bảng Màu (`workspace.rs`): dùng `film.title()` (`"Hãng · Tên màu"`) thay vì chỉ `film.name`, giữ nguyên `"Không phim" / "No film"` khi chưa chọn phim (`FR-005`).
  - `crates/app/src/commands.rs`:
    - `PickFilm(0..=9)` giữ phím `0` và `1…9`, áp vào `films::for_maker(this.maker).nth(n)` (vượt quá số ô của hãng đang xem thì bỏ qua — `EC1`).
    - Thêm `ChooseFilm(pub usize)` (chỉ số trong `FILMS`) cho thanh menu macOS `Chỉnh màu → Màu phim`: gồm `Không phim` (`PickFilm(0)`) và 6 menu con theo `Maker::ALL`. Hãng trùng `maker` hiện tại dùng `PickFilm(1..=k)` để hiện phím tắt `1…k`, các hãng khác dùng `ChooseFilm(idx)`.
- **Tài liệu & cam kết thương hiệu**:
  - Cập nhật `README.md`, `README.vi.md`, `PRODUCT.md` và `DESIGN.md` khi kết thúc để phản ánh 34 màu thuộc 6 hãng và tuyên bố rõ mọi màu đều tự dựng theo mắt, không liên kết với các hãng được nhắc tên (`FR-003`).

## Project Structure

### Documentation (this feature)

```text
specs/013-camera-film-looks/
├── plan.md              # Kế hoạch triển khai và chiến lược kiểm thử
├── research.md          # Quyết định thiết kế màu sắc, khay hãng, dựng mẫu lười và menu
├── data-model.md        # Thực thể Maker, Film (34 màu) và trạng thái Workspace.maker
├── quickstart.md        # Lệnh chạy kiểm chứng từng tầng và cổng TDD
└── tasks.md             # Danh sách công việc TDD (tạo ở bước /speckit-tasks)
```

### Source Code (repository root)

```text
crates/core/src/film.rs              # Maker, 34 màu trong FILMS, by_maker, Film::title, unit tests
crates/core/examples/contact_sheet.rs # Bảng ảnh mẫu trực quan cho 34 màu
crates/service/src/ai.rs             # Đưa tên hãng + tên màu của 34 màu vào prompt AI
crates/service/tests/ai.rs           # Integration test gợi ý AI với hãng mới
crates/service/tests/pixels.rs       # Integration test dựng Preview/Full/Export cho màu hãng mới
crates/service/tests/compat.rs       # Integration test tương thích golden Fujifilm và lưu/mở hãng mới
crates/app/src/films.rs              # Hàng nút 6 hãng + hàng ô xem trước theo hãng đang xem
crates/app/src/commands.rs           # PickFilm theo hãng đang mở, ChooseFilm và 6 menu con trên macOS
crates/app/src/workspace.rs          # Trạng thái maker, sync_maker, ensure_samples, tiêu đề "Hãng · Tên màu"
crates/app/src/film_ui_tests.rs      # E2E UI tests cho US1, US2, US3 và EC1..EC6
crates/app/tests/fake-claude.py      # Hỗ trợ từ khoá trả về màu hãng mới cho test offline
```

**Structure Decision**: Giữ nguyên kiến trúc 3 crate (`mau-phim-core`, `mau-phim-service`, `mau-phim-app`), không thêm crate hay module thừa.

## Test Strategy *(mandatory)*

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| US2/AC1, US2/AC2, US2/AC3, EC3 (6 hãng ≤9 màu/hãng, đủ 34 màu, 6 màu đen trắng không ám sắc, 28 màu có sắc đơn điệu sáng – giữ trắng/đen/da và đúng cá tính quang học, mã màu lạ giữ ảnh gốc) | unit | @rust | crates/core/src/film.rs | – |
| FR-006, FR-007, EC1 (phím 0…9, menu macOS đủ 6 hãng 34 màu, mọi chuỗi hiển thị có đủ Việt – Anh) | unit | @rust | crates/app/src/commands.rs, crates/app/src/texts.rs | – |
| US1/AC5, EC2, EC3 (Preview/Full/Export khớp nhau với màu hãng mới ở các mức cường độ, golden Fujifilm cũ giữ nguyên 100%, lưu/đọc `.mauphim` với hãng mới và mã lạ) | integration | @rust | crates/service/tests/pixels.rs, crates/service/tests/compat.rs | ảnh mẫu `samples/m3.*` |
| US3/AC1, FR-007 (prompt và schema AI chứa đủ 34 màu kèm tên hãng, nhận đề xuất màu thuộc hãng mới) | integration | @rust | crates/service/tests/ai.rs | `fake-claude.py`, `samples/m3.*` |
| US1 main path, US1/AC1, US1/AC2, US1/AC3, US1/AC4, US1/AC5, EC1, EC5, EC6 (duyệt 6 hãng trên khay, dựng mẫu theo hãng, chọn bằng chuột và phím 1…9/0 ở mọi mục, dấu vàng trên hãng đang dùng, bố cục 960×640 và đổi ngôn ngữ VI/EN) | e2e | @app | crates/app/src/film_ui_tests.rs | cửa sổ test GPUI |
| US2 main path, US2/AC1, US2/AC2, US2/AC3 (chọn màu có sắc và đen trắng của các hãng mới trên cửa sổ thật, kiểm tra ảnh hiển thị đổi sắc/đen trắng và xuất ra JPEG khớp) | e2e | @app | crates/app/src/film_ui_tests.rs | cửa sổ test GPUI |
| US3 main path, US3/AC1, US3/AC2, EC2, EC4 (AI trả về màu hãng mới tự chuyển hãng trên khay, lưu/áp Kiểu của tôi, chép-dán kiểu và chuyển qua lại giữa ảnh có phim hãng khác với ảnh chưa có phim) | e2e | @app | crates/app/src/film_ui_tests.rs | cửa sổ test GPUI, `fake-claude.py` |
