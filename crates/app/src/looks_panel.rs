//! Nhóm "Kiểu của tôi": lưu một cách chỉnh, đặt tên, và dùng lại cho ảnh khác.

use std::path::{Path, PathBuf};

use gpui_kit::{
    AnyElement, Context, Entity, EntityInputHandler as _, Focusable as _, FontWeight, Role, SharedString, Window,
    base::TestSupportExt as _,
    component::input::{Input, InputEvent, InputState},
    div,
    prelude::*,
    px,
};
use mau_phim_core::{
    Error,
    lang::{Both, Say, both, tr},
    looks::{self, Look},
    say,
};

use crate::{
    controls::{Look as Style, button, link},
    notices::{Act, Kind, Notice},
    params::is_edited,
    sliders::{Fold, fold},
    theme::*,
    workspace::Workspace,
};

/// Ô đặt tên đang mở để làm gì.
#[derive(Clone, PartialEq)]
enum Naming {
    New,
    Rename(String),
}

pub struct Looks {
    folder: Option<PathBuf>,
    list: Vec<Look>,
    name: Entity<InputState>,
    naming: Option<Naming>,
    trouble: Option<Both>,
    /// Kiểu đang mở các lệnh sửa.
    managed: Option<String>,
}

impl Looks {
    pub fn new(folder: Option<PathBuf>, window: &mut Window, cx: &mut Context<Workspace>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx));
        cx.subscribe_in(&name, window, |this, _, event: &InputEvent, window, cx| match event {
            InputEvent::PressEnter { .. } => {
                let composing = this.looks.name.update(cx, |name, cx| name.marked_text_range(window, cx).is_some());
                if !composing {
                    this.keep_name(window, cx);
                }
            }
            InputEvent::Change => {
                this.looks.trouble = None;
                cx.notify();
            }
            InputEvent::Focus | InputEvent::Blur => cx.notify(),
        })
        .detach();
        let list = folder.as_deref().map(looks::list).unwrap_or_default();
        Self { folder, list, name, naming: None, trouble: None, managed: None }
    }

    pub fn is_typing(&self, window: &Window, cx: &gpui_kit::App) -> bool {
        self.naming.is_some() && self.name.focus_handle(cx).is_focused(window)
    }

    fn reload(&mut self) {
        self.list = self.folder.as_deref().map(looks::list).unwrap_or_default();
    }
}

fn why(error: &Error) -> Both {
    match error {
        Error::NewerVersion => both(
            "Kiểu này được lưu bằng bản Màu Phim mới hơn. Cập nhật app rồi thử lại.",
            "This look was saved by a newer Màu Phim. Update the app and try again.",
        ),
        Error::Unreadable(_) => both(
            "File này không phải kiểu chỉnh của Màu Phim, hoặc đã hỏng. Chọn file có đuôi .mauphim.",
            "This is not a Màu Phim look, or the file is damaged. Pick a file ending in .mauphim.",
        ),
        Error::NotFound(_) => both("File không còn ở đó. Chọn lại.", "The file is gone. Pick it again."),
        Error::ReadOnly(_) => both(
            "Nơi này không cho ghi. Chọn chỗ khác rồi thử lại.",
            "This place is read-only. Pick another and retry.",
        ),
        Error::DiskFull(_) => {
            both("Ổ đĩa đã đầy. Xoá bớt rồi thử lại.", "The disk is full. Free some space and retry.")
        }
        Error::Other(_) => both("Thử lại một lần nữa.", "Please try again."),
    }
}

impl Workspace {
    fn looks_failed(&mut self, what: Both, error: Error, cx: &mut Context<Self>) {
        eprintln!("mau-phim: looks: {error}");
        let why = why(&error);
        let text = Say { vi: format!("{} {}", what.vi, why.vi), en: format!("{} {}", what.en, why.en) };
        self.say("look", Kind::Error, text, cx);
    }

    fn start_naming(&mut self, naming: Naming, window: &mut Window, cx: &mut Context<Self>) {
        let Some(folder) = &self.looks.folder else { return };
        let name = match &naming {
            Naming::New => looks::free_name(folder, tr("Kiểu của tôi", "My look")),
            Naming::Rename(name) => name.clone(),
        };
        self.looks.name.update(cx, |input, cx| {
            input.set_value(name, window, cx);
            input.focus(window, cx);
        });
        self.looks.naming = Some(naming);
        self.looks.trouble = None;
        cx.notify();
        // Tên gợi ý được chọn sẵn, gõ là thay.
        window.dispatch_action(Box::new(gpui_kit::component::input::SelectAll), cx);
    }

    fn stop_naming(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.looks.naming = None;
        self.looks.trouble = None;
        self.focus_photo(window, cx);
        cx.notify();
    }

    /// Nhận tên trong ô: lưu kiểu mới, hoặc đổi tên.
    fn keep_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(naming), Some(folder)) = (self.looks.naming.clone(), self.looks.folder.clone()) else { return };
        let typed = self.looks.name.read(cx).value().to_string();
        let old = match &naming {
            Naming::New => None,
            Naming::Rename(old) => self.looks.list.iter().find(|look| look.name == *old).cloned(),
        };
        let params = old.as_ref().map_or_else(|| self.params(), |old| old.params.clone());
        let Some(look) = Look::new(&typed, &params) else {
            self.looks.trouble = Some(both("Gõ một cái tên trước đã.", "Type a name first."));
            return cx.notify();
        };
        let same = old.as_ref().is_some_and(|old| old.name.to_lowercase() == look.name.to_lowercase());
        if !same && looks::exists(&folder, &look.name) {
            self.looks.trouble = Some(both(
                "Đã có kiểu tên này. Chọn tên khác.",
                "There is already a look with this name. Pick another.",
            ));
            return cx.notify();
        }
        let done = match &old {
            Some(old) => looks::rename(&folder, old, &look.name),
            None => looks::save(&folder, &look),
        };
        if let Err(error) = done {
            return self.looks_failed(both("Chưa lưu được kiểu.", "The look was not saved."), error, cx);
        }
        self.looks.reload();
        let name = look.name;
        if old.is_some() {
            self.looks.managed = Some(name);
        } else {
            let text = say!(
                "Đã lưu kiểu “{name}”. Mở ảnh khác rồi bấm vào tên kiểu để dùng.",
                "Saved the look “{name}”. Open another photo and click its name to use it."
            );
            self.say("look", Kind::Done, text, cx);
        }
        self.stop_naming(window, cx);
    }

    fn find_look(&self, name: &str) -> Option<Look> {
        self.looks.list.iter().find(|look| look.name == name).cloned()
    }

    /// Dùng cho các ảnh đã chọn, hoặc ảnh đang mở.
    fn use_look(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(look) = self.find_look(name).filter(|_| self.is_open()) else { return };
        let paths = self.picked_paths();
        if paths.is_empty() {
            return self.change(self.params().with_look(&look.params), cx);
        }
        self.apply(paths, look.params, cx);
    }

    fn overwrite_look(&mut self, name: &str, cx: &mut Context<Self>) {
        let (Some(folder), Some(old)) = (self.looks.folder.clone(), self.find_look(name)) else { return };
        let Some(next) = Look::new(name, &self.params()) else { return };
        if let Err(error) = looks::save(&folder, &next) {
            return self.looks_failed(both("Chưa ghi đè được kiểu.", "The look was not replaced."), error, cx);
        }
        self.looks.reload();
        let text = say!("Đã thay kiểu “{name}” bằng ảnh đang mở.", "Replaced the look “{name}” with the open photo.");
        self.tell(Notice::new("look", Kind::Done, text).act(Act::RestoreLook(old)), cx);
    }

    fn remove_look(&mut self, name: &str, cx: &mut Context<Self>) {
        let (Some(folder), Some(old)) = (self.looks.folder.clone(), self.find_look(name)) else { return };
        if let Err(error) = looks::remove(&folder, name) {
            self.looks.reload();
            return self.looks_failed(both("Chưa xoá được kiểu.", "The look was not deleted."), error, cx);
        }
        self.looks.managed = None;
        self.looks.reload();
        let text = say!(
            "Đã xoá kiểu “{name}”. Ảnh đã chỉnh bằng kiểu này không đổi.",
            "Deleted the look “{name}”. Photos edited with it stay the same."
        );
        self.tell(Notice::new("look", Kind::Done, text).act(Act::RestoreLook(old)), cx);
    }

    pub fn restore_look(&mut self, look: Look, cx: &mut Context<Self>) {
        let Some(folder) = self.looks.folder.clone() else { return };
        if let Err(error) = looks::save(&folder, &look) {
            return self.looks_failed(both("Chưa lấy lại được kiểu.", "The look was not restored."), error, cx);
        }
        self.looks.reload();
        let name = look.name;
        self.say("look", Kind::Done, say!("Đã lấy lại kiểu “{name}”.", "Restored the look “{name}”."), cx);
    }

    fn send_look(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(look) = self.find_look(name) else { return };
        let folder = self.settings.folder.clone().or_else(std::env::home_dir).unwrap_or_default();
        let suggested = looks::file_for(Path::new(""), &look.name);
        let answer = cx.prompt_for_new_path(&folder, suggested.to_str());
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(file))) = answer.await else { return };
            this.update(cx, |this, cx| match looks::write(&file, &look) {
                Ok(()) => {
                    let name = &look.name;
                    let text = say!("Đã xuất kiểu “{name}” ra file.", "Saved the look “{name}” to a file.");
                    this.tell(Notice::new("look", Kind::Done, text).act(Act::Reveal(file)), cx);
                }
                Err(error) => {
                    this.looks_failed(both("Chưa xuất được kiểu.", "The look was not saved to a file."), error, cx)
                }
            })
            .ok();
        })
        .detach();
    }

    fn bring_look(&mut self, cx: &mut Context<Self>) {
        self.ask_path(tr("Nhập kiểu này", "Import this look"), false, cx, |this, file, cx| {
            let Some(folder) = this.looks.folder.clone() else { return };
            let brought = looks::read(&file).and_then(|look| {
                // Trùng tên thì thêm số, không đè lên kiểu đang có.
                let name = looks::free_name(&folder, &look.name);
                let look = Look::new(&name, &look.params).ok_or(Error::Other("no name".into()))?;
                looks::save(&folder, &look).map(|()| look.name)
            });
            match brought {
                Ok(name) => {
                    this.looks.reload();
                    this.say("look", Kind::Done, say!("Đã nhập kiểu “{name}”.", "Imported the look “{name}”."), cx);
                }
                Err(error) => this.looks_failed(both("Chưa nhập được kiểu.", "The look was not imported."), error, cx),
            }
        });
    }

    fn render_naming(&self, cx: &mut Context<Self>) -> AnyElement {
        let side = |child: AnyElement| div().flex_1().min_w_0().flex().flex_col().child(child);
        let cancel = button(
            "cancel-name",
            tr("Bỏ", "Cancel"),
            Style::Plain,
            false,
            None,
            cx.listener(|this, _, window, cx| this.stop_naming(window, cx)),
        );
        let keep = button(
            "keep-name",
            tr("Lưu", "Save"),
            Style::Main,
            false,
            None,
            cx.listener(|this, _, window, cx| this.keep_name(window, cx)),
        );
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(tr("Tên của kiểu", "Name of the look")))
            .child(
                div()
                    .id("look-name")
                    .test_support()
                    .w_full()
                    .rounded(px(6.))
                    .bg(colour(WELL))
                    .child(Input::new(&self.looks.name).aria_label(tr("Tên của kiểu", "Name of the look"))),
            )
            .children(self.looks.trouble.map(|text| {
                let text = text.text();
                div()
                    .id("name-trouble")
                    .test_support()
                    .role(Role::Alert)
                    .aria_label(text)
                    .caption()
                    .text_color(colour(ALARM))
                    .child(text)
            }))
            .child(div().flex().gap_2().child(side(cancel.into_any_element())).child(side(keep.into_any_element())))
            .into_any_element()
    }

    fn render_look(&self, i: usize, look: &Look, cx: &mut Context<Self>) -> AnyElement {
        let open = self.looks.managed.as_deref() == Some(look.name.as_str());
        let used = self.is_open() && self.params() == self.params().with_look(&look.params);
        let id = |what: &str| SharedString::from(format!("{what}-{i}"));
        let name = look.name.clone();
        let choose = cx.listener({
            let name = name.clone();
            move |this, _, _, cx| this.use_look(&name, cx)
        });
        let manage = cx.listener({
            let name = name.clone();
            move |this, _, _, cx| {
                this.looks.managed = if open { None } else { Some(name.clone()) };
                cx.notify();
            }
        });
        let row = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .id(id("look"))
                    .test_support()
                    .key_context("Button")
                    .role(Role::Button)
                    .aria_label(name.clone())
                    .aria_description(tr("Dùng kiểu này cho ảnh", "Use this look on the photo"))
                    .focusable()
                    .tab_index(0)
                    .focus_visible(|s| ring(s, PANEL))
                    .flex_1()
                    .min_w_0()
                    .min_h(px(36.))
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(colour(if used { WAX } else { LINE }))
                    .text_color(colour(if used { WAX } else { INK }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .hover(|s| s.bg(colour(RAISED)))
                    .child(div().min_w_0().truncate().child(name.clone()))
                    .on_click(choose),
            )
            .child(div().flex_shrink_0().child(link(
                id("manage"),
                if open { tr("Xong", "Done") } else { tr("Sửa", "Edit") },
                manage,
            )));
        let act = |what: &str, label: &'static str, run: fn(&mut Self, &str, &mut Window, &mut Context<Self>)| {
            let name = name.clone();
            link(id(what), label, cx.listener(move |this, _, window, cx| run(this, &name, window, cx)))
                .into_any_element()
        };
        let tools = open.then(|| {
            div().flex().flex_wrap().gap_x_4().children([
                act("rename", tr("Đổi tên", "Rename"), |this, name, window, cx| {
                    this.start_naming(Naming::Rename(name.into()), window, cx)
                }),
                act("overwrite", tr("Thay bằng ảnh đang mở", "Replace with this photo"), |this, name, _, cx| {
                    if this.is_open() {
                        this.overwrite_look(name, cx)
                    }
                }),
                act("send", tr("Xuất ra file", "Save to a file"), |this, name, _, cx| this.send_look(name, cx)),
                act("remove", tr("Xoá", "Delete"), |this, name, _, cx| this.remove_look(name, cx)),
            ])
        });
        let renaming = self.looks.naming == Some(Naming::Rename(look.name.clone()));
        div()
            .flex()
            .flex_col()
            .child(if renaming { self.render_naming(cx) } else { row.into_any_element() })
            .children(tools.filter(|_| !renaming))
            .into_any_element()
    }

    pub fn render_looks(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let open = self.is_unfolded(Fold::Looks);
        let count = self.looks.list.len();
        let note = (count > 0).then(|| (say!("{count} kiểu", "{count} saved").to_string(), QUIET));
        let flip = cx.listener(|this, _, _, cx| this.flip_fold(Fold::Looks, cx));
        let mut parts: Vec<AnyElement> = Vec::new();
        if open {
            if count == 0 {
                let empty = tr(
                    "Chưa có kiểu nào. Chỉnh một ảnh cho ưng ý rồi lưu lại, để lần sau bấm một cái là xong.",
                    "No looks yet. Edit a photo until you like it, then save it to reuse with one click.",
                );
                parts.push(div().text_color(colour(QUIET)).child(empty).into_any_element());
            } else {
                let rows: Vec<_> =
                    self.looks.list.iter().enumerate().map(|(i, look)| self.render_look(i, look, cx)).collect();
                parts.push(div().flex().flex_col().gap_2().children(rows).into_any_element());
            }
            if self.looks.naming == Some(Naming::New) {
                parts.push(self.render_naming(cx));
            } else {
                let save = button(
                    "save-look",
                    tr("Lưu kiểu của ảnh này", "Save this photo's look"),
                    Style::Plain,
                    !self.is_open() || !is_edited(&self.params()) || self.looks.folder.is_none(),
                    None,
                    cx.listener(|this, _, window, cx| this.start_naming(Naming::New, window, cx)),
                );
                let bring = tr("Nhập kiểu từ file", "Import a look from a file");
                parts.push(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(save)
                        .child(link("bring-look", bring, cx.listener(|this, _, _, cx| this.bring_look(cx))))
                        .into_any_element(),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(fold("group-looks", tr("Kiểu của tôi", "My looks"), open, note, flip))
            .children(parts)
    }
}
