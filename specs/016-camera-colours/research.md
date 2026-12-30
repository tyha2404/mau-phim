# Research

Đo ngày 2026-12-29 trên `samples/m3.CR2` bằng code tạm (đã bỏ). Sai lệch là khoảng cách OKLab × 100, trung bình trên các ô 40×40 điểm.

## R1. Dạng của cách chuyển màu

- **Decision**: ma trận 3×3 giữ nguyên màu xám, trên ánh sáng tuyến tính, rồi một đường cong sáng chung cho ba kênh, 17 điểm (`curve`), đặt ngay sau bước nén sáng sẵn có và trước mọi thanh chỉnh.
- **Rationale**: từ 6,1 xuống 0,84 trên cả ảnh. Học nửa trái thử nửa phải 1,17, ngược lại 1,10. Kéo sáng vẫn làm trên dữ liệu RAW nên không mất chi tiết.
- **Alternatives considered**: chỉ đường cong sáng (còn 2,3); đa thức bậc hai trong OKLab (khớp tốt hơn chút ít nhưng dễ ra màu lạ ở sắc ít gặp); dữ liệu Picture Style của Canon (không có quyền dùng).

## R1b. Từng sắc và từng điểm

- **Decision**: thêm độ đậm riêng cho 12 nấc sắc, trên màu hiển thị. Khi tính độ đậm thì dựng 25 điểm thật của mỗi ô rồi mới lấy trung bình.
- **Rationale**: chỉ ma trận thì vàng còn 0,85 lần của máy với mọi trọng số đã thử. Ở ISO 5000, dựng từ màu trung bình của ô cho độ đậm khác hẳn dựng từng điểm.

## R1c. Cứu vùng sáng và tối

- **Decision**: khi kéo thanh cứu vùng sáng, vùng tối hoặc đổi sáng, đường cong của máy nhả dần về đường thẳng ở vùng đó.
- **Rationale**: máy ép hai đầu dải sáng. Giữ nguyên thì chi tiết lấy lại được ít hơn nền dịu (US1/AC3).

## R2. Không để màu hiếm bị sai (EC4)

- **Decision**: ô của sắc nhiều được giảm trọng số, hệ số bị kéo về "không đổi" và bị chặn trong một khoảng.

## R3. Góc ảnh (EC6)

- **Decision**: chỉ học từ phần giữa, nơi góc tối và méo ống kính không đáng kể.

## R4. Khi nào không dùng (EC2, EC3)

- **Decision**: bỏ khi JPEG khác tỉ lệ với RAW, khi JPEG gần như không còn màu mà RAW có, hoặc khi sai lệch sau khi khớp vẫn lớn hoặc không giảm.

## R5. Bản chỉnh cũ

- **Decision**: trường `soft` (nền dịu), mặc định tắt. Đọc bản chỉnh số 6 trở xuống của ảnh RAW thì bật `soft`. Bản chỉnh của ảnh RAW luôn ghi số 7; của JPEG giữ số như trước.
- **Rationale**: không có trường này trong file cũ nghĩa là "nền dịu", còn trong file mới nghĩa là "như máy ảnh". Số phiên bản phân biệt hai nghĩa, và app cũ sẽ từ chối thay vì ghi đè.
- Nền màu thuộc về từng ảnh, như khung cắt: chép kiểu và kiểu đã lưu không mang theo (EC7).
