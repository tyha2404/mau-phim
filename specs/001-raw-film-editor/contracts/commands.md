# Lệnh giữa giao diện và phần lõi

Giao diện gọi cùng tên lệnh qua Tauri `invoke` trong app và qua `POST /<lệnh>` ở `dev-server`. Dữ liệu là JSON, trừ ảnh trả về là byte JPEG.

| Lệnh | Vào | Ra |
|---|---|---|
| `list_folder` | `folder` | `[{ path, name, edited }]`, xếp theo tên |
| `thumbnail` | `path` | JPEG cạnh dài 320 px, từ ảnh có sẵn trong RAW |
| `open_photo` | `path` | `{ width, height, camera, lens, taken, edit, warning? }` |
| `render` | `path`, `params`, `draft?`, `size?` | JPEG cạnh dài 1600 px; `draft` nhanh hơn, dùng khi đang kéo thanh; `size` nhỏ hơn cho ảnh mẫu của từng màu phim |
| `save_edit` | `path`, `edit` | – |
| `films` | – | `[{ id, name, description }]` |
| `suggest` | `path`, `wish`, `reference?`, `consent` | `Suggestion` |
| `apply_edit` | `paths`, `params` | `[{ path, before?, error? }]`; `before` là thông số trước đó, để hoàn tác |
| `export` | `items: [{ path, params? }]`, `folder`; không có `params` thì dùng bản đã lưu | `job` |
| `export_status` | `job` | `{ done, total, finished, stopped, files, errors: [{ path, error }] }` |
| `export_cancel` | `job` | – |

## Lỗi

`{ kind, message }`. `message` là câu tiếng Việt nói cách xử lý; chi tiết kỹ thuật chỉ vào log.

`kind`: `not_found`, `unreadable_photo`, `read_only`, `disk_full`, `newer_version`, `consent_needed`, `ai_missing`, `ai_login`, `ai_timeout`, `ai_failed`, `busy`, `unknown`

## Quy tắc

- `suggest` từ chối với `consent_needed` nếu `consent` không phải `true`. Mỗi lúc chỉ chạy một yêu cầu, yêu cầu thứ hai nhận `busy`.
- `export` không ghi đè: `IMG_1.jpg`, rồi `IMG_1-2.jpg`. File dở bị xoá khi lỗi hoặc dừng.
- `dev-server` chỉ nghe ở `127.0.0.1` và không có trong app đóng gói.
- Hộp chọn thư mục là của hệ điều hành; trong `dev-server`, giao diện nhận đường dẫn từ tham số `?folder=`.
