//! Ảnh lớn ở giữa, hoặc lời nhắn thay cho nó.

use std::sync::Arc;

use gpui_kit::{Context, FontWeight, IntoElement, RenderImage, Role, SharedString, div, prelude::*, px};
use image::{Frame, RgbImage, RgbaImage};

use crate::{
    controls::{Look, button},
    theme::*,
    wax::pulse,
    workspace::Workspace,
};

/// GPUI nhận điểm ảnh theo thứ tự xanh dương, xanh lá, đỏ.
pub fn to_render(rgb: RgbImage) -> Arc<RenderImage> {
    let (width, height) = rgb.dimensions();
    let bgra = rgb.as_raw().as_chunks::<3>().0.iter().flat_map(|p| [p[2], p[1], p[0], 255]).collect();
    let image = RgbaImage::from_raw(width, height, bgra).expect("đủ điểm ảnh");
    Arc::new(RenderImage::new(vec![Frame::new(image)]))
}

type Action = (&'static str, &'static str, fn(&mut Workspace, &mut Context<Workspace>));

/// Lời nhắn thay cho ảnh; nút đầu tiên là việc nên làm.
pub struct Problem {
    pub title: SharedString,
    pub body: SharedString,
    pub alert: bool,
    pub actions: Vec<Action>,
}

impl Workspace {
    pub fn trouble(&self) -> Option<Problem> {
        let choose: Action = ("choose-folder", "Chọn thư mục khác", |this, cx| this.choose_folder(cx));
        if self.settings.folder.is_none() {
            return Some(Problem {
                title: "Mở một thư mục ảnh".into(),
                body: "Chọn thư mục có ảnh CR2 hoặc JPEG từ máy ảnh. Màu Phim không bao giờ sửa ảnh gốc của bạn."
                    .into(),
                alert: false,
                actions: vec![("choose-folder", "Chọn thư mục ảnh", |this, cx| this.choose_folder(cx))],
            });
        }
        if let Some(error) = &self.folder_error {
            return Some(Problem {
                title: "Không mở được thư mục".into(),
                body: error.clone(),
                alert: true,
                actions: vec![("retry", "Thử lại", |this, cx| this.load_folder(cx)), choose],
            });
        }
        if self.photos.as_ref().is_some_and(Vec::is_empty) {
            return Some(Problem {
                title: "Chưa có ảnh nào".into(),
                body: "Thư mục này chưa có ảnh CR2 hoặc JPEG. Chép ảnh từ thẻ nhớ vào đây, hoặc mở thư mục khác."
                    .into(),
                alert: false,
                actions: vec![choose, ("search-again", "Tìm lại", |this, cx| this.load_folder(cx))],
            });
        }
        let error = self.photo_error.as_ref()?;
        Some(Problem {
            title: self.current.as_deref().map(crate::workspace::stem).unwrap_or_default().into(),
            body: error.clone(),
            alert: true,
            actions: vec![("retry-photo", "Thử lại", |this, cx| this.retry_photo(cx))],
        })
    }

    pub fn render_photo(&self, margin: f32, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        // Lúc phóng thì dùng hết khung, không chừa lề.
        let margin = if self.is_zoomed() { 0. } else { margin };
        let area = div().relative().flex_1().min_h_0().w_full().p(px(margin)).flex().items_center().justify_center();
        if let Some(problem) = self.trouble() {
            return area.child(render_problem(problem, cx));
        }
        let Some(picture) = self.picture() else {
            return area.child(pulse("reading", div().body_large().text_color(colour(QUIET)).child("Đang đọc ảnh…")));
        };
        area.child(self.render_picture(picture, cx)).when(self.comparing || self.is_zoomed(), |this| {
            let label = match (self.comparing, self.is_zoomed()) {
                (true, true) => "Ảnh gốc, 100%",
                (true, false) => "Ảnh gốc",
                _ if self.zoom.full.is_none() => "100%, đang làm nét…",
                _ => "100%",
            };
            this.child(
                div().absolute().top_6().left_0().right_0().flex().justify_center().child(
                    div()
                        .rounded(px(4.))
                        .bg(colour(FILM))
                        .px_3()
                        .py_1()
                        .caption()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(label),
                ),
            )
        })
    }
}

fn render_problem(problem: Problem, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    let buttons: Vec<_> = problem
        .actions
        .into_iter()
        .enumerate()
        .map(|(at, (id, label, run))| {
            let look = if at == 0 { Look::Main } else { Look::Plain };
            button(id, label, look, false, None, cx.listener(move |this, _, _, cx| run(this, cx)))
        })
        .collect();
    div()
        .id("problem")
        .role(if problem.alert { Role::Alert } else { Role::Group })
        .aria_label(problem.title.clone())
        .w_full()
        .max_w(px(448.))
        .p_8()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().headline(true).child(problem.title))
        .child(div().body_large().text_color(colour(QUIET)).child(problem.body))
        .child(div().mt_3().flex().flex_wrap().gap_3().children(buttons))
}
