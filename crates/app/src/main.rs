#[cfg(test)]
mod adjust_ui_tests;
mod ai_marks;
mod ai_panel;
#[cfg(test)]
mod ai_ui_tests;
#[cfg(test)]
mod areas_ui_tests;
mod areas_view;
mod assets;
mod auto_fix;
#[cfg(test)]
mod auto_ui_tests;
mod batch;
#[cfg(test)]
mod batch_ui_tests;
#[cfg(test)]
mod best_ui_tests;
mod best_view;
mod bin_view;
#[cfg(test)]
mod choose_ui_tests;
#[cfg(test)]
mod colour_ui_tests;
#[cfg(test)]
mod colours_ui_tests;
mod colours_view;
mod commands;
mod controls;
#[cfg(test)]
mod crop_ui_tests;
mod crop_view;
#[cfg(test)]
mod cull_ui_tests;
mod curve_view;
mod export;
#[cfg(test)]
mod export_ui_tests;
#[cfg(test)]
mod film_ui_tests;
mod films;
#[cfg(test)]
mod heal_ui_tests;
mod heal_view;
mod history;
mod icons;
#[cfg(test)]
mod keys_ui_tests;
#[cfg(test)]
mod language_ui_tests;
mod language_view;
#[cfg(test)]
mod layout_ui_tests;
#[cfg(test)]
mod lens_ui_tests;
mod lens_view;
mod light;
mod looks_panel;
#[cfg(test)]
mod looks_ui_tests;
#[cfg(test)]
#[path = "../../core/tests/common/m3.rs"]
mod m3;
mod marks_bar;
mod notice_layer;
mod notices;
#[cfg(test)]
mod notices_ui_tests;
mod params;
mod photo_view;
mod render_queue;
mod saver;
mod screen;
mod settings;
mod shortcuts;
mod shot;
mod sliders;
#[cfg(test)]
mod states_ui_tests;
mod strip;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod texts;
mod theme;
mod tools;
mod versus;
mod wax;
mod workspace;
mod zoom;
#[cfg(test)]
mod zoom_ui_tests;

use gpui_kit::{
    App, AppContext as _, Bounds, Pixels, TitlebarOptions, WindowBounds, WindowOptions, component::TitleBar, px, size,
};
use mau_phim_core::lang::{self, Lang};
use mau_phim_service::Service;

use crate::workspace::Workspace;

/// Phần chung cho app thật và cửa sổ test.
fn start(cx: &mut App) {
    gpui_kit::init(cx);
    assets::load_fonts(cx);
    theme::apply(cx);
    commands::bind(cx);
}

fn window_options(bounds: Bounds<Pixels>) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(960.), px(640.))),
        // Tên này cho menu Cửa sổ và Mission Control; trên thanh thì không hiện.
        titlebar: Some(TitlebarOptions { title: Some("Màu Phim".into()), ..TitleBar::title_bar_options() }),
        ..TitleBar::window_options()
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        start(cx);
        lang::set_system(Lang::of_locale(sys_locale::get_locale().as_deref()));
        screen::use_dark_frame();
        let bounds = Bounds::centered(None, size(px(1440.), px(900.)), cx);
        let options = window_options(bounds);
        let opened = gpui_kit::open_window(options, cx, |window, cx| {
            screen::use_srgb(window);
            cx.new(|cx| Workspace::new(Service::default(), settings::default_file(), window, cx))
        });
        if let Err(error) = &opened {
            eprintln!("mau-phim: window: {error}");
            cx.quit();
        }
        if let Ok((window, _)) = opened {
            cx.on_system_notification_response(move |_, cx| {
                cx.activate(true);
                window.update(cx, |_, window, _| window.activate_window()).ok();
            });
        }
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
    });
}
