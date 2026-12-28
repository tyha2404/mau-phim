# Implementation Plan: Giao diện gốc của máy, phím tắt và thông báo rõ hơn

**Branch**: `002-native-ui` | **Date**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

**Status**: Approved 2026-12-27

## Summary

Viết crate mới `crates/app` bằng GPUI (`gpui-kit` 0.12, cùng bản với Rowlens), gọi thẳng `crates/service`. `crates/core` giữ nguyên, nên màu, bản chỉnh và ảnh xuất không đổi. Mọi việc của app là một **lệnh** trong một bảng duy nhất; nút, menu, chú thích và bảng phím tắt đều đọc từ đó. Thông báo là một lớp nổi trên vùng ảnh. App cũ chạy được tới khi app mới đủ story 1 và người dùng đã thử; lúc đó mới bỏ React và Tauri.

## Technical Context

**Language/Version**: Rust, edition 2024, toolchain 1.100 (ghim như Rowlens)

**Primary Dependencies**: `gpui-kit` 0.12 (dev: `test-support`); `mau-phim-core`, `mau-phim-service`. Không cần bản vá `vendor/gpui-component` của Rowlens: bản vá đó sửa ô tìm trong danh sách, app này không có

**Storage**: bản chỉnh `.mauphim/<tên ảnh>.json` như cũ; cài đặt app (thư mục gần nhất, nơi xuất, đã đồng ý gửi ảnh) ở `~/Library/Application Support/app.mau-phim.desktop/settings.json`

**Testing**: `cargo test`; giao diện test trong cửa sổ test của GPUI, bấm chuột và phím thật, như `*_ui_tests.rs` của Rowlens

**Target Platform**: macOS 12 trở lên

**Project Type**: desktop-app

**Performance Goals**: ảnh đổi dưới 0,1 giây khi kéo thanh; phóng 100% đủ nét dưới 0,5 giây; mở app dưới 1 giây

**Constraints**: cửa sổ nhỏ nhất 960×640; luồng giao diện không đọc file, không xử lý ảnh; ảnh chỉ gửi cho AI khi đã đồng ý

**Scale/Scope**: một cửa sổ, 25 kịch bản cũ và 22 kịch bản mới, thư mục vài trăm ảnh

## Constitution Check

- **Spec First**: đạt. Spec đã duyệt 2026-12-27, có thêm story 4 theo yêu cầu lúc duyệt.
- **Test First**: đạt. Đủ ba mức test. Test Playwright và Vitest cũ bị bỏ cùng giao diện cũ, không phải để cho qua: mỗi test phải có test mới tương ứng **đã đạt** trước khi xoá (bảng đối chiếu trong `quickstart.md`).
- **Safe by Default**: đạt. Log không ghi nội dung ảnh hay ý muốn đã gõ.

## Research

| Câu hỏi | Kết quả | Quyết định |
|---|---|---|
| GPUI có hiện ảnh lớn đủ nhanh? | Thử trên máy này, mỗi khung đổi cả ảnh: 1600 px giữa 33 ms, chậm nhất 44 ms; 6000×4000 giữa 31 ms, chậm nhất 44 ms. Đổi sang BGRA: 3 ms và 19 ms. Dựng màu: khoảng 3 ms và 45 ms | Đưa thẳng điểm ảnh, bỏ bước nén JPEG. Kéo thanh dùng bản nháp (ước tính 40 ms), dừng tay thì dựng bản đúng (ước tính 95 ms). Số cuối đo lại trên app thật |
| Bộ nhớ | Một ảnh 24 MP là 96 MB trên card đồ hoạ, GPUI không tự bỏ ảnh cũ | Mỗi ảnh thay ra phải gọi `drop_image`. Chỉ giữ bản cỡ đầy đủ khi đang phóng to |
| Phím tắt khi bật Telex | GPUI chỉ ưu tiên bộ gõ khi có ô chữ nhận phím. Máy này dùng Telex đơn giản của Apple, không đổi `[` `]` thành ơ, ư | Phím không có ⌘ chỉ gắn vào vùng ngoài ô chữ. Bộ gõ thật nằm ngoài test tự động nên thử tay |
| Thông báo của hệ thống | GPUI có sẵn, nhưng cần app đóng gói, nằm ở nơi máy tin như `/Applications`. Lần đầu macOS hỏi quyền. Máy này không có chứng chỉ ký | Ký tạm (ad-hoc) khi đóng gói. **Chưa thử được**: thử ngay ở phần dựng khung, trước khi viết story 3 |
| Thông báo trong app | `Notification` của kit hiện theo góc cửa sổ | Tự viết lớp nhỏ `notices`, vì cần nằm trên vùng ảnh, tối đa ba cái và lỗi không bị đẩy mất |
| Phông Archivo | Bản hiện tại là woff2 cho web | Kèm bản TTF có tiếng Việt và giấy phép OFL; kiểm tra độ đậm 400, 600, 700 trên màn hình |

## Design

### Lệnh và phím tắt

`commands.rs` có một bảng: lệnh, tên tiếng Việt, nhóm, phím. Từ bảng này sinh ra `KeyBinding`, menu macOS, chú thích nút và bảng ⌘/. Thêm lệnh mà quên một chỗ là không thể.

Phím chia hai vùng: vùng `Workspace` nhận phím có ⌘; vùng `Photo` nhận phím thường (`1`, `[`, `Z`, dấu cách, mũi tên) và không bao trùm ô chữ. Khi có hộp thoại, cả hai vùng đều tắt. Lệnh chạy một lần dùng khoá "đang chạy", nên giữ ⌘E hay ⌘↩ không chạy hai lần.

### Trạng thái và luồng

`Workspace` là view gốc, giữ thư mục, ảnh đang mở, bản chỉnh, ảnh đã chọn. Đọc và dựng ảnh chạy ở `cx.background_spawn`; việc gọi `claude` và xuất ảnh ở luồng riêng vì chúng chờ lâu. Mỗi yêu cầu có số thứ tự, kết quả cũ bị bỏ (EC9). Đang lưu mà đóng app thì chờ ghi xong rồi mới thoát (EC10).

Lịch sử, hàng đợi lưu, hàng đợi dựng ảnh và dấu AI được viết lại bằng Rust thành module không phụ thuộc giao diện, giữ đúng hành vi và các test hiện có.

### Dịch vụ

`Service` có thêm hàm có kiểu cho từng lệnh, và `pixels(...)` trả điểm ảnh thay vì JPEG. `call` bằng JSON chỉ còn gọi lại các hàm đó, và bị xoá cùng `dev-server` khi bỏ giao diện cũ.

### Phóng to

`PhotoView` có hai trạng thái: vừa khung, hoặc 100% với điểm giữa. 100% là một điểm ảnh trên một điểm vật lý của màn hình, kể cả Retina. Lúc phóng: hiện ngay bản đang có được kéo giãn, rồi thay bằng bản cỡ đầy đủ. Kéo thanh ở 100% dựng thẳng cỡ đầy đủ, mỗi lúc một lượt, luôn lấy thông số mới nhất.

### Thông báo

| Loại | Ở lại | Nút |
|---|---|---|
| Thành công | 5 giây, dừng đếm khi chuột ở trên | Hiện trong Finder, Hoàn tác |
| Đang chạy | tới khi xong | Dừng |
| Lỗi | tới khi đóng hoặc xử lý xong | Thử lại, Chọn thư mục khác… |

Mỗi thông báo có khoá theo việc; cùng khoá thì thay. Quá ba cái thì bỏ thông báo thành công cũ nhất trước. Nếu cửa sổ không ở phía trước, thông báo xong hoặc lỗi của AI và xuất ảnh được gửi thêm qua macOS, chỉ có tên việc và số ảnh, không có tên file.

### Hình thức

Giữ `DESIGN.md`: màu, cỡ chữ, bố cục ba cột, nét bút sáp. Nét sáp vẽ bằng `PathBuilder` từ chính các đường SVG hiện có. Trước khi viết giao diện đọc `craft-floor.md` của impeccable; cuối cùng chạy một lượt `impeccable-finish-reviewer` trên ảnh chụp app thật, rồi cập nhật `DESIGN.md`.

## Project Structure

```text
crates/
├── core/                 # không đổi
├── service/              # thêm hàm có kiểu và pixels()
└── app/
    ├── src/
    │   ├── main.rs       # mở app, phím, menu
    │   ├── commands.rs   # bảng lệnh
    │   ├── workspace.rs  # view gốc
    │   ├── strip.rs  films.rs  sliders.rs  ai_panel.rs  photo_view.rs
    │   ├── notices.rs    # hàng thông báo và lớp nổi
    │   ├── shortcuts.rs  # bảng ⌘/
    │   ├── history.rs  saver.rs  render_queue.rs  ai_marks.rs  settings.rs
    │   ├── wax.rs  theme.rs  assets.rs
    │   └── *_ui_tests.rs # test e2e trong cửa sổ GPUI
    └── assets/fonts/
packaging/macos/Info.plist
scripts/package-macos.sh
specs/002-native-ui/{plan,quickstart,tasks}.md
```

**Structure Decision**: thêm một crate; bỏ `src/`, `e2e/`, `src-tauri/`, `package.json` và cấu hình web ở bước cuối của story 1. Không viết `research.md`, `data-model.md`, `contracts/`: phần nghiên cứu nằm ở trên, dữ liệu lưu không đổi, và không còn giao tiếp nào ra ngoài tiến trình.

## Thứ tự làm

1. **Dựng khung**: cửa sổ, phông, màu, đóng gói; thử thông báo hệ thống và gõ tiếng Việt. *Dừng nếu một trong hai không chạy.*
2. **Story 1**: từng phần của app cũ. *Dừng để người dùng thử, rồi mới bỏ giao diện cũ.*
3. **Story 2** phím tắt, **Story 3** thông báo, **Story 4** phóng to.
4. Rà soát hình thức, đo tốc độ, `scripts/tdd gate`, đóng gói.

Trước bước bỏ giao diện cũ phải có commit chứa nó, vì dự án chưa có commit nào và xoá lúc này là mất hẳn. Việc commit cần người dùng đồng ý.

## Test Strategy *(mandatory)*

Bộ test: `@rust` cho core, service và module logic của app; `@app` là bộ mới (`cargo test -p mau-phim-app ui_tests`) cho test trong cửa sổ. `@web` và `@e2e` bị bỏ cùng giao diện cũ. AI trong test luôn là `claude` giả.

| Behavior | Level | Suite | Test file | Needs |
|---|---|---|---|---|
| US1 main path | e2e | @app | crates/app/src/film_ui_tests.rs | ảnh tạm |
| US1/AC1 | e2e | @app | crates/app/src/film_ui_tests.rs | ảnh tạm |
| US1/AC2 | e2e | @app | crates/app/src/adjust_ui_tests.rs | ảnh tạm |
| US1/AC2 hàng đợi lưu | unit | @rust | crates/app/src/saver.rs | – |
| US1/AC3 | e2e | @app | crates/app/src/adjust_ui_tests.rs | ảnh tạm |
| US1/AC3 lịch sử | unit | @rust | crates/app/src/history.rs | – |
| US1/AC4 | e2e | @app | crates/app/src/ai_ui_tests.rs | claude giả |
| US1/AC5 | e2e | @app | crates/app/src/batch_ui_tests.rs | ảnh tạm |
| US1/AC6 | integration | @rust | crates/service/tests/compat.rs | file bản chỉnh do app cũ ghi |
| US1/AC7 | integration | @rust | crates/service/tests/compat.rs | mã băm điểm ảnh do app cũ xuất |
| US2 main path | e2e | @app | crates/app/src/keys_ui_tests.rs | ảnh tạm |
| US2/AC1 | e2e | @app | crates/app/src/keys_ui_tests.rs | ảnh tạm, claude giả |
| US2/AC2 | e2e | @app | crates/app/src/keys_ui_tests.rs | – |
| US2/AC3 | unit | @rust | crates/app/src/commands.rs | – |
| US2/AC4 | e2e | @app | crates/app/src/batch_ui_tests.rs | ảnh tạm |
| US3 main path | e2e | @app | crates/app/src/notices_ui_tests.rs | ảnh hỏng |
| US3/AC1 | e2e | @app | crates/app/src/notices_ui_tests.rs | ảnh tạm |
| US3/AC2 | e2e | @app | crates/app/src/notices_ui_tests.rs | đồng hồ test |
| US3/AC3 | e2e | @app | crates/app/src/notices_ui_tests.rs | thư mục khoá ghi |
| US3/AC4 | e2e | @app | crates/app/src/notices_ui_tests.rs | ảnh tạm |
| US3/AC5 khi nào thì gửi | unit | @rust | crates/app/src/notices.rs | – |
| US3/AC5 hiện trên máy | manual | – | quickstart.md | app trong /Applications |
| US3/AC6 | e2e | @app | crates/app/src/notices_ui_tests.rs | ảnh tạm |
| US4 main path, US4/AC6, US4/AC7 | e2e | @app | crates/app/src/zoom_ui_tests.rs | ảnh tạm |
| US4/AC1 | e2e | @app | crates/app/src/zoom_ui_tests.rs | ảnh tạm |
| US4/AC2 | e2e | @app | crates/app/src/zoom_ui_tests.rs | ảnh tạm |
| US4/AC3 | e2e | @app | crates/app/src/zoom_ui_tests.rs | ảnh tạm |
| US4/AC4 | e2e | @app | crates/app/src/zoom_ui_tests.rs | ảnh tạm |
| US4/AC5 | integration | @rust | crates/service/tests/pixels.rs | ảnh tạm |
| EC1 | e2e | @app | crates/app/src/keys_ui_tests.rs | – |
| EC2 đang ghép chữ | e2e | @app | crates/app/src/keys_ui_tests.rs | – |
| EC2 bộ gõ thật | manual | – | quickstart.md | Telex của macOS |
| EC3 | e2e | @app | crates/app/src/keys_ui_tests.rs | – |
| EC4 | e2e | @app | crates/app/src/keys_ui_tests.rs | claude giả |
| EC5 | unit | @rust | crates/app/src/notices.rs | – |
| EC6 | e2e | @app | crates/app/src/notices_ui_tests.rs | cửa sổ 960×640 |
| EC7 | manual | – | quickstart.md | tắt quyền thông báo |
| EC8 | e2e | @app | crates/app/src/states_ui_tests.rs | thư mục trống, ảnh hỏng |
| EC9 | unit | @rust | crates/app/src/render_queue.rs | – |
| EC10 | e2e | @app | crates/app/src/adjust_ui_tests.rs | ảnh tạm |
| EC11 | e2e | @app | crates/app/src/zoom_ui_tests.rs | ảnh nhỏ |
| EC12 | e2e | @app | crates/app/src/zoom_ui_tests.rs | ảnh tạm |

Kiểm tra tay thêm: hình thức, hộp chọn thư mục, tốc độ (SC-002 tới SC-004, SC-006) trên app đóng gói, và SC-005 do người dùng tự đánh giá.

## Rủi ro

- **Thông báo hệ thống không hiện khi ký tạm**: app vẫn báo trong cửa sổ; mình sẽ hỏi người dùng thay vì tự bỏ US3/AC5.
- **`gpui-kit` còn đổi nhanh**: ghim đúng bản, giữ `Cargo.lock`.
- **App mới có danh tính mới với macOS**: giữ mã `app.mau-phim.desktop`; app cũ lưu cài đặt trong trình duyệt nhúng nên lần đầu phải chọn lại thư mục và đồng ý lại.
