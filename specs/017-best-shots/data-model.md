# Data Model

Không lưu gì ra đĩa.

- `best::Look { tiny, tall, taken, sharp: Option<f32> }`: những gì nhớ về một ảnh. `sharp` trống khi ảnh ít chi tiết.
- `best::Verdict { Best, Similar, Softer, Blurry }`
- `best::judge(&[(PathBuf, Option<Look>)]) -> HashMap<PathBuf, Verdict>`: tính lại được bất cứ lúc nào, nên dọn ảnh xong không phải đọc lại file (EC9). Ảnh không có trong kết quả là ảnh đứng riêng, hoặc không đọc được.
- "Xem lại" = ảnh có nhãn khác `Best`; "Nên xem" = mọi ảnh còn lại.
