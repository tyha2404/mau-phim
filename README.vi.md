# MauPhim

[English](README.md) · [Lịch sử thay đổi](CHANGELOG.md) · [Báo lỗi](https://github.com/tyha2404/mau-phim/issues)

![MauPhim với một ảnh, sáu hãng máy ảnh cùng các màu phim, và các thanh AI đã kéo](docs/img/mau-phim-vi.png)
*Ảnh thử theo giấy phép CC0, bản chỉnh là ví dụ.*

**App chỉnh ảnh cho người mới trên macOS: ít nút, mỗi thanh có một câu giải thích, AI kéo thanh và cho xem nó đã kéo gì.**

MauPhim là mã nguồn mở. App mở ảnh RAW (`.CR2`) của Canon EOS M3 hoặc JPEG, chọn một trong 34 màu gợi theo phong cách của 6 hãng máy ảnh (Fujifilm, Ricoh GR, Leica, Nikon, Sony, Canon), để AI kéo sẵn các thanh rồi sửa lại theo ý mình.

App không bao giờ sửa ảnh gốc. Bản chỉnh nằm trong thư mục ẩn `.mauphim` cạnh ảnh, nên chép cả thư mục ảnh đi nơi khác thì bản chỉnh đi theo.

## Cài

**macOS** (chip Apple, macOS 12 trở lên), cài nhanh một dòng:

```sh
curl -fsSL https://raw.githubusercontent.com/tyha2404/mau-phim/main/scripts/install.sh | sh
```

Hoặc tải gói `.dmg` hay `.zip` mới nhất ở [Releases](https://github.com/tyha2404/mau-phim/releases) rồi kéo **MauPhim.app** vào `/Applications`.

> **macOS:** app chưa có chữ ký Apple Developer nên lần đầu macOS có thể chặn. Chạy `xattr -cr "/Applications/MauPhim.app"` một lần, hoặc vào **Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Vẫn mở**.

## Dùng

1. Bấm **Chọn thư mục ảnh**. Chụp nhiều tấm giống nhau thì bấm **Tìm ảnh nét nhất**: app ghi nhãn tấm nét nhất và tấm có thể mờ, còn giữ hay loại là do bạn. Nhãn được nhớ khi bạn mở lại thư mục. Muốn loại luôn ảnh kém nét và mờ thì bấm **Loại N ảnh kém nét và mờ**. Cùng lần bấm đó, app gửi phần cắt quanh chỗ lấy nét của từng loạt cho Claude (lần đầu hỏi đồng ý), rồi kết hợp hai bên. Muốn xem lại từ đầu thì bấm **Tìm lại**.
2. Bấm một màu phim dưới ảnh, bấm **Tự chỉnh** để cân sáng và màu ngay trên máy, hoặc ghi ý muốn rồi bấm **AI chỉnh ảnh**.
3. Kéo lại các thanh nếu cần, hoặc mở mục khác ở bên phải: **Cắt** (có nút **Tự làm thẳng**). **Vùng** chỉ đổi một phần ảnh, như bầu trời hay khuôn mặt; bấm thêm vào một màu thì chỉ màu đó đổi. **Xoá vết**: bấm vào mụn, đốm bụi hay vật nhỏ. **Chi tiết** có các thanh và công cụ sâu hơn, nút **Sửa ống kính** cho lens EF-M 15-45mm trên EOS M3, và với ảnh RAW có nút **Màu như máy ảnh** (bật sẵn; tắt đi thì nền dịu hơn). App tự lưu.
4. Bấm **Xuất ảnh**. Dòng ngay trên nút cho chọn cỡ để đăng mạng hay gửi nhanh. Muốn làm cả bộ thì bấm **Chọn nhiều ảnh**.

**Làm cả nhóm:** chọn nhiều ảnh (Space, ⌘A hoặc ⌘ bấm) rồi bấm **Giữ**, **Loại**, **Bỏ dấu** hoặc **Bỏ N ảnh vào Thùng rác**. Phím Delete cũng dọn ảnh đang chọn, và luôn hỏi trước.

**Lọc ảnh sau buổi chụp:** bấm ⇧P với ảnh đẹp, ⇧X với ảnh hỏng, Z để soi nét. Xong thì bấm ô có dấu gạch chéo trên dải ảnh rồi bấm **Bỏ … ảnh vào Thùng rác**. App luôn hỏi trước, và bạn lấy lại được từ Thùng rác.

| Phím | Việc |
|---|---|
| ← → ↑ ↓ | Đổi ảnh |
| ⌘1…⌘5 | Mở mục: màu, chi tiết, vùng, xoá vết, cắt |
| 1…9, 0 | Chọn màu phim trong hãng đang mở, bỏ màu phim |
| [ ] và ; ' | Tối/sáng, lạnh/ấm |
| Z hoặc bấm đúp vào ảnh | Phóng to 100%, rồi kéo để xem chỗ khác |
| Chụm hai ngón, bánh xe chuột, hoặc ⌘ và cuộn | Phóng to, thu nhỏ tại chỗ con trỏ, tới 400% |
| P, X | Giữ, loại ảnh |
| ⇧P, ⇧X | Giữ hoặc loại, rồi sang ảnh kế |
| D | So hai ảnh cạnh nhau |
| C, ⌘[ ⌘] | Cắt, xoay |
| J | Tô dấu chỗ cháy trắng và đen kịt |
| giữ `\` | Xem ảnh gốc |
| ⌘Z, ⇧⌘Z, ⌘⌫ | Hoàn tác, làm lại, đặt lại ảnh |
| ⌘C, ⌘V | Chép kiểu chỉnh sang ảnh khác |
| dấu cách, ⌘-bấm, ⇧-bấm, ⌘A, Esc | Chọn nhiều ảnh, thôi chọn |
| A | Tự chỉnh sáng và màu |
| ⌘↩ | AI chỉnh ảnh |
| ⌘E | Xuất ảnh |
| ⌘O | Mở thư mục ảnh |
| ⌘/ | Bảng phím tắt đầy đủ |

## AI

Cần [Claude Code](https://claude.com/claude-code) đã đăng nhập trên máy. Khi bạn bấm nút, app gửi tới Anthropic một bản thu nhỏ (cạnh dài 1000 px, không có ngày chụp, máy ảnh hay vị trí), ảnh mẫu nếu có, và điều bạn ghi. Sau đó AI được xem ảnh đã chỉnh để tự sửa (nhiều nhất hai lần), và nếu bạn ghi một phong cách thì AI có thể tìm trên mạng bằng từ khoá về phong cách đó. App hỏi trước lần đầu. AI chỉ trả về màu phim và con số cho các thanh, không vẽ lại ảnh. Mọi việc khác chạy không cần mạng.

## Phát triển

Cần Rust và Xcode Command Line Tools.

```sh
scripts/fetch-sample.sh            # ảnh RAW mẫu (CC0) cho test
cargo run -p mau-phim-app          # chạy app
scripts/package-macos.sh           # đóng gói ra dist/ (.app, .dmg, .zip, SHA256SUMS; thêm --universal nếu cần cả Intel)
scripts/install.sh --local         # cài MauPhim.app vào /Applications
scripts/tdd gate                   # linter và mọi test
```

Muốn góp code hoặc ảnh RAW mẫu: xem [CONTRIBUTING.md](CONTRIBUTING.md) (tiếng Anh; bạn có thể viết issue bằng tiếng Việt).

## Lộ trình

1. Thêm cách chọn vùng: cọ, tự nhận ra trời hoặc người
2. Dựng thẳng nhà cửa
3. Sửa thêm ống kính khác, thêm máy ảnh, thêm định dạng xuất

Chi tiết và giới hạn đã biết: [docs/roadmap.md](docs/roadmap.md).

Nhiều mục lấy cảm hứng từ [RapidRAW](https://github.com/CyberTimon/RapidRAW).

## Giấy phép

[GNU AGPL 3.0](LICENSE): bạn được dùng, sửa và chia sẻ; bản bạn chia sẻ cũng phải mở mã nguồn theo cùng giấy phép. Giấy phép của các thư viện: [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).

Màu phim là bản tự dựng theo mắt, không chép dữ liệu của hãng nào; tên hãng và tên màu chỉ để chỉ phong cách. App không liên quan tới Fujifilm, Ricoh, Leica, Nikon, Sony, Canon hay Anthropic.
