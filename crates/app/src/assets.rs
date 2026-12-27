//! Phông chữ đi kèm app, nên máy nào cũng hiện giống nhau.

use std::borrow::Cow;

use gpui_kit::App;

pub fn load_fonts(cx: &App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/Archivo-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/Archivo-SemiBold.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/Archivo-Bold.ttf")),
    ];
    // Thiếu phông thì macOS dùng phông hệ thống; app vẫn chạy.
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("mau-phim: fonts: {error}");
    }
}
