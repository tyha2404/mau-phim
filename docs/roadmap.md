# Việc để làm sau

Đã làm tới spec 017 (tìm ảnh nét nhất). Danh sách này xếp theo mức có ích với người mới chỉnh ảnh. Mỗi tính năng làm theo quy trình spec trước, test trước (`docs/sdd-tdd.md`). Nhiều ý lấy từ [RapidRAW](https://github.com/CyberTimon/RapidRAW).

## Tính năng

### 1. Thêm cách chọn vùng

- Cọ tô vùng bằng tay.
- Tự nhận ra trời hoặc người. Cần một mô hình chạy trên máy; phải xem giấy phép và dung lượng trước.
- Phủ màu lên ảnh để thấy phần nào đang được chọn.

### 2. Dựng thẳng nhà cửa

Chụp ngước lên thì nhà bị chụm lại ở trên. Cần nắn phối cảnh; "Tự làm thẳng" hiện chỉ xoay ảnh.

### 3. Ống kính, máy ảnh và định dạng

- Sửa ống kính cho lens khác: đã có cho EF-M 15-45mm trên EOS M3 (`crates/core/src/lens.rs`), số đo lấy từ Lensfun. Cả JPEG đã đổi cỡ và tỉ lệ 4:3, 16:9, 1:1 cũng chưa hỗ trợ.
- Thêm máy ảnh ngoài Canon CR2. Mỗi máy cần một ảnh RAW mẫu có giấy phép dùng được.
- Xuất thêm định dạng khác JPEG.

### 4. Ý nhỏ

- Tìm ảnh nét nhất: nhận ra mắt nhắm, và nhớ nhãn sau khi đóng thư mục.
- Xoá vết: kéo chỗ lấy mẫu bằng tay, và tô vệt dài như dây điện.

## Phát hành

- App mới ký tạm (ad-hoc). Muốn người khác tải về mở được ngay thì cần tài khoản Apple Developer để ký và notarize.
- Gói hiện tại chỉ dành cho máy Mac chip Apple.

## Chưa kiểm tra

- `.github/workflows/release.yml` chưa chạy lần nào. Đẩy một tag mới thì nó tạo bản nháp trên GitHub Releases; tải thử rồi mới bấm công bố.
- AI chỉnh ảnh với Claude thật từ trong app. Test dùng một chương trình giả.
- `scripts/tdd mutate` cho các spec 004 đến 010.
- Bộ nhớ khi đang phóng 100%.

## Giới hạn đã biết

- Tự làm thẳng theo đường rõ nhất, kể cả khi đường đó vốn nghiêng.
- Tự chỉnh nâng sáng nhẹ cả ảnh đêm.
- Xoá vết hợp với vết nhỏ trên nền đều; vết nằm vắt qua một cạnh rõ có thể lộ.
- Vùng theo màu đổi cả vật khác cùng màu trong vùng.
