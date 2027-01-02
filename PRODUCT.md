# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

App desktop cho macOS, giao diện native bằng GPUI. Impeccable không có giá trị cho desktop native; `web` là gần nhất vì dùng chuột, bàn phím và cửa sổ rộng.

## Stack

Rust và GPUI (`gpui-kit`), như Rowlens. Không có phần web nào.

## Users

Chính chủ app: một lập trình viên mới mua Canon EOS M3 và **mới bắt đầu chỉnh ảnh**. Sau một buổi chụp, họ chọn vài ảnh đẹp nhất để ngắm và chỉnh kỹ, không xử lý hàng loạt là chính.

## Product Purpose

Biến ảnh Canon thành ảnh có màu kiểu phim của 6 hãng máy ảnh nổi tiếng (Fujifilm, Ricoh GR, Leica, Nikon, Sony, Canon) mà không phải học Lightroom. AI chọn màu phim và kéo sẵn các thanh; người dùng ngắm, sửa nhẹ rồi xuất. Thành công là giữ được ít nhất 12 trên 20 đề xuất của AI mà chỉ sửa tối đa 2 thanh.

## Positioning

AI trả về thông số chứ không vẽ lại ảnh: ảnh giữ nguyên chi tiết, và mọi việc AI làm đều hiện ra trên thanh kéo, sửa được từng cái.

## Operating Context

Máy Mac cá nhân, thường ngồi lâu với một ảnh. Ảnh vào từ thẻ nhớ (CR2 và JPEG), ảnh ra là JPEG để đăng.

## Capabilities and Constraints

- Mở CR2 của Canon EOS M3 và JPEG; 34 màu phim chia theo 6 hãng máy ảnh (mỗi hãng tối đa 9 màu); các thanh thông số, cường độ và hạt phim; cắt xoay, chỉnh vùng và xoá vết; xuất JPEG
- Ảnh RAW mở ra có màu gần JPEG của máy, học từ chính file; không nói đây là màu chính thức của Canon
- Tìm ảnh nét nhất trong loạt ảnh giống nhau và ảnh mờ, chạy trên máy; chỉ gợi ý, không tự đánh dấu
- Giữ, loại, bỏ dấu hoặc bỏ vào Thùng rác cả nhóm ảnh đang chọn
- Hỏi Claude ý kiến thứ hai về độ nét của các loạt: gửi phần cắt ở độ phân giải thật, cùng nút "Tìm ảnh nét nhất", sau khi người dùng đã đồng ý riêng
- AI chỉ chạy khi bấm nút, dùng tài khoản Claude trên máy; gửi bản thu nhỏ đã bỏ thông tin chụp, cả bản sau khi chỉnh để AI tự xem lại; chỉ tra mạng khi người dùng ghi một phong cách
- Không bao giờ sửa file gốc; chỉ chuyển ảnh (đã loại hoặc đang chọn) vào Thùng rác khi người dùng xác nhận
- Cửa sổ nhỏ nhất 960×640
- Làm trọn một ảnh bằng bàn phím; phóng to 100% để soi nét và hạt phim
- Chưa có: sửa ống kính ngoài lens EF-M 15-45mm, khử nhiễu AI
- Từ dùng trong app: màu phim, cường độ, hạt phim, ảnh gốc, đặt lại, xuất ảnh

## Brand Commitments

- Tên: MauPhim. Giao diện tiếng Việt.
- Tên hãng và tên chế độ màu (Fujifilm, Ricoh GR, Leica, Nikon, Sony, Canon) chỉ để chỉ phong cách. Không dùng logo hãng, không sao chép dữ liệu của hãng và không nói app liên kết với họ hay giống tuyệt đối.

## Evidence on Hand

- `samples/m3.CR2`: ảnh thật từ EOS M3, CC0. Các ảnh khác trong `samples/` là ảnh riêng của người dùng, không dùng làm hình minh hoạ.

## Product Principles

1. Tấm ảnh là nhân vật chính; công cụ nhường chỗ cho nó.
2. Việc AI làm phải nhìn thấy được và hoàn tác được.
3. Người mới hiểu ngay; phần nâng cao có đó nhưng không chen vào.
4. Không bao giờ làm mất ảnh hay công sức của người dùng.
