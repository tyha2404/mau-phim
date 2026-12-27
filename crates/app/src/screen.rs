//! GPUI không nói với macOS màu của cửa sổ thuộc hệ nào, nên màn hình màu rộng hiện ảnh rực hơn thật.
//! Ở đây gắn sRGB cho lớp vẽ, đúng với ảnh xuất ra.

use gpui_kit::Window;

pub fn use_srgb(window: &Window) {
    if !tag(window) {
        eprintln!("mau-phim: could not set the window colour space");
    }
}

#[cfg(target_os = "macos")]
fn tag(window: &Window) -> bool {
    use objc2::rc::Retained;
    use objc2_app_kit::NSView;
    use objc2_core_graphics::{CGColorSpace, kCGColorSpaceSRGB};
    use objc2_quartz_core::{CALayer, CAMetalLayer};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    fn metal(layer: Retained<CALayer>) -> Option<Retained<CAMetalLayer>> {
        let below = unsafe { layer.sublayers() };
        layer.downcast::<CAMetalLayer>().ok().or_else(|| below?.iter().find_map(metal))
    }

    let Ok(handle) = HasWindowHandle::window_handle(window) else { return false };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else { return false };
    // SAFETY: con trỏ là NSView của cửa sổ đang mở, và hàm này chạy ở luồng giao diện.
    let view: &NSView = unsafe { handle.ns_view.cast().as_ref() };
    let Some(layer) = view.layer().and_then(metal) else { return false };
    let srgb = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }));
    layer.setColorspace(srgb.as_deref());
    srgb.is_some()
}

#[cfg(not(target_os = "macos"))]
fn tag(_: &Window) -> bool {
    true
}

/// Thanh tiêu đề tối như phần còn lại, dù máy đang dùng giao diện sáng.
#[cfg(target_os = "macos")]
pub fn use_dark_frame() {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSAppearance, NSAppearanceNameDarkAqua, NSApplication};

    let Some(main) = MainThreadMarker::new() else { return };
    let dark = NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua });
    NSApplication::sharedApplication(main).setAppearance(dark.as_deref());
}

#[cfg(not(target_os = "macos"))]
pub fn use_dark_frame() {}
