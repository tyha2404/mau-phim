# Feature Specification: AI chỉnh ảnh như một chuyên gia hậu kỳ

**Feature Branch**: `020-ai-expert-edit`

**Created**: 2027-01-02

**Status**: Draft

**Input**: User description: "Tôi là người mới, không biết gì về hậu kỳ nên sẽ phụ thuộc rất nhiều vào AI. AI là chuyên gia chỉnh ảnh hậu kỳ, phải chỉnh ảnh thật đẹp, có thể tham khảo màu ảnh và thông số trên mạng nếu cần."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Một lần bấm, ảnh đẹp (Priority: P1)

Người mới mở ảnh và bấm "AI chỉnh ảnh", không cần ghi gì. AI làm như một chuyên gia hậu kỳ: xem ảnh thiếu gì, dùng mọi công cụ chỉnh màu của app (không chỉ chín thanh như hiện nay), **xem lại chính kết quả mình vừa chỉnh** và sửa tiếp nếu chưa đẹp, rồi mới đưa cho người dùng.

**Why this priority**: đây là toàn bộ điều người dùng cần. Hiện AI chỉ nhìn ảnh gốc một lần, đoán con số và không bao giờ thấy ảnh sau khi chỉnh, lại chỉ được dùng chín thanh.

**Independent Test**: bấm "AI chỉnh ảnh" trên một ảnh tối, lệch màu; ảnh nhận được là bản đã qua ít nhất một lượt AI tự xem lại, kèm lời giải thích dễ hiểu.

**Acceptance Scenarios**:

1. **US1/AC1** **Given** một ảnh chưa chỉnh, **When** bấm "AI chỉnh ảnh", **Then** AI được xem ảnh sau khi áp thông số đầu tiên, và thông số cuối cùng là bản AI đã duyệt
2. **US1/AC2** **Given** AI chỉnh đường cong, từng màu, độ trong, viền tối, độ nét hay khử nhiễu, **When** có kết quả, **Then** các chỉnh đó được áp lên ảnh, được đánh dấu là do AI và hoàn tác được
3. **US1/AC3** **Given** đang chờ AI, **When** AI sang lượt tự xem lại, **Then** người dùng thấy app đang làm bước nào và bấm "Thôi" được
4. **US1/AC4** **Given** AI đã chỉnh xong, **When** bấm "Hoàn tác đề xuất" một lần, **Then** ảnh về đúng như trước khi nhờ AI
5. **US1/AC5** **Given** một ảnh, **When** AI chỉnh, **Then** cùng với ảnh, AI nhận số đo dải độ sáng và dải màu của ảnh gốc, và ở mỗi lượt xem lại là số đo của ảnh đã chỉnh
6. **US1/AC6** **Given** bản chỉnh làm cháy vùng sáng, bết vùng tối hay ám màu, **When** AI xem lại, **Then** số đo nói rõ điều đó và AI được yêu cầu sửa trước khi chốt

---

### User Story 2 - Chưa ưng thì nói bằng lời thường (Priority: P2)

Người mới không biết kéo thanh nào. Sau khi AI chỉnh, có sẵn vài nút: "Sáng hơn", "Ấm hơn", "Tự nhiên hơn", "Đậm chất phim hơn", và ô ghi vẫn dùng được. AI sửa tiếp từ bản đang có, không làm lại từ đầu.

**Why this priority**: "đẹp" mỗi người một khác; đây là cách người mới chỉnh theo ý mình mà vẫn không cần biết hậu kỳ.

**Independent Test**: sau một lần AI chỉnh, bấm "Ấm hơn"; ảnh ấm hơn bản vừa rồi, các chỉnh khác giữ lại.

**Acceptance Scenarios**:

1. **US2/AC1** **Given** AI vừa chỉnh xong, **When** bấm "Ấm hơn", **Then** AI nhận bản đang có và yêu cầu đó, và kết quả là một bước hoàn tác riêng
2. **US2/AC2** **Given** người dùng đã tự kéo một thanh sau khi AI chỉnh, **When** nhờ AI sửa tiếp, **Then** AI bắt đầu từ bản đang hiện, gồm cả thanh người dùng vừa kéo

---

### User Story 3 - Tham khảo phong cách trên mạng (Priority: P3)

Khi người dùng ghi một phong cách AI cần tra ("màu phim Hàn Quốc", "kiểu Portra 400"), AI được tìm trên mạng công thức màu và thông số tham khảo trước khi chỉnh, và nói đã tham khảo gì.

**Why this priority**: AI đã biết nhiều phong cách sẵn; tra mạng chỉ thêm giá trị cho phong cách lạ hoặc mới, và làm chậm hơn.

**Independent Test**: ghi một phong cách và nhờ AI chỉnh; lời giải thích nêu nguồn tham khảo.

**Acceptance Scenarios**:

1. **US3/AC1** **Given** đã đồng ý cho tra mạng, **When** ô ghi có một phong cách, **Then** AI được phép tìm trên mạng, và lời giải thích nêu đã tham khảo ở đâu
2. **US3/AC2** **Given** ô ghi để trống, **When** nhờ AI chỉnh, **Then** AI không lên mạng
3. **US3/AC3** **Given** mất mạng tìm kiếm hay không tra được, **When** AI đang chỉnh, **Then** AI vẫn chỉnh bằng hiểu biết sẵn có và nói là không tra được

### Edge Cases

- **EC1** Lượt tự xem lại lỗi hoặc quá giờ: áp bản của lượt trước và nói rõ là AI chưa kịp xem lại
- **EC2** Bấm "Thôi": ảnh giữ nguyên như trước khi nhờ AI, câu trả lời đến muộn bị bỏ
- **EC3** AI trả về số ngoài giới hạn hoặc đường cong hỏng: ép về giới hạn, phần hỏng bị bỏ, không làm hỏng ảnh
- **EC4** Người dùng đổi sang ảnh khác khi AI đang làm: kết quả vẫn vào đúng ảnh đã nhờ
- **EC5** Ảnh đã có khung cắt, vùng chỉnh riêng hay vết đã xoá: AI không đụng tới
- **EC6** AI không bao giờ tự lặp quá hai lượt xem lại
- **EC7** Ảnh cố ý rất tối, rất sáng hay một tông màu (đêm, tuyết, hoàng hôn): số đo chỉ để tham khảo, AI không được kéo về trung bình

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: AI MUST được dặn rằng nó là chuyên gia hậu kỳ, làm theo thứ tự của thợ chỉnh ảnh (phơi sáng, cân bằng trắng, vùng sáng và tối, tương phản, màu, rồi hoàn thiện), nhắm tới ảnh đẹp rõ rệt chứ không chỉ sửa lỗi.
- **FR-002**: AI MUST dùng được mọi chỉnh màu toàn ảnh của app: màu phim, các thanh cơ bản, trộn từng màu, đường cong, độ trong, viền tối, độ nét, khử nhiễu, hạt phim. Không cắt ảnh, không xoá vết, không thêm vùng.
- **FR-003**: AI MUST được xem ảnh sau khi áp thông số của mình, cùng ảnh gốc, ít nhất một lần và nhiều nhất hai lần trước khi chốt.
- **FR-004**: Người dùng MUST thấy tiến trình và dừng được.
- **FR-005**: Lời giải thích MUST bằng lời thường, nói ảnh thiếu gì và đã làm gì.
- **FR-006**: Người dùng MUST nhờ sửa tiếp được bằng nút có sẵn hoặc ô ghi, từ bản đang hiện.
- **FR-007**: Tra mạng MUST chỉ chạy khi người dùng ghi yêu cầu và đã đồng ý. Từ khoá tìm kiếm MUST NOT chứa tên file, đường dẫn hay thông tin về người trong ảnh. Nội dung trên mạng chỉ được ảnh hưởng tới các con số trong giới hạn.
- **FR-008**: Mỗi lần AI chỉnh MUST là đúng một bước hoàn tác.
- **FR-009**: AI MUST kiểm tra dải độ sáng (phân bố từ tối tới sáng, phần cháy, phần bết, điểm đen và điểm trắng) và dải màu (độ ám màu, độ đậm và độ sáng theo từng nhóm màu) bằng số đo app tính từ chính ảnh, không chỉ nhìn bằng mắt.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Trên 10 ảnh của người dùng, bản AI mới được chọn là đẹp hơn bản AI hiện tại ở ít nhất 7 ảnh (người dùng xem cạnh nhau, không biết bản nào là bản nào).
- **SC-002**: Từ lúc bấm tới lúc có ảnh, không tra mạng: dưới 60 giây trong 9 trên 10 lần.
- **SC-003**: Người mới đi từ ảnh gốc tới ảnh ưng ý mà không kéo thanh nào.

## Assumptions

- Ảnh chỉ gửi tới Claude qua tài khoản trên máy, như hiện nay; AI vẫn chỉ đặt thông số, không vẽ lại ảnh.
- Mỗi lần chỉnh tốn nhiều lượt dùng tài khoản Claude hơn hiện nay (2 đến 3 lần gọi thay vì 1), và lâu hơn. Đổi lại là ảnh đẹp hơn.
- Dùng mô hình Claude mạnh nhất mà vẫn đạt SC-002; chọn cụ thể ở bước plan bằng cách đo.
- "Tự cân sáng và màu" trên máy giữ nguyên.

## Checks *(mandatory)*

- **Data and permissions**: Ghi bản chỉnh trong `.mauphim` như hiện nay. Gửi thêm bản thu nhỏ đã chỉnh cho Claude, và (chỉ US3) từ khoá tìm kiếm ra mạng, nên hộp hỏi đồng ý nói rõ hai điều này và hỏi lại một lần cả người đã đồng ý trước đây. Không đồng ý thì không gửi gì.
- **States**: Đang chỉnh (nói bước nào, có "Thôi"), lỗi (như hiện nay, có "Thử lại"), cửa sổ nhỏ nhất vẫn đủ chỗ cho các nút sửa tiếp.
- **Compatibility**: Bản chỉnh và đề xuất AI đã lưu vẫn mở được. Ảnh bản xem trước vẫn khớp ảnh xuất.
