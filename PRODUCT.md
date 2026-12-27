# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

App desktop cho macOS, giao diện web chạy trong cửa sổ Tauri.

## Stack

Tauri 2, Rust, React 19, Tailwind CSS 4 (người dùng đã duyệt trong plan.md; Tailwind là quy định chung của họ).

## Users

Chính chủ app: một lập trình viên mới mua Canon EOS M3 và **mới bắt đầu chỉnh ảnh**. Sau một buổi chụp, họ chọn vài ảnh đẹp nhất để ngắm và chỉnh kỹ, không xử lý hàng loạt là chính.

## Product Purpose

Biến ảnh Canon thành ảnh có màu kiểu phim Fujifilm mà không phải học Lightroom. AI chọn màu phim và kéo sẵn các thanh; người dùng ngắm, sửa nhẹ rồi xuất. Thành công là giữ được ít nhất 12 trên 20 đề xuất của AI mà chỉ sửa tối đa 2 thanh.

## Positioning

AI trả về thông số chứ không vẽ lại ảnh: ảnh giữ nguyên chi tiết, và mọi việc AI làm đều hiện ra trên thanh kéo, sửa được từng cái.

## Operating Context

Máy Mac cá nhân, thường ngồi lâu với một ảnh. Ảnh vào từ thẻ nhớ (CR2 và JPEG), ảnh ra là JPEG để đăng.

## Capabilities and Constraints

- Mở CR2 của Canon EOS M3 và JPEG; 9 màu phim; 8 thanh thông số và cường độ phim; xuất JPEG
- AI chỉ chạy khi bấm nút, dùng tài khoản Claude trên máy; gửi bản thu nhỏ đã bỏ thông tin chụp
- Không bao giờ sửa file gốc
- Cửa sổ nhỏ nhất 960×640
- Chưa có: cắt xoay, sửa méo ống kính, khử nhiễu AI, chỉnh từng vùng
- Từ dùng trong app: màu phim, cường độ, hạt phim, ảnh gốc, đặt lại, xuất ảnh

## Brand Commitments

- Tên: Màu Phim. Giao diện tiếng Việt.
- Tên màu Fujifilm chỉ để chỉ phong cách. Không dùng logo Fujifilm, không nói app là của họ hay giống tuyệt đối.

## Evidence on Hand

- `samples/m3.CR2`: ảnh thật từ EOS M3, CC0. Chưa có ảnh của người dùng, logo hay lời nhận xét nào.

## Product Principles

1. Tấm ảnh là nhân vật chính; công cụ nhường chỗ cho nó.
2. Việc AI làm phải nhìn thấy được và hoàn tác được.
3. Người mới hiểu ngay; phần nâng cao có đó nhưng không chen vào.
4. Không bao giờ làm mất ảnh hay công sức của người dùng.
