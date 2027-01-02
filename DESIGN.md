---
name: MauPhim
description: Bàn chọn ảnh màu xám trung tính với một cây bút sáp vàng
colors:
  wax: "#ffd21f"
  wax-soft: "#ffe173"
  on-wax: "#161300"
  film: "#0e0e0e"
  well: "#1a1a1a"
  panel: "#2a2a2a"
  tray: "#303030"
  table: "#3a3a3a"
  raised: "#3d3d3d"
  line: "#767676"
  quiet: "#c4c4c4"
  ink: "#f2f2f2"
  alarm: "#ff9a8a"
typography:
  headline:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "24px"
    fontWeight: 700
    lineHeight: "32px"
  title:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "20px"
    fontWeight: 700
    lineHeight: "28px"
  body-large:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "16px"
    fontWeight: 400
    lineHeight: "24px"
  body:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.45
  label:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 600
    lineHeight: 1.45
  caption:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: "16px"
rounded:
  sm: "4px"
  md: "10px"
  lg: "12px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "20px"
  2xl: "24px"
components:
  button-main:
    backgroundColor: "{colors.wax}"
    textColor: "{colors.on-wax}"
    typography: "{typography.label}"
    rounded: "{rounded.md}"
    padding: "0 12px"
    height: "32px"
  button-main-hover:
    backgroundColor: "{colors.wax-soft}"
  button-main-disabled:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.quiet}"
  button-ai:
    textColor: "{colors.wax}"
    typography: "{typography.label}"
    rounded: "{rounded.md}"
    padding: "0 12px"
    height: "32px"
  button-ai-hover:
    backgroundColor: "{colors.wax}"
    textColor: "{colors.on-wax}"
  button-plain:
    textColor: "{colors.ink}"
    typography: "{typography.label}"
    rounded: "{rounded.md}"
    padding: "0 12px"
    height: "32px"
  button-plain-hover:
    backgroundColor: "{colors.raised}"
  wish-input:
    backgroundColor: "{colors.well}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.md}"
    padding: "8px 12px"
  slider-thumb:
    backgroundColor: "{colors.ink}"
    size: "18px"
  slider-thumb-ai:
    backgroundColor: "{colors.wax}"
    size: "18px"
  film-label:
    textColor: "{colors.quiet}"
    typography: "{typography.caption}"
  film-label-selected:
    textColor: "{colors.wax}"
  dialog:
    backgroundColor: "{colors.panel}"
    textColor: "{colors.ink}"
    rounded: "{rounded.lg}"
    padding: "24px"
    width: "448px"
---

# Design System: MauPhim

## Overview

**Creative North Star: "Bàn chọn ảnh và cây bút sáp vàng"**

MauPhim giống một bàn chọn ảnh: mặt bàn xám, dải ảnh tối bên trái, một tấm ảnh lớn ở giữa. Trên bàn chỉ có một cây bút sáp vàng. Chỗ nào có nét vàng là chỗ đã được chọn, là việc nên làm tiếp, hoặc là chỗ AI vừa động vào.

Giao diện không tranh màu với ảnh. Mọi nền đều là xám trung tính để mắt nhìn đúng màu; ảnh là thứ nhiều màu nhất trên màn hình. Nét vẽ tay chỉ xuất hiện ở hai chỗ: vòng quanh ảnh đang mở và vệt trên thanh AI đã kéo. Nút, thanh kéo và ô chữ giữ hình dáng quen thuộc để người mới dùng được ngay.

Hệ này không phải một bảng xám với một màu nhấn rải khắp nơi. Màu vàng luôn trả lời được câu hỏi "vì sao chỗ này vàng?".

**Key Characteristics:**
- Nền xám trung tính, không ám màu, xếp lớp bằng độ sáng.
- Một màu nhấn duy nhất là vàng bút sáp, mang nghĩa chứ không trang trí.
- Một họ chữ Archivo cho mọi vai trò.
- Việc AI làm hiện ngay trên từng thanh, kèm vị trí cũ.
- Mỗi thanh kéo có một câu giải thích cho người mới.

## Họ ứng dụng

MauPhim là bản gốc của họ đen vàng gồm MauPhim, Rowlens và Redmine Logtime. Ba app dùng chung vàng `wax`, `wax-soft`, `on-wax`, các nền `film`, `well`, `panel`, đường `raised` và chữ `ink`. Đổi một màu trong số này thì đổi cả `crates/rowlens-app/assets/theme.json` của Rowlens và `src/styles.css` của Redmine Logtime.

## Colors

Một thang xám không ám màu, một màu vàng có nghĩa, và một màu đỏ nhạt cho lỗi.

### Primary
- **Vàng bút sáp** (`wax`, #ffd21f): vòng quanh ảnh đang mở, tên ảnh và màu phim đang chọn, ô đã đánh dấu, nút của việc chính, và mọi dấu AI.
- **Vàng sáp nhạt** (`wax-soft`, #ffe173): chỉ là trạng thái rê chuột của nút chính và các lệnh dạng chữ; cũng là lúc nhấn nút AI.
- **Mực trên sáp** (`on-wax`, #161300): chữ và dấu tích nằm trên nền vàng.

### Neutral
- **Đen dải phim** (`film`, #0e0e0e): cột ảnh bên trái, nhãn "Ảnh gốc" và "100%", thông báo nổi, lớp phủ sau hộp thoại (70%).
- **Xám hốc** (`well`, #1a1a1a): chỗ lõm xuống: ô chữ, ô lệnh, ô ảnh chưa tải hoặc không đọc được.
- **Xám bảng** (`panel`, #2a2a2a): bảng thông số bên phải và hộp thoại.
- **Xám khay** (`tray`, #303030): khay màu phim dưới ảnh.
- **Xám mặt bàn** (`table`, #3a3a3a): vùng ngay quanh ảnh lớn và nền cửa sổ.
- **Xám nổi** (`raised`, #3d3d3d): vạch chia trên nhóm nút đáy.
- **Xám đường kẻ** (`line`, #767676): viền ô chữ, gạch chân lệnh phụ.
- **Xám chữ phụ** (`quiet`, #c4c4c4): câu giải thích, mô tả, tên ảnh chưa chọn.
- **Trắng mực** (`ink`, #f2f2f2): chữ chính, núm thanh kéo, viền focus.

### Trạng thái
- **Đỏ báo lỗi** (`alarm`, #ff9a8a): chỉ dùng cho câu báo lỗi. Lỗi luôn được viết thành câu, không chỉ báo bằng màu.

### Named Rules
**The Xám Trung Tính Rule.** Mọi màu nền quanh ảnh có ba kênh R, G, B bằng nhau. Nền ám màu làm người dùng chỉnh sai màu ảnh.

**The Bút Sáp Rule.** Màu vàng chỉ dành cho ba thứ: lựa chọn, việc chính lúc này, và dấu AI. Nếu một chỗ vàng không thuộc ba loại đó thì nó phải về xám hoặc trắng.

## Typography

**Display Font:** Archivo (dự phòng system-ui, sans-serif)
**Body Font:** Archivo (dự phòng system-ui, sans-serif)

**Character:** Một họ chữ không chân, rõ và hơi rộng, dùng cho mọi vai trò. Thứ bậc đến từ độ đậm và cỡ chữ. Phông chữ đơn cách của máy chỉ dùng cho lệnh để dán vào Terminal.

### Hierarchy
- **Headline** (700, 24px, 32px): tên app, tên màu phim đang dùng ở cửa sổ từ 1280px, và tiêu đề thông báo thay cho ảnh. Riêng tên app có khoảng chữ -0.025em.
- **Title** (700, 20px, 28px): tên app và tên màu phim ở cửa sổ dưới 1280px; tiêu đề hộp thoại.
- **Body large** (400, 16px, 24px): câu chính trong thông báo và hộp thoại, dòng "Đang đọc ảnh…".
- **Body** (400, 14px, 1.45): lời giải thích của AI, mô tả màu phim, câu báo.
- **Label** (600, 14px, 1.45): tên thanh, giá trị thanh, chữ trên nút.
- **Caption** (400, 12px, 16px): câu giúp dưới thanh, tên ảnh, tên màu phim, thông tin ảnh. Lên 600 khi đang được chọn hoặc khi là một lệnh.

### Named Rules
**The Số Đứng Yên Rule.** Số thay đổi liên tục dùng chữ số đều nhau (`tabular-nums`), dấu phẩy thập phân, dấu trừ thật (−) và dấu + khi thanh có hai chiều.

## Layout

Cửa sổ là lưới ba cột cao hết màn hình, không cuộn cả trang: dải ảnh, ảnh lớn, bảng thông số. Cửa sổ mở ra ở 1440×900 và nhỏ nhất là 960×640.

Thanh tiêu đề trong suốt, cao 34px, không có chữ: nền mỗi cột chạy tới đỉnh cửa sổ và ba nút của macOS nằm trên dải ảnh. Mỗi cột chừa 34px trên cùng để kéo cửa sổ.

- **Từ 1280px:** cột 232px, phần còn lại, 330px. Dải ảnh hai cột, lề ảnh và lề bảng 24px.
- **Dưới 1280px:** cột 132px, phần còn lại, 264px. Dải ảnh một cột, lề 16px.
- **Khay màu phim:** chỉ có ở mục Màu, rộng tối đa 1024px. Hàng trên là 6 nút chọn hãng (Fujifilm, Ricoh GR, Leica, Nikon, Sony, Canon); hàng dưới là ô `Không phim` kèm các màu của hãng đang mở (tối đa 10 ô), tỉ lệ 3:2, khe 8px. Cỡ ô tính cố định theo lưới 10 cột và không bao giờ hẹp hơn 74px để đổi hãng không làm giật chiều cao ảnh; thiếu chỗ thì hàng cuộn ngang và tự cuộn tới màu đang chọn.
- **Bảng thông số:** hàng mục ở trên cùng đứng yên, phần giữa cuộn riêng, các khối cách nhau 20px. Nhóm nút đáy đứng yên nên "Xuất ảnh" luôn thấy được. Thông báo nổi ở đáy vùng ảnh, không nằm trong bảng.

Khoảng cách trong một nhóm là 4 đến 12px, giữa các nhóm là 16 đến 24px. Tên file dài được cắt bằng dấu ba chấm hoặc xuống dòng, không đẩy nút ra ngoài.

### Named Rules
**The 960×640 Rule.** Mọi màn hình phải dùng được ở 960×640: ảnh, màu phim và nút việc chính đều thấy được mà không cuộn cả trang.

## Elevation & Depth

Hệ này phẳng. Chiều sâu đến từ độ sáng của xám: dải phim tối nhất, bảng và khay ở giữa, mặt bàn quanh ảnh sáng nhất; ô nhập liệu lõm xuống bằng màu tối hơn bảng. Hộp thoại nổi lên nhờ viền 1px và lớp phủ đen dải phim 70%, không có bóng. Chỉ thông báo nổi có bóng, vì nó nằm trên ảnh với màu bất kỳ.

### Shadow Vocabulary
- **Núm thanh kéo** (`box-shadow: 0 1px 3px rgb(0 0 0 / 0.5)`): tách núm tròn khỏi rãnh.
- **Thông báo nổi** (`0 4px 16px rgb(0 0 0 / 0.5)`): tách thông báo khỏi ảnh.

## Shapes

Điều khiển bo mềm: nút, ô chữ và ô lệnh 10px; hộp thoại và thông báo 12px; ô đánh dấu và nhãn "Ảnh gốc" 4px. Núm thanh kéo tròn 18px, rãnh cao 3px. Ảnh lớn, ảnh thu nhỏ và ảnh mẫu luôn góc vuông, không bo và không viền trang trí.

Nét bút sáp là hình SVG vẽ tay, đầu nét tròn, hơi lệch: vòng quanh ảnh dày 4px và chưa khép kín, vệt trên thanh dày 5px, vạch chéo dày 2.5px. Các hình nhỏ khác (dấu tích, mũi tên) cũng là SVG nét đầu tròn.

## Components

### Buttons
Nhỏ, mềm và không viền; độ nặng của nút nói việc nào là việc chính.
- **Shape:** bo mềm (10px), cao tối thiểu 32px, lề ngang 12px, chữ 600. Mặt nút là màu trong suốt (`FACE`, `WAX_FACE` trong `theme.rs`) nên nổi vừa đủ trên mọi nền xám.
- **Main:** nền vàng bút sáp, chữ mực trên sáp. Rê chuột sang vàng nhạt. Khi khoá: nền trắng 5%, chữ xám phụ.
- **AI:** nền vàng 17%, chữ vàng. Rê chuột thì đặc vàng. Khi khoá: nền trắng 5%, chữ xám phụ.
- **Plain:** nền trắng 11%, chữ trắng mực. Rê chuột thì nền trắng 18%. Khi khoá: nền trắng 5%, chữ về xám đường kẻ.
- **Focus:** chỉ hiện khi đi bằng bàn phím: một nét trắng mực 1px sát mép, không vòng dày, giống nhau ở nút, ô màu phim, thanh kéo và mục. Lệnh dạng chữ nằm trên nhiều nền nên tiêu điểm là đảo màu: nền trắng, chữ đen.
- **Focus ở ô nhập:** không có vòng ngoài; viền của chính ô đậm lên, từ xám đường kẻ sang trắng mực.
- **Lệnh dạng chữ:** việc phụ như "Hoàn tác đề xuất" hay "Thêm ảnh mẫu có màu bạn thích" là chữ gạch chân, vùng bấm cao tối thiểu 32px.

**The Một Việc Chính Rule.** Khi ảnh chưa chỉnh, "AI chỉnh ảnh" là nút đặc và "Xuất ảnh" là nút thường. Khi ảnh đã chỉnh, "Xuất ảnh" thành nút đặc và "AI chỉnh ảnh" lùi về nút vàng nhạt.

### Mục của bảng
Năm mục: Màu, Chi tiết, Vùng, Xoá vết, Cắt. Mỗi lúc chỉ hiện phần của một việc, nên mở app chỉ thấy những gì người mới cần trước.
- **Hình:** ô cao 52px, hình 18px trên chữ 12px. Mục đang mở có nền trắng 11% và chữ trắng mực, không dùng vàng: vàng dành cho việc chính, AI và lựa chọn trên ảnh.
- **Đã chỉnh:** chấm 6px cạnh hình; vàng khi có thanh AI đặt trong mục, xám khi chỉ có người dùng chỉnh.
- Mở app, đổi ảnh khi đang cắt, hoặc cắt xong thì ở mục Màu. Đổi mục khi đang cắt là nhận khung. AI chỉnh xong không tự nhảy mục, chỉ báo.
- Không có ảnh thì các mục khoá, và bảng có một câu chỉ cách bắt đầu.

### Thanh trên ảnh
Những gì dùng ở mọi mục: Giữ, Loại, So hai ảnh; vị trí ảnh; thu nhỏ, mức phóng, phóng to; Ảnh gốc, Hoàn tác, Làm lại. Cửa sổ hẹp thì So hai ảnh và Ảnh gốc chỉ còn hình. Nút chỉ có hình luôn có tên khi rê chuột. Thanh ẩn khi cắt và khi so hai ảnh.

### Hình trên nút
Vẽ trong `icons.rs` trên lưới 24, nét 1.8, đầu nét và màu theo chữ của nút. Không dùng ký tự hay emoji làm hình.

### Dải ảnh
Ảnh thu nhỏ nằm trọn trong ô vuông trên nền đen dải phim, tên ở dưới.
- **Đang mở:** vòng bút sáp tự vẽ quanh ảnh trong 0,55 giây; tên chuyển vàng, 600.
- **Chọn nhiều:** mỗi ảnh có ô đánh dấu 24px ở góc phải trên; đã chọn thì nền vàng với dấu tích tối, chưa chọn thì viền trắng. Vòng bút sáp vẫn chỉ ở ảnh đang mở. Hai lệnh ở đáy là "Áp kiểu này cho N ảnh" (nút thường) và "Xuất N ảnh" (nút chính).
- **Đang tải / lỗi:** ô xám hốc mờ tỏ nhẹ; ảnh hỏng ghi "Không đọc được".

- **Giữ và loại:** ảnh giữ có ngôi sao vàng trên nền đen ở góc dưới trái; ảnh loại mờ còn 35% và có gạch chéo đỏ nhạt, như gạch trên tờ in phim. Bộ lọc là ba ô cạnh nhau, có hình và số; dải hẹp chỉ còn hình. Khi đang xem ảnh đã loại, ngay dưới bộ lọc có nút xám "Bỏ N ảnh vào Thùng rác"; dải hẹp ghi "Dọn N ảnh".
- **Tìm ảnh nét nhất:** một nút xám dưới bộ lọc. Đang chạy thì thành số ảnh đã xem và "Thôi"; xong thì thành hai bộ lọc "Nên xem" và "Xem lại", dải hẹp chỉ còn "✓", "?" và số. Nhãn nằm ở góc dưới phải ảnh thu nhỏ trên nền đen; chỉ "Nét nhất" có màu vàng. Còn ảnh chưa xem thì thêm nút "Xem tiếp N ảnh". Có ảnh "Kém nét" hoặc "Có thể mờ" chưa đánh dấu thì có nút "Loại N ảnh kém nét và mờ"; dải hẹp ghi "Loại", cùng hàng với hai bộ lọc. Xong rồi thì cạnh tên thư mục có nút hình khung lấy nét để tìm lại (hoặc hỏi AI phần còn thiếu); dải hẹp bỏ hình thư mục để nhường chỗ.
- **AI xem độ nét:** tiến độ là thông báo nổi có thanh và "Dừng". Lý do của AI về ảnh đang mở là một nhãn nổi trên ảnh, cùng kiểu với nhãn "Ảnh gốc": tên nhãn, rồi câu của AI. Nhãn ẩn khi phóng to hoặc đang xem ảnh gốc.
- **Chọn nhiều ảnh:** bảng bên phải có một hàng số ảnh đã chọn với nút hình thùng rác ở cuối, rồi "Giữ", "Loại", "Bỏ dấu"; đánh dấu cả nhóm xong thì câu báo có "Hoàn tác".

- **Đầu và cuối dải:** trên là tên thư mục, bấm để mở thư mục khác. Dưới là "Chọn nhiều ảnh", rồi một hàng gồm phím tắt (⌘/), VI và EN.
- **Ngôn ngữ:** Màn hình chọn thư mục có hai ô này ở góc trên phải. "Theo máy" nằm trong menu.

### So hai ảnh
- Hai ảnh bằng nhau, chiếm cả chỗ của bảng và khay phim. Dưới mỗi ảnh là tên, thông tin chụp, rồi Giữ và Loại. Đáy cửa sổ có một câu chỉ cách dùng, "Thôi so" và nút đặc "Ảnh phải đẹp hơn".

### Khay màu phim
Mỗi màu phim được xem thử trên chính ảnh đang mở, không dùng ảnh minh hoạ.
- **Hàng hãng:** sáu nút cao 24px nằm ngay trên hàng ô màu. Hãng đang mở dùng nền trắng 11% (`FACE`) và chữ trắng mực 600; hãng chứa màu đang áp trên ảnh có thêm một chấm vàng 5px.
- **Đang chọn:** viền ngoài vàng 3px và tên màu vàng 600; tiêu đề trên bảng Màu ghi `"Hãng · Tên màu"`.
- **Rê chuột:** ảnh mẫu còn 85%. Ảnh mẫu dựng theo hãng đang mở; chưa có ảnh mẫu thì vẫn chọn được bằng tên.

### Thanh kéo
Một hàng gồm tên bên trái, giá trị bên phải, rãnh, rồi câu giúp. Vùng kéo cao 24px; bấm đúp để về mặc định. Khi khoá thì mờ còn 40%.
- **Hiện sẵn:** cường độ, sáng, ấm / lạnh. Sáu thanh còn lại nằm ở mục Chi tiết, dưới nút Màu như máy ảnh (chỉ với RAW) và nút Sửa ống kính. Nút bật thì vàng như một lựa chọn; ảnh không dùng được thì nút khoá, và câu ngay dưới nói vì sao.

**The Một Câu Giúp Rule.** Dưới mỗi thanh có đúng một câu ngắn nói kéo thì ảnh đổi ra sao, bằng lời của người mới, không dùng thuật ngữ.

### Vệt bút sáp trên thanh
Dấu riêng của app: cho thấy AI đã làm gì và làm từ đâu.
- **Hình:** vạch chéo ở vị trí cũ, vệt sáp từ đó tới vị trí AI kéo tới, núm chuyển vàng. Ngay sau câu giúp, cùng dòng, là "AI đã kéo từ …" màu vàng.
- **Chuyển động:** núm và vệt chạy tới chỗ mới trong 0,5 giây, chậm dần. Khi hệ thống bật giảm chuyển động thì hiện ngay kết quả.

**The Dấu AI Rule.** Vệt sáp chỉ ở thanh còn đúng giá trị AI đặt. Người dùng kéo thanh đi chỗ khác thì dấu AI trên thanh đó biến mất.

### Nhóm gập
Mỗi nhóm là một hàng cao 40 có mũi tên, tên, và bên phải là "đã chỉnh N" khi trong nhóm có gì khác mặc định. Các nhóm chỉ có ở mục Chi tiết, cách nhau bằng một đường kẻ 1px Raised. Người mới chỉ thấy tên nhóm; không nhóm nào tự mở.

### Đường cong và biểu đồ
Nền Well, bo 4px, lưới Raised. Đường của kênh nào mang màu kênh đó; điểm đang chọn màu Wax. Biểu đồ luôn đi kèm một câu nói thẳng điều cần biết, vì người mới chưa đọc được biểu đồ.

### Chế độ cắt
Là mục Cắt của bảng. Khung trắng 1px, lưới ba phần, bốn góc Wax dày 4px là chỗ nắm; phần sẽ bị cắt tối đi 72%. Hai lệnh cuối bảng: Bỏ và Xong.

### Tự chỉnh
- Đứng cạnh nút AI, kiểu nút thường: màu vàng chỉ dành cho AI, lựa chọn và việc chính. Kết quả hiện trên chính các thanh kéo.
- Ảnh đã cân, hoặc không có đường nào để làm thẳng theo, thì nói ra thay vì im lặng.

### Cách xuất
- Một dòng ngay trên nút xuất nói ảnh sẽ ra sao; bấm vào thì các lựa chọn mở ra tại chỗ. Cỡ gọi theo việc sẽ làm ("Đăng mạng"), câu dưới mới nói số điểm ảnh.
- Nút xuất ghi thêm việc đó khi không phải cỡ đầy đủ, để không ai vô ý xuất ảnh nhỏ.

### Vùng
- Nút thêm gọi tên việc ("Trời đậm hơn"), không dùng từ kỹ thuật. Dưới đó là danh sách vùng, câu chỉ cách kéo, ba thanh, rồi "Đảo vùng" và "Xoá vùng này".
- Trên ảnh, đường trắng mực có viền tối để thấy được trên mọi nền. Chấm vàng ở phía đổi nhiều nhất, chấm trắng ở phía kia. Hình chỉ hiện khi mục đang mở và ảnh vừa khung.
- "Chỉ đổi màu tôi chọn" đứng trên các thanh. Bấm nút thì hình vùng ẩn, con trỏ thành dấu cộng và câu chỉ cách bấm thay chỗ nút. Chọn xong hiện ô màu 20px, thanh "Lấy màu gần giống", "Chọn màu khác" và "Đổi mọi màu". Esc là thôi.

### Xoá vết
- Mở mục là vào việc: bấm vào ảnh để xoá, bấm vào vòng để lấy lại.
- Vết đã xoá có vòng xám, vòng theo con trỏ màu trắng mực cho biết cỡ. Vòng nào cũng có viền tối. Không dùng vàng, vì vòng không phải lựa chọn.
- Cỡ là ba nút Nhỏ, Vừa, Lớn, không phải thanh kéo.

### Lựa chọn cạnh nhau
Tỉ lệ khung và kênh màu: ô cao 30, không viền, nền như nút thường; ô đang chọn có nền vàng 17% và chữ Wax. Chấm 5px ở góc nghĩa là phần đó đã được chỉnh.

### Ảnh lớn
- **Vừa khung:** có lề mặt bàn quanh ảnh. Bấm đúp hoặc `Z` để phóng.
- **Phóng dần:** chụm hai ngón, lăn bánh xe, hoặc ⌘ và cuộn; ảnh to nhỏ tại chỗ con trỏ, từ vừa khung tới 400%. Nhãn luôn ghi đúng phần trăm. Cuộn hai ngón là dời ảnh. Thu hết cỡ là về vừa khung.
- **100%:** một điểm ảnh trên một điểm vật lý của màn hình. Ảnh lấp hết vùng giữa, có nhãn "100%", và "đang làm nét…" tới khi bản đủ điểm ảnh sẵn sàng; con trỏ hình bàn tay, kéo hoặc cuộn để đi và dừng ở mép ảnh.

### Phím tắt
Phím hiện ở ba chỗ, đều lấy từ một bảng trong `commands.rs`: thanh menu, lời nhắc khi rê chuột, và bảng phím tắt (⌘/). Trong bảng, mỗi phím nằm trong ô xám hốc bo 4px.

### Inputs / Fields
- **Ô "Bạn muốn ảnh trông thế nào?":** nền xám hốc, viền xám đường kẻ 1px, bo 6px, hai dòng. Khi đang gõ thì viền trắng. Chữ gợi ý dùng xám chữ phụ.
- **Ô lệnh:** nền xám hốc, phông đơn cách 12px, nút "Sao chép" đổi thành "Đã chép".

### Thông báo và hộp thoại
- **Thông báo thay cho ảnh:** tiêu đề, một câu, rồi nút để làm tiếp; canh trái trong khối rộng tối đa 448px giữa mặt bàn. Dùng cho lần đầu mở, thư mục trống và lỗi.
- **Thông báo nổi:** nền đen dải phim, viền 1px, bo 8px, rộng tối đa 560px, ở giữa đáy vùng ảnh. Mỗi loại có hình riêng: dấu tích, mũi tên xuống, tam giác. Lỗi thêm viền và chữ đỏ nhạt. Lệnh dạng chữ nằm bên phải; ở thông báo lỗi thì xuống hàng riêng, để câu nói cách làm không bị cắt. Ví dụ "Hiện trong Finder" hay "Thử lại".
  - Việc xong tự tắt sau 5 giây, trừ khi con trỏ đang ở trên. Lỗi ở lại tới khi được đóng hoặc xử lý xong.
  - Việc đang chạy có số ảnh, thanh trắng mực cao 4px và lệnh "Dừng". Không dùng vàng, vì nó không phải lựa chọn hay dấu AI.
- **Đang chờ:** chữ mờ tỏ nhẹ (1,4 giây một nhịp) với câu nói rõ đang làm gì.
- **Hộp thoại:** Tab chỉ đi trong hộp thoại, Esc để đóng. Chỉ có bốn: hỏi trước khi gửi ảnh cho AI chỉnh lần đầu, hỏi trước khi gửi phần cắt cho AI chấm nét lần đầu, hỏi trước khi bỏ ảnh vào Thùng rác, và bảng phím tắt. Nền xám bảng, viền 1px, bo 12px, nút chính ở bên phải.

## Do's and Don'ts

### Do:
- **Do** giữ mọi nền quanh ảnh là xám trung tính; vùng sát ảnh lớn luôn là #3a3a3a.
- **Do** chỉ dùng vàng #ffd21f cho lựa chọn, việc chính lúc này và dấu AI.
- **Do** đổi nút đặc theo trạng thái ảnh: chưa chỉnh thì "AI chỉnh ảnh", đã chỉnh thì "Xuất ảnh".
- **Do** cho thấy vị trí cũ bằng vệt sáp và ghi "AI đã kéo từ …" trên mỗi thanh AI đổi.
- **Do** viết đúng một câu giúp dưới mỗi thanh kéo.
- **Do** kèm chữ hoặc hình với màu: ô chọn có dấu tích, lỗi có câu giải thích, thanh AI có vệt và lời.
- **Do** kiểm tra ở cửa sổ 960×640 với tên file dài.
- **Do** lấy màu từ `crates/app/src/theme.rs`, và dùng lại nút trong `controls.rs`, nét sáp trong `wax.rs`, thông báo qua `tell` trong `notice_layer.rs`.

### Don't:
- **Don't** đặt nền ám màu hay chuyển màu quanh ảnh.
- **Don't** dùng vàng để trang trí, làm tiêu đề hay viền cho đẹp.
- **Don't** thêm màu nhấn thứ hai; đỏ #ff9a8a chỉ dành cho lỗi và gạch chéo trên ảnh bị loại.
- **Don't** dùng nét vẽ tay cho nút, viền ô hay biểu tượng; nét sáp chỉ khoanh ảnh đang mở và đánh dấu thanh AI kéo.
- **Don't** bo góc hay đổ bóng cho ảnh.
- **Don't** giữ dấu AI trên thanh mà người dùng đã tự kéo.
- **Don't** dùng logo của các hãng máy ảnh; tên hãng và tên màu phim chỉ để chỉ phong cách.
