# Kiểm tra app

```sh
export PATH="$HOME/.cargo/bin:$PATH"
scripts/tdd gate            # mọi test và linter
scripts/package-macos.sh    # ra dist/Màu Phim.app
```

## Kiểm tra tay

Chép app vào `/Applications` rồi mở từ Finder.

1. **EC2** Bật Telex. Gõ "ấm, hoài cổ" vào ô ý muốn: đúng dấu, Enter lúc đang ghép chữ không gửi. Bấm ra ngoài ô: `1`, `[`, `;`, `Z` vẫn chạy.
2. **US3/AC5** Xuất nhiều ảnh, chuyển sang app khác: macOS báo khi xong, bấm vào thì app mở lại.
3. **EC7** Tắt quyền thông báo trong System Settings, xuất lại: app vẫn báo trong cửa sổ và không hỏi lại.
4. **Tốc độ** Kéo thanh 100 lần (dưới 0,1 giây), phóng 100% (dưới 0,5 giây), mở app (dưới 1 giây), mở RAW (dưới 3 giây), xuất 24 MP (dưới 6 giây).
5. **SC-005** Xuất 5 lần, có một lần lỗi: người dùng nhận ra ngay kết quả.

## Đối chiếu test cũ

Không xoá file nào ở cột trái trước khi mọi test trong đó có test mới đã đạt.

| Test cũ | Test mới |
|---|---|
| `src/history.test.ts` | `crates/app/src/history.rs` |
| `src/saver.test.ts` | `crates/app/src/saver.rs` |
| `src/render-queue.test.ts` | `crates/app/src/render_queue.rs` |
| `src/ai-marks.test.ts` | `crates/app/src/ai_marks.rs` |
| `e2e/film.spec.ts` | `film_ui_tests.rs` |
| `e2e/adjust.spec.ts` | `adjust_ui_tests.rs` |
| `e2e/ai.spec.ts` | `ai_ui_tests.rs` |
| `e2e/batch.spec.ts` | `batch_ui_tests.rs` |
| `e2e/states.spec.ts`, `e2e/review.spec.ts` | `states_ui_tests.rs` |
| `crates/service/tests/dev_server.rs` | bỏ cùng `dev-server`; lệnh nó gọi đã có test ở `tests/commands.rs` |
