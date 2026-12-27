//! Mọi việc người dùng làm được, một chỗ duy nhất: phím, menu, chú thích nút và bảng phím tắt đều đọc từ đây.

use std::rc::Rc;

use gpui_kit::{Action, App, KeyBinding, KeyBindingContextPredicate, Menu, MenuItem, NoAction, SharedString};

use crate::films;

gpui_kit::actions!(
    mau_phim,
    [
        PreviousPhoto,
        NextPhoto,
        PhotoAbove,
        PhotoBelow,
        ToggleZoom,
        Darker,
        Brighter,
        Cooler,
        Warmer,
        AskAi,
        Undo,
        Redo,
        Reset,
        CopyLook,
        PasteLook,
        TogglePick,
        PickAll,
        StopPicking,
        Export,
        OpenFolder,
        ShowShortcuts,
        CloseDialog,
        SliderDown,
        SliderUp,
        HideApp,
        Minimize,
        Quit,
    ]
);

/// Chọn màu phim theo thứ tự trong khay; 0 là không phim.
#[derive(Clone, PartialEq, Debug, Default, Action)]
#[action(namespace = mau_phim, no_json)]
pub struct PickFilm(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Photos,
    Edit,
    Ai,
    App,
}

impl Group {
    #[cfg(test)]
    pub const ALL: [Group; 4] = [Self::Photos, Self::Edit, Self::Ai, Self::App];

    pub fn name(self) -> &'static str {
        match self {
            Self::Photos => "Ảnh",
            Self::Edit => "Chỉnh màu",
            Self::Ai => "AI và xuất ảnh",
            Self::App => "Ứng dụng",
        }
    }
}

/// Nơi phím có tác dụng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Cả cửa sổ, trừ khi có hộp thoại.
    Workspace,
    /// Như trên, nhưng không khi đang gõ chữ.
    Photo,
    /// Luôn luôn.
    Everywhere,
}

impl Scope {
    fn context(self) -> Option<&'static str> {
        match self {
            Self::Workspace => Some("Workspace"),
            Self::Photo => Some("Photo"),
            Self::Everywhere => None,
        }
    }
}

pub struct Command {
    pub name: &'static str,
    pub group: Group,
    pub scope: Scope,
    /// Phím như người dùng đọc.
    pub shown: &'static str,
    pub keys: Vec<(&'static str, Box<dyn Action>)>,
}

pub fn all() -> Vec<Command> {
    use {Group::*, Scope::*};
    let one = |name, group, scope, shown, key, action: Box<dyn Action>| Command {
        name,
        group,
        scope,
        shown,
        keys: vec![(key, action)],
    };
    let two =
        |name, group, scope, shown, first, second| Command { name, group, scope, shown, keys: vec![first, second] };
    const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
    let films = DIGITS.iter().enumerate().map(|(n, key)| (*key, Box::new(PickFilm(n)) as Box<dyn Action>)).collect();
    vec![
        two(
            "Ảnh trước, ảnh sau",
            Photos,
            Photo,
            "← →",
            ("left", Box::new(PreviousPhoto)),
            ("right", Box::new(NextPhoto)),
        ),
        two(
            "Ảnh hàng trên, ảnh hàng dưới",
            Photos,
            Photo,
            "↑ ↓",
            ("up", Box::new(PhotoAbove)),
            ("down", Box::new(PhotoBelow)),
        ),
        one("Phóng to 100%, về vừa khung", Photos, Photo, "Z", "z", Box::new(ToggleZoom)),
        one("Chọn hoặc bỏ chọn ảnh đang mở", Photos, Photo, "dấu cách", "space", Box::new(TogglePick)),
        one("Chọn tất cả ảnh", Photos, Photo, "⌘A", "cmd-a", Box::new(PickAll)),
        one("Thôi chọn", Photos, Photo, "Esc", "escape", Box::new(StopPicking)),
        Command {
            name: "Chọn màu phim; 0 là không phim", group: Edit, scope: Photo, shown: "1 … 9, 0", keys: films
        },
        two("Tối đi, sáng lên", Edit, Photo, "[ ]", ("[", Box::new(Darker)), ("]", Box::new(Brighter))),
        two("Lạnh hơn, ấm hơn", Edit, Photo, "; '", (";", Box::new(Cooler)), ("'", Box::new(Warmer))),
        // Cần biết lúc thả phím, nên `workspace` tự nghe phím này.
        Command { name: "Giữ để xem ảnh gốc", group: Edit, scope: Photo, shown: "\\", keys: Vec::new() },
        one("Hoàn tác", Edit, Photo, "⌘Z", "cmd-z", Box::new(Undo)),
        one("Làm lại", Edit, Photo, "⇧⌘Z", "cmd-shift-z", Box::new(Redo)),
        one("Đặt lại ảnh", Edit, Photo, "⌘⌫", "cmd-backspace", Box::new(Reset)),
        one("Chép kiểu chỉnh", Edit, Photo, "⌘C", "cmd-c", Box::new(CopyLook)),
        one("Dán kiểu chỉnh", Edit, Photo, "⌘V", "cmd-v", Box::new(PasteLook)),
        one("AI chỉnh ảnh", Ai, Workspace, "⌘↩", "cmd-enter", Box::new(AskAi)),
        one("Xuất ảnh", Ai, Workspace, "⌘E", "cmd-e", Box::new(Export)),
        one("Mở thư mục ảnh", Group::App, Workspace, "⌘O", "cmd-o", Box::new(OpenFolder)),
        one("Bảng phím tắt", Group::App, Workspace, "⌘/", "cmd-/", Box::new(ShowShortcuts)),
        one("Ẩn Màu Phim", Group::App, Everywhere, "⌘H", "cmd-h", Box::new(HideApp)),
        one("Thu nhỏ cửa sổ", Group::App, Everywhere, "⌘M", "cmd-m", Box::new(Minimize)),
        one("Thoát", Group::App, Everywhere, "⌘Q", "cmd-q", Box::new(Quit)),
    ]
}

/// Lệnh chứa `action`.
pub fn of(action: &dyn Action) -> Option<Command> {
    all().into_iter().find(|command| command.keys.iter().any(|(_, each)| each.partial_eq(action)))
}

pub fn bind(cx: &mut App) {
    let predicate = |context: &str| Rc::new(KeyBindingContextPredicate::parse(context).expect("ngữ cảnh đúng cú pháp"));
    let mut bindings = Vec::new();
    for Command { scope, keys, .. } in all() {
        for (key, action) in keys {
            let context = scope.context().map(predicate);
            bindings.push(KeyBinding::load(key, action, context, false, None, cx).expect("phím đúng cú pháp"));
        }
    }
    for (key, down) in [("left", true), ("down", true), ("right", false), ("up", false)] {
        let action: Box<dyn Action> = if down { Box::new(SliderDown) } else { Box::new(SliderUp) };
        let context = Some(predicate("Slider"));
        bindings.push(KeyBinding::load(key, action, context, false, None, cx).expect("phím đúng cú pháp"));
    }
    bindings.push(KeyBinding::new("escape", CloseDialog, Some("Dialog")));
    // Dấu cách và Enter trên một nút là bấm nút đó, không phải chọn ảnh.
    bindings.push(KeyBinding::new("space", NoAction, Some("Button")));
    cx.bind_keys(bindings);
}

/// Chú thích của nút: tên việc và phím.
pub fn tip(action: &dyn Action) -> SharedString {
    of(action).map(|command| format!("{} {}", command.name, command.shown)).unwrap_or_default().into()
}

/// Thanh menu của macOS. GPUI tự ghi phím cạnh mỗi mục, theo các phím đã gắn.
pub fn menus() -> Vec<Menu> {
    let mut menus = Vec::new();
    for group in [Group::App, Group::Photos, Group::Edit, Group::Ai] {
        let mut items = Vec::new();
        for command in all().into_iter().filter(|command| command.group == group) {
            if command.keys.len() > 2 {
                let films = command.keys.into_iter().zip(films::all());
                let films = films.map(|((_, action), (_, name, _))| item(name.into(), action));
                items.push(MenuItem::submenu(Menu::new("Màu phim").items(films)));
                continue;
            }
            // Hai phím ngược nhau có tên dạng "Tối đi, sáng lên": mỗi phím một mục.
            for ((_, action), name) in command.keys.into_iter().zip(command.name.split(", ")) {
                let mut letters = name.chars();
                let first = letters.next().into_iter().flat_map(char::to_uppercase);
                items.push(item(first.chain(letters).collect(), action));
            }
        }
        let name = if group == Group::App { "Màu Phim" } else { group.name() };
        menus.push(Menu::new(name).items(items));
    }
    menus
}

fn item(name: String, action: Box<dyn Action>) -> MenuItem {
    MenuItem::Action { name: name.into(), action, os_action: None, checked: false, disabled: false }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn commands_are_complete() {
        let commands = all();
        let mut keys = HashSet::new();
        for command in &commands {
            assert!(!command.name.is_empty() && !command.shown.is_empty());
            for (key, _) in &command.keys {
                // Phím của vùng ảnh cũng tới được vùng cửa sổ, nên không vùng nào được trùng phím.
                assert!(keys.insert(*key), "{key} dùng cho hai việc");
                let plain = !key.contains("cmd-");
                assert!(!plain || command.scope != Scope::Workspace, "{key} sẽ chen vào ô chữ");
            }
        }
        for group in Group::ALL {
            assert!(commands.iter().any(|c| c.group == group), "nhóm {} trống", group.name());
        }
        // Bảng phím trong spec 002.
        let expected = [
            "left",
            "right",
            "0",
            "1",
            "9",
            "[",
            "]",
            ";",
            "'",
            "cmd-enter",
            "cmd-z",
            "cmd-shift-z",
            "cmd-backspace",
            "cmd-c",
            "cmd-v",
            "space",
            "cmd-a",
            "escape",
            "cmd-e",
            "cmd-o",
            "cmd-/",
            "z",
        ];
        for key in expected {
            assert!(keys.contains(key), "thiếu {key}");
        }
        assert_eq!(of(&Export).unwrap().shown, "⌘E");
        assert_eq!(of(&PickFilm(3)).unwrap().name, of(&PickFilm(0)).unwrap().name);
        assert!(commands.iter().any(|c| c.shown.contains('\\')), "phím xem ảnh gốc cũng phải có trong bảng");
    }

    #[test]
    fn menus_show_the_shortcuts() {
        use gpui_kit::MenuItem;
        fn actions(items: &[MenuItem], found: &mut Vec<(String, Box<dyn Action>)>) {
            for item in items {
                match item {
                    MenuItem::Action { name, action, .. } => found.push((name.to_string(), action.boxed_clone())),
                    MenuItem::Submenu(menu) => actions(&menu.items, found),
                    _ => {}
                }
            }
        }
        let menus = menus();
        let names: Vec<_> = menus.iter().map(|menu| menu.name.to_string()).collect();
        assert_eq!(names, ["Màu Phim", "Ảnh", "Chỉnh màu", "AI và xuất ảnh"]);
        let mut found = Vec::new();
        for menu in &menus {
            actions(&menu.items, &mut found);
        }
        // Phím trong menu do GPUI đọc từ các phím đã gắn, nên mỗi mục chỉ cần đúng lệnh trong bảng.
        for command in all() {
            for (key, action) in &command.keys {
                let count = found.iter().filter(|(_, each)| each.partial_eq(action.as_ref())).count();
                assert_eq!(count, 1, "{} ({key}) phải có đúng một mục trong menu", command.name);
            }
        }
        for (name, action) in &found {
            assert!(of(action.as_ref()).is_some(), "{name} không có trong bảng lệnh");
        }
        let name_of = |action: &dyn Action| &found.iter().find(|(_, each)| each.partial_eq(action)).unwrap().0;
        assert_eq!(name_of(&Brighter), "Sáng lên");
        assert_eq!(name_of(&PreviousPhoto), "Ảnh trước");
        assert_eq!(name_of(&PickFilm(2)), "Velvia");

        assert_eq!(tip(&Undo), "Hoàn tác ⌘Z");
        assert_eq!(tip(&Export), "Xuất ảnh ⌘E");
    }
}
