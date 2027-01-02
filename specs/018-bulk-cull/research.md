# Research

Đo ngày 2027-01-02 trên ảnh thật trong `samples/` (192 ảnh, M1 Pro 8 nhân), ngay trên máy, bằng chương trình riêng ở thư mục tạm. Chỉ đọc số, không mở xem ảnh.

## R1. Chấm nét vào chủ thể

- **Decision**: đo ở vùng máy đã lấy nét, ghi trong Canon MakerNote (thẻ `0x3c`, cùng dạng AFInfo2). Cả loạt dùng **một** vùng chung để so: vùng được nhiều tấm trong loạt đồng ý nhất, hoà thì vùng gần giữa ảnh hơn, nới thêm 10% mỗi cạnh. Ảnh không ghi vùng, hoặc cả loạt không đo được ở đó, thì đo cả ảnh như spec 017.
- **Rationale**: 189/191 ảnh JPEG có vùng lấy nét (2 ảnh không khoá nét). Đo vùng riêng của từng tấm thì không bắt được tấm nét vào nền, vì vùng của nó nằm đúng trên nền.
- **Giới hạn**: nếu phần lớn loạt lấy nét vào nền, hoặc loạt chỉ có hai tấm và tấm sai gần giữa ảnh hơn, thì vẫn chấm sai. Ảnh đứng riêng lấy nét vào nền không phát hiện được.
- **Chiều trục dọc**: Y dương hướng **xuống** (ảnh chưa xoay), gốc ở giữa ảnh. Người dùng xem khung vẽ trên ảnh thật của EOS M3 và chốt ngày 2027-01-02; khớp với phép đo (hướng xuống thắng 21, hướng lên 15). Máy EOS dòng khác có thể ngược lại: app hiện chỉ đọc RAW Canon CR2, nên chỉ tin vùng lấy nét của máy đã kiểm tra (`Canon EOS M3`), máy khác đo cả ảnh.
- **Alternatives considered**: mô hình nhận chủ thể hoặc khuôn mặt (nặng, thêm giấy phép, ngoài phạm vi); ưu tiên giữa ảnh (sai với bố cục lệch).

## R2. Ảnh mờ nhẹ

- **Decision**: giữ cách đo chi tiết mảnh so với thô, đo trên ảnh xám cạnh dài tới 3000 (trước là 2400). Ngưỡng "Kém nét" và "Có thể mờ" hiệu chỉnh lại khi làm, theo cách đo của spec 017. "Có thể mờ" vẫn tính trên cả ảnh.
- **Rationale**: rung giả lập 3 điểm làm giá trị còn 0,59 (giữa), 97% ảnh xuống dưới 0,85 khi đo ở vùng lấy nét. Lạc quan hơn thật: làm nhoè sau khi thu nhỏ cũng làm mịn nhiễu.

## R3. Gom loạt

- **Decision**: bản xám 24×24, thử xê dịch tới 3 ô mỗi chiều và lấy độ giống cao nhất; so với tối đa 3 tấm gần nhất của mỗi loạt đang mở, nên một tấm chen giữa không cắt loạt. Ngưỡng bắt đầu từ 0,80, chỉnh trên bộ ảnh người dùng chấm. Giữ giới hạn 120 giây và cùng chiều.
- **Rationale**: lấy ngưỡng là mức 99,9% của các cặp chụp cách hơn 10 phút (chắc chắn khác cảnh):

| Cách so | Ngưỡng | Cặp liền nhau vượt (139) | Cách 2–3 ảnh (182) |
|---|---|---|---|
| 12×12, không xê dịch (hiện tại) | 0,69 | 39 | 29 |
| 12×12, xê 1 | 0,74 | 49 | 35 |
| 24×24, xê 3 | 0,71 | 53 | 36 |

Chưa biết các cặp thêm được có đúng là cùng cảnh không: cần người dùng chấm (SC-002).

## R4. Tốc độ

- **Đo hiện tại**: 12,7 giây cho 192 ảnh. Mục tiêu SC-006: dưới 6,3 giây.
- **Decision**: đổi sang xám và thu nhỏ bằng trung bình khối trong một lượt, và 6 luồng thay vì 4. Không thêm thư viện.
- **Rationale**: chỉ đọc JPEG mất 4,5 giây (4 luồng), 3,5 (6 luồng); thu nhỏ ảnh màu rồi đổi xám đưa lên 11,2 giây. Xám rồi trung bình 2×2, 6 luồng: 3,2 giây.
- **Alternatives considered**: đọc JPEG ở nửa cỡ bằng `jpeg-decoder` (chậm hơn: 5,5 giây ở 6 luồng).
- 6 luồng giữ tối đa 6 ảnh lớn, khoảng 420 MB trong lúc xem.

## R5. Nhớ phần đã xem

- **Decision**: một file JSON cho mỗi thư mục ảnh, trong thư mục dữ liệu của app (`seen/`). Nhớ số đo của từng ảnh, không nhớ nhãn; nhãn tính lại mỗi lần. File ảnh đổi cỡ hoặc giờ sửa thì đo lại.
- **Rationale**: không ghi vào thư mục ảnh (FR-005, EC8); tính lại nhãn gần như tức thì; đổi ngưỡng ở bản sau không phải đo lại.
- **Alternatives considered**: ghi vào `.mauphim/` cạnh ảnh (hỏng với thư mục khoá ghi); SQLite (thêm thư viện cho vài trăm dòng).

## R6. Kết quả khi làm (2027-01-02)

- **Đổi so với R1**: so cả ảnh, và chỉ đo theo vùng chung cho tấm mà vùng lấy nét của nó không chạm vùng đó. Đo mọi tấm theo vùng ghi "Kém nét" 24 trên 38 ảnh; người dùng xem ba loạt và thấy tấm nào cũng nét (EC12). Vùng so rộng ít nhất 20% mỗi cạnh.
- **Nhãn trên 190 ảnh JPEG**: 23 loạt; 23 "Nét nhất", 34 "Tương tự", 4 "Kém nét", 1 "Có thể mờ".
- **SC-004**: rung giả lập 3 điểm ở cỡ đo 3000 làm 97% ảnh xuống dưới 0,85 khi so cả ảnh.
- **SC-005**: Một ảnh thử bị ghi "Có thể mờ" nhưng người dùng xác nhận chỉ hậu cảnh mờ, lá ở gần vẫn nét. Nay chỉ ghi khi vùng lấy nét cũng mờ (EC11).
- **SC-006**: 3,9 tới 6,3 giây cho 192 ảnh qua các lần đo (trước 12,7).
- **Chưa kiểm**: ảnh lấy nét vào nền thật (chưa có ví dụ từ người dùng), và 4 ảnh "Kém nét" còn lại.
