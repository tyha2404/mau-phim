# Việc để làm sau

Bản 0.3.1 dừng ở spec 012 (bố cục mới). Danh sách này xếp theo mức có ích với người mới chỉnh ảnh. Mỗi tính năng làm theo quy trình spec trước, test trước (`docs/sdd-tdd.md`). Nhiều ý lấy từ [RapidRAW](https://github.com/CyberTimon/RapidRAW).

## Tính năng

### 1. Tìm ảnh đẹp nhất trong loạt ảnh giống nhau

Một buổi chụp có nhiều tấm gần như nhau. App xem cả thư mục ngay trên máy, gom các tấm chụp liền nhau và giống nhau, chỉ ra tấm nét nhất mỗi nhóm và tấm bị mờ. App chỉ gợi ý, không tự loại, xoá hay di chuyển ảnh.

- Đã có code thử ở nhánh `011-best-shots` (chỉ có trên máy): `crates/core/src/best.rs` và `crates/core/examples/best.rs`. **Chưa có spec, chưa có test, chưa chạy ra kết quả lần nào.**
- Gom nhóm: so bản tí hon của ảnh, cùng chiều, chụp cách nhau tối đa 2 phút.
- Độ nét: so chi tiết mảnh với chi tiết thô ở những ô rõ nhất, để nền mờ có chủ ý không bị coi là ảnh mờ.
- Cần làm trước khi viết spec: chạy trên ảnh thật để chọn ngưỡng giống nhau (đang là 0,75) và ngưỡng mờ.
- Giao diện dự kiến: một dòng bấm trong dải ảnh, có tiến độ và nút thôi; xong thì lọc được "chỉ hiện ảnh nên xem".

### 2. Thêm cách chọn vùng

- Cọ tô vùng bằng tay.
- Tự nhận ra trời hoặc người. Cần một mô hình chạy trên máy; phải xem giấy phép và dung lượng trước.
- Phủ màu lên ảnh để thấy phần nào đang được chọn.

### 3. Dựng thẳng nhà cửa

Chụp ngước lên thì nhà bị chụm lại ở trên. Cần nắn phối cảnh; "Tự làm thẳng" hiện chỉ xoay ảnh.

### 4. Ống kính, máy ảnh và định dạng

- Sửa méo và tối góc theo ống kính. Ảnh JPEG của máy thường đã được sửa, nên chủ yếu có ích với RAW.
- Thêm máy ảnh ngoài Canon CR2. Mỗi máy cần một ảnh RAW mẫu có giấy phép dùng được.
- Xuất thêm định dạng khác JPEG.

### 5. Ý nhỏ

- Xoá vết: kéo chỗ lấy mẫu bằng tay, và tô vệt dài như dây điện.

## Phát hành

- Tạo repo công khai `mau-phim` trên GitHub rồi đẩy `main` và tag `v0.3.0`, `v0.3.1`. CI chưa chạy lần nào, nên xem kết quả lần đầu.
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
