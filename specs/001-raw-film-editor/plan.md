# Implementation Plan: Chỉnh ảnh RAW với màu phim và AI

**Branch**: `001-raw-film-editor` | **Date**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

## Summary

App desktop cho Mac: mở thư mục ảnh Canon EOS M3, giả lập 9 màu phim, chỉnh tay hoặc nhờ AI đề xuất thông số, xuất JPEG. Toàn bộ xử lý ảnh nằm trong một thư viện Rust không biết gì về giao diện. AI chỉ trả về **thông số**, không bao giờ trả về ảnh. Các số đo ban đầu nằm trong [research.md](./research.md).

## Technical Context

**Language/Version**: Rust 1.99 (edition 2024), TypeScript 7

**Primary Dependencies**: Tauri 2, `rawler` 0.8 (đọc CR2), `image` 0.25, `kamadak-exif` 0.6, `rayon`; React 19, Tailwind CSS 4, Vite 8

**Storage**: một file JSON cho mỗi ảnh, trong thư mục con `.mauphim/` cạnh ảnh; cài đặt app trong thư mục dữ liệu của app

**Testing**: `cargo test`, Vitest, Playwright (WebKit)

**Target Platform**: macOS trên Apple Silicon (máy của người dùng: M1 Pro, 16 GB)

**Project Type**: desktop-app

**Performance Goals**: mở ảnh < 3 giây, xem trước < 0,1 giây, xuất 24 MP < 6 giây

**Constraints**: chạy không cần mạng, trừ nút AI; không bao giờ ghi vào file gốc

**Scale/Scope**: một người dùng, một cửa sổ, vài trăm ảnh mỗi thư mục

## Constitution Check

| Nguyên tắc | Kết quả |
|---|---|
| I. Spec First | Đạt. Spec được duyệt ngày 2026-12-27 |
| II. Test First | Đạt. Đủ ba cấp, mỗi story có e2e. Code thử nghiệm đã bỏ, không đưa vào repo |
| III. Safe by Default | Đạt. Ảnh gửi AI được mã hoá lại nên mất EXIF và vị trí; giá trị AI trả về được kiểm tra; lỗi thô chỉ vào log |

Kiểm tra lại sau khi thiết kế: không có vi phạm.

## Project Structure

### Documentation (this feature)

```text
specs/001-raw-film-editor/
├── spec.md  plan.md  research.md  data-model.md  quickstart.md
├── contracts/commands.md    # lệnh giữa giao diện và phần lõi
└── tasks.md                 # bước /speckit-tasks
```

### Source Code (repository root)

```text
crates/core/        # thư viện: không có UI, không có mạng
├── src/photo.rs    # đọc CR2/JPEG, xoay, thu nhỏ, độ sáng gốc
├── src/develop.rs  # thông số -> điểm ảnh: sáng, màu, hạt, làm nét
├── src/film.rs     # bảng dữ liệu 9 màu phim
├── src/edits.rs    # bản chỉnh: giới hạn, đọc, lưu an toàn
├── src/export.rs   # JPEG + EXIF, đặt tên, ghi an toàn
└── tests/          # integration: file thật, ảnh M3 thật
crates/service/     # các lệnh trong contracts/, bộ nhớ đệm, gọi Claude
├── src/lib.rs  src/ai.rs
├── src/bin/dev-server.rs   # cùng các lệnh qua HTTP ở 127.0.0.1, chỉ cho test và phát triển
└── tests/
src-tauri/          # vỏ mỏng: cửa sổ, hộp chọn thư mục, chuyển lệnh sang service
src/                # React: lưới ảnh, khung xem, bảng thông số
e2e/                # Playwright: giao diện thật + dev-server thật + file thật
scripts/fetch-sample.sh     # tải ảnh M3 (CC0) và kiểm tra checksum
```

**Structure Decision**: tách `core` và `service` khỏi Tauri để e2e chạy được giao diện thật với phần lõi thật. macOS không có công cụ điều khiển WebView của Tauri, nên chỉ lớp vỏ `src-tauri` và hộp thoại hệ thống phải kiểm tra tay.

## Cách xử lý ảnh

Thứ tự cố định, giống nhau cho xem trước và xuất:

1. **Đọc RAW hoặc JPEG** → RGB tuyến tính. JPEG đã có đường cong màu của máy, nên bỏ qua bước cộng độ sáng gốc và nén vùng sáng khi chưa chỉnh (US1/AC9). Vùng cháy sáng được kéo về trắng trung tính (EC11).
2. **Cân bằng trắng và phơi sáng.** Độ sáng gốc được tính theo JPEG máy tự tạo trong file (US1/AC2).
3. **Nén vùng sáng**, rồi đường cong sáng: vùng sáng, vùng tối, tương phản, cộng đường cong của màu phim.
4. **Màu phim và bão hoà** trong không gian OKLab: đổi sắc, độ đậm và độ sáng theo từng dải màu, pha màu vùng tối/sáng. Cường độ trộn giữa không phim và có phim.
5. **Hạt phim.** Chưa làm nét, vì làm nét khuếch đại nhiễu ở ảnh ISO cao; xem lại khi có RAW thật của người dùng. Hạt tính từ vị trí điểm ảnh, không ngẫu nhiên, nên lần nào cũng ra cùng kết quả (US2/AC4).

Bước 3 và 4 được tính sẵn thành bảng tra, để kéo thanh vẫn mượt. Bản xem trước có cạnh dài 1600 px, được áp màu ở cỡ đầy đủ rồi mới thu nhỏ (khoảng 0,15 giây) để khớp với ảnh xuất ra. Khi đang kéo thanh, app dùng bản nháp thu nhỏ sẵn (khoảng 0,02 giây); ở ảnh ISO cao bản nháp có thể lệch nhẹ ở màu đậm, và được thay bằng bản chính xác khi thả tay.

## AI

- Gọi `claude -p` đã cài trên máy, **không cấp công cụ nào**, bỏ biến API key để dùng tài khoản đã đăng nhập, như app Một Việc.
- Gửi: ảnh thu nhỏ cạnh dài 1000 px đã mã hoá lại, ảnh mẫu nếu có, ý muốn, danh sách màu phim và giới hạn từng thông số.
- Nhận JSON theo khuôn cố định. Mọi số được đưa về giới hạn, màu phim lạ bị bỏ qua (EC8). Quá 90 giây thì dừng.

## Giao diện

Làm bằng skill `impeccable`, theo [ui-brief.md](./ui-brief.md) và `PRODUCT.md`:

1. Sau khi người dùng duyệt màu phim: chọn hướng hình ảnh (`new-work`), ghi `DESIGN.md`, **người dùng duyệt** rồi mới viết giao diện.
2. Dựng từng phần theo story, đọc `craft-floor` trước khi sửa giao diện.
3. Cuối cùng: `harden` cho các trạng thái lỗi, `audit`, `polish` trên ảnh chụp ở 960×640 và 1440×900, và `impeccable detect`.

## Rủi ro

| Rủi ro | Cách xử lý |
|---|---|
| Màu phim không đủ giống Fujifilm | Dựng xong 9 màu thì dừng lại, xuất bảng so sánh cho người dùng duyệt **trước khi làm giao diện** |
| Chỉ có một ảnh M3 mẫu, chụp trong nhà ISO 5000 | Cần vài ảnh CR2 của người dùng: chân dung, phong cảnh, trời xanh |
| `rawler` dừng đột ngột với file lạ | Bắt lỗi quanh phần đọc, báo như file hỏng (EC2) |
| `rawler` theo giấy phép LGPL-2.1 | Dùng cá nhân không sao; cần xem lại nếu phát hành app |

## Complexity Tracking

Không có vi phạm cần giải trình.

## Test Strategy *(mandatory)*

Suite `@web` (Vitest) và `@e2e` (Playwright) được thêm ở bước dựng khung, rồi chạy lại `sdd-tdd init`. "M3" là `samples/m3.CR2`; thiếu file thì test **thất bại**, không bỏ qua.

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| US1 main path: mở, chọn Classic Chrome, xuất | e2e | @e2e | e2e/film.spec.ts | dev-server, M3 |
| US1/AC1 lọc và liệt kê ảnh | integration | @rust | crates/core/tests/folder.rs | thư mục tạm |
| US1/AC2 đủ 6000×4000; trung vị độ sáng lệch JPEG trong file dưới 15% | integration | @rust | crates/core/tests/raw.rs | M3 |
| US1/AC3 chọn màu phim, đánh dấu | e2e | @e2e | e2e/film.spec.ts | dev-server, M3 |
| US1/AC4 cường độ 0% giống hệt không phim | unit | @rust | crates/core/src/film.rs | – |
| US1/AC5 đen trắng: ba kênh bằng nhau | unit | @rust | crates/core/src/film.rs | – |
| US1/AC6 giữ nút xem ảnh gốc | e2e | @e2e | e2e/film.spec.ts | dev-server, M3 |
| US1/AC7 JPEG 6000×4000, có EXIF, màu lệch xem trước dưới 3/255 | integration | @rust | crates/core/tests/export.rs | M3 |
| US1/AC8 checksum file gốc không đổi | integration | @rust | crates/core/tests/export.rs | M3 |
| US1/AC9 JPEG: chưa chỉnh thì lệch file gốc tối đa 1/255; áp màu phim và xuất được | integration | @rust | crates/core/tests/jpeg.rs | JPEG 6000×4000 tách từ M3 |
| US2 main path: kéo thanh, mở lại, còn nguyên | e2e | @e2e | e2e/adjust.spec.ts | dev-server, M3 |
| US2/AC1 tăng phơi sáng không làm tối vùng nào | unit | @rust | crates/core/src/develop.rs | – |
| US2/AC2 ấm tăng đỏ giảm xanh, lạnh ngược lại | unit | @rust | crates/core/src/develop.rs | – |
| US2/AC3 vùng còn lại đổi dưới 1/5 vùng được chỉnh | unit | @rust | crates/core/src/develop.rs | – |
| US2/AC4 hạt phim lặp lại y hệt | unit | @rust | crates/core/src/develop.rs | – |
| US2/AC5 lưu và đọc lại bản chỉnh | integration | @rust | crates/core/tests/edits.rs | thư mục tạm |
| US2/AC6 đặt lại, hoàn tác, làm lại | unit | @web | src/history.test.ts | – |
| US2/AC7 phần cơ bản, phần nâng cao gập, câu giải thích | e2e | @e2e | e2e/adjust.spec.ts | dev-server, M3 |
| US3 main path: đồng ý, nhận đề xuất, hoàn tác | e2e | @e2e | e2e/ai.spec.ts | dev-server, `claude` giả |
| US3/AC1 đọc đề xuất và lý do | unit | @rust | crates/service/src/ai.rs | – |
| US3/AC2 gửi ý muốn và ảnh mẫu, ảnh không còn EXIF | integration | @rust | crates/service/tests/ai.rs | `claude` giả |
| US3/AC3 hoàn tác đề xuất | e2e | @e2e | e2e/ai.spec.ts | dev-server, `claude` giả |
| US3/AC4 sửa một thanh giữ phần còn lại | unit | @web | src/history.test.ts | – |
| US3/AC5 không gửi trước khi đồng ý | e2e | @e2e | e2e/ai.spec.ts | dev-server, `claude` giả |
| US3/AC6 tính ra các thanh AI đã kéo | unit | @web | src/ai-marks.test.ts | – |
| Chất lượng đề xuất của Claude thật (SC-004) | manual | – | quickstart.md | tài khoản Claude, 20 ảnh |
| US4 main path: áp cho cả bộ rồi xuất | e2e | @e2e | e2e/batch.spec.ts | dev-server, M3 |
| US4/AC1 áp bản chỉnh cho ảnh được chọn | integration | @rust | crates/service/tests/batch.rs | thư mục tạm |
| US4/AC2 tiến độ và dừng giữa chừng | integration | @rust | crates/service/tests/batch.rs | M3 |
| US4/AC3 ảnh hỏng không chặn ảnh khác | integration | @rust | crates/service/tests/batch.rs | M3, file hỏng |
| EC1 thư mục trống | e2e | @e2e | e2e/states.spec.ts | dev-server |
| EC2 CR2 hỏng hoặc bị cắt cụt | integration | @rust | crates/core/tests/raw.rs | M3 bị cắt |
| EC3 trùng tên khi xuất | integration | @rust | crates/core/tests/export.rs | thư mục tạm |
| EC4 đường dẫn tiếng Việt có khoảng trắng | integration | @rust | crates/core/tests/folder.rs | thư mục tạm |
| EC5 ảnh dọc | integration | @rust | crates/core/tests/raw.rs | M3 sửa thẻ hướng |
| EC6 thư mục bị khoá ghi | integration | @rust | crates/core/tests/edits.rs | thư mục chỉ đọc |
| EC6 thông báo trên giao diện | e2e | @e2e | e2e/adjust.spec.ts | dev-server |
| EC7 chưa cài, chưa đăng nhập, quá lâu | integration | @rust | crates/service/tests/ai.rs | `claude` giả |
| EC8 giá trị AI ngoài giới hạn | unit | @rust | crates/service/src/ai.rs | – |
| EC9 bấm hai lần | e2e | @e2e | e2e/ai.spec.ts | dev-server, `claude` giả |
| EC10 đổi ảnh khi AI đang chạy | e2e | @e2e | e2e/ai.spec.ts | dev-server, `claude` giả |
| EC11 vùng cháy sáng ra trắng trung tính | unit | @rust | crates/core/src/photo.rs | – |
| EC12 hết dung lượng khi xuất | integration | @rust | crates/core/tests/export.rs | ổ đĩa ảo 3 MB (`hdiutil`) |
| Màu phim đúng tinh thần Fujifilm (SC-005) | manual | – | quickstart.md | bảng so sánh |
| Vỏ Tauri, hộp chọn thư mục, cửa sổ 960×640 | manual | – | quickstart.md | app đã đóng gói |
| Tốc độ SC-001, SC-002, SC-003 | manual | – | quickstart.md | M3, bản release |

`claude` giả là một script nhỏ đứng thay chương trình thật: nó ghi lại những gì nhận được và trả lời theo kịch bản. Dùng nó vì câu trả lời của AI thật thay đổi mỗi lần và tốn lượt dùng. Kết nối với Claude thật đã được thử một lần (xem research.md) và được kiểm tra tay trước khi xong.
