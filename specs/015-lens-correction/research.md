# Research: Sửa ống kính

Đo và đọc ngày 2026-12-29.

## R1. Số đo lấy từ đâu

- **Decision**: mục "Canon EF-M 15-45mm f/3.5-6.3 IS STM" trong `data/db/mil-canon.xml` của [Lensfun](https://github.com/lensfun/lensfun), chép thành một file JSON riêng `crates/core/data/ef-m-15-45.json` có ghi nguồn, giấy phép và việc đã đổi dạng. File được nhúng vào app bằng `include_str!`.
- **Rationale**: đúng lens, đúng cỡ cảm biến (hệ số 1,613 của EOS M3). Giấy phép CC BY-SA 3.0 chỉ áp cho dữ liệu, nên để file riêng. `serde_json` đã có sẵn, không cần thư viện mới.
- **Alternatives**: thư viện Lensfun (thêm mã C, và cả cơ sở dữ liệu cho một lens); tự đo lens (không có bảng đo).

## R2. Công thức

- **Decision**: theo Lensfun. `r` tính từ tâm ảnh.
  - Méo (`ptlens`): `Rd = a·Ru⁴ + b·Ru³ + c·Ru² + (1−a−b−c)·Ru`, với `r = 1` ở nửa cạnh ngắn. Đi từ ảnh đã sửa về ảnh gốc, đúng chiều cần để lấy mẫu.
  - Viền màu (`poly3`): kênh đỏ và lam có bán kính riêng `Rd = Ru·(b·Ru² + c·Ru + v)`, sau bước méo.
  - Tối góc (`pa`): sáng còn lại `1 + k1·r² + k2·r⁴ + k3·r⁶`, với `r = 1` ở góc ảnh, tính trên ảnh gốc.
- Giữa hai mức đã đo thì nội suy tuyến tính các hệ số: theo tiêu cự, và theo log của khẩu độ. Ngoài khoảng thì lấy mức gần nhất.
- Phóng vừa đủ để cả viền lấy mẫu nằm trong ảnh gốc, nên không có mép đen.
- **Đã tính thử** ở 15, 16, 18, 21, 24, 26, 28, 35, 40, 45mm: bán kính luôn tăng đều nên đi ngược được. Điểm ảnh xê dịch nhiều nhất 1,52% cạnh dài (15mm), 0,62% ở 45mm. Ở 15mm mất khoảng 2% ở giữa hai mép trái, phải.

## R3. Máy đã sửa gì

- **Decision**: đọc thẻ MakerNote 0x4016 của Canon, mảng `int32`: phần tử 5 là tối góc, 6 là viền màu, 7 là méo (theo [ExifTool](https://github.com/exiftool/exiftool/blob/master/lib/Image/ExifTool/Canon.pm)).
- Vị trí trong MakerNote tính từ đầu khối TIFF. `kamadak-exif` cho cả khối này, nên chỉ cần tự đọc một IFD, có kiểm tra giới hạn.
- 190 trên 190 ảnh mẫu: tối góc 1, viền màu 1, méo 0.
- Ảnh RAW: cảm biến chưa được sửa gì, nên sửa cả ba. Bản JPEG trong RAW, dùng cho xem nhanh, thì theo thẻ như JPEG.
- Không đọc được thẻ: chỉ sửa méo (EC3).

## R4. Ảnh nào sửa được

- **Decision**: máy là Canon EOS M3, tên lens khớp, có tiêu cự, và cỡ ảnh là cỡ 3:2 máy ghi ra. Theo [trang của Canon](https://www.canon-europe.com/cameras/eos-m3/specifications/): 6000×4000, 4320×2880, 2880×1920, 2304×1536, 720×480, và bản xoay dọc.
- **Rationale**: số đo gắn với tâm ảnh và cỡ cảm biến. Ảnh đã cắt không còn đúng tâm.
- **Hệ quả**: JPEG đã thu nhỏ ở app khác, và JPEG máy ghi ở tỉ lệ 4:3, 16:9, 1:1, chưa được hỗ trợ. Cả 190 ảnh mẫu là 6000×4000 nên không bị ảnh hưởng.
- Thiếu khẩu độ thì bỏ phần tối góc.

## R5. Đặt bước sửa ở đâu

- **Decision**: gộp vào bước cắt `crop::cut`: từ điểm của ảnh kết quả đi ngược qua cắt, xoay, rồi qua ống kính, và lấy mẫu **một lần**. `crop::Map` đi cùng đường, nên vết và vùng vẫn lưu theo ảnh gốc.
- **Rationale**: lấy mẫu một lần thì ảnh ít mềm hơn, không tốn thêm một bản 24 MP (288 MB). Vết và vùng nằm đúng chỗ khi bật, tắt hay dán kiểu, không phải đổi số đã lưu (EC5).
- **Khung cắt**: vẫn là hình chữ nhật trên ảnh đã sửa. Vật trong khung xê dịch nhiều nhất 1,52% cạnh dài. Không thể giữ đúng tuyệt đối, vì khung chữ nhật trên ảnh cong không còn là chữ nhật trên ảnh thẳng. Vì vậy EC5 trong spec được viết lại.
- **Alternatives**: sửa ngay khi mở ảnh rồi mới làm mọi việc khác (lấy mẫu hai lần khi có nghiêng, thêm bộ nhớ, mọi toạ độ đã lưu bị lệch).

## R6. Lưu

- **Decision**: thêm `lens: bool` vào `Params`, chỉ ghi khi bật; bản chỉnh khi đó mang số 6, kiểu đã lưu mang số 3. Còn lại giữ số cũ.
- **Rationale**: app cũ bỏ qua trường lạ rồi ghi đè mất; số mới làm nó từ chối. Hai nơi này đã có sẵn cơ chế đó.
- Chỉ lưu "bật", không lưu hệ số: mỗi ảnh tự tính theo tiêu cự của nó, nên chép kiểu là đúng (US1/AC5, EC7).
