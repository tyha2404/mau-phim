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
use mau_phim_core::{lang::tr, say};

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
        let choose: Action = ("choose-folder", tr("Chọn thư mục khác", "Choose another folder"), |this, cx| {
            this.choose_folder(cx)
        });
        if self.settings.folder.is_none() {
            return Some(Problem {
                title: tr("Mở một thư mục ảnh", "Open a photo folder").into(),
                body: tr(
                    "Chọn thư mục có ảnh CR2 hoặc JPEG từ máy ảnh. MauPhim không bao giờ sửa ảnh gốc của bạn.",
                    "Choose a folder with CR2 or JPEG photos from your camera. MauPhim never changes your originals.",
                )
                .into(),
                alert: false,
                actions: vec![("choose-folder", tr("Chọn thư mục ảnh", "Choose photo folder"), |this, cx| {
                    this.choose_folder(cx)
                })],
            });
        }
        if let Some(error) = &self.folder_error {
            return Some(Problem {
                title: tr("Không mở được thư mục", "The folder could not be opened").into(),
                body: error.to_string().into(),
                alert: true,
                actions: vec![("retry", tr("Thử lại", "Try again"), |this, cx| this.load_folder(cx)), choose],
            });
        }
        if self.all_photos.as_ref().is_some_and(Vec::is_empty) {
            return Some(Problem {
                title: tr("Chưa có ảnh nào", "No photos yet").into(),
                body: tr(
                    "Thư mục này chưa có ảnh CR2 hoặc JPEG. Chép ảnh từ thẻ nhớ vào đây, hoặc mở thư mục khác.",
                    "This folder has no CR2 or JPEG photos. Copy some from your memory card, or open another folder.",
                )
                .into(),
                alert: false,
                actions: vec![choose, ("search-again", tr("Tìm lại", "Look again"), |this, cx| this.load_folder(cx))],
            });
        }
        let error = self.photo_error.as_ref()?;
        Some(Problem {
            title: self.current.as_deref().map(crate::workspace::stem).unwrap_or_default().into(),
            body: error.to_string().into(),
            alert: true,
            actions: vec![("retry-photo", tr("Thử lại", "Try again"), |this, cx| this.retry_photo(cx))],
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
            if let Some(glimpse) = &self.glimpse {
                return area.child(self.render_glimpse(glimpse)).child(tag(tr("Đang đọc ảnh…", "Reading the photo…")));
            }
            return area.child(pulse(
                "reading",
                div().body_large().text_color(colour(QUIET)).child(tr("Đang đọc ảnh…", "Reading the photo…")),
            ));
        };
        let tagged = self.comparing || (self.wants_full() && self.zoom.full.is_none());
        let reason = (!tagged && !self.is_zoomed()).then(|| self.render_ai_reason()).flatten();
        area.child(self.render_picture(picture, cx)).children(reason).when(tagged, |this| {
            let percent = self.percent();
            let label = match (self.comparing, self.is_zoomed()) {
                (true, true) => say!("Ảnh gốc, {percent}%", "Original, {percent}%").to_string(),
                (true, false) => tr("Ảnh gốc", "Original").into(),
                // Mức phóng đã có trên thanh ở trên.
                _ => tr("Đang làm nét…", "Sharpening…").into(),
            };
            this.child(tag(label))
        })
    }
}

/// Nhãn nhỏ nổi trên ảnh.
fn tag(label: impl Into<SharedString>) -> impl IntoElement {
    div().absolute().top_6().left_0().right_0().flex().justify_center().child(
        div()
            .rounded(px(4.))
            .bg(colour(FILM))
            .px_3()
            .py_1()
            .caption()
            .font_weight(FontWeight::SEMIBOLD)
            .child(label.into()),
    )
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
