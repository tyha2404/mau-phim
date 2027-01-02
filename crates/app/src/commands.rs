//! Mọi việc người dùng làm được, một chỗ duy nhất: phím, menu, chú thích nút và bảng phím tắt đều đọc từ đây.

use std::rc::Rc;

use gpui_kit::{Action, App, KeyBinding, KeyBindingContextPredicate, Menu, MenuItem, NoAction, SharedString};

use mau_phim_core::{
    film::{FILMS, Maker},
    lang::tr,
};

use crate::settings::Language;

gpui_kit::actions!(
    mau_phim,
    [
        PreviousPhoto,
        NextPhoto,
        PhotoAbove,
        PhotoBelow,
        ToggleZoom,
        Keep,
        Reject,
        KeepAndGo,
        RejectAndGo,
        Compare,
        PreferRight,
        EndCompare,
        StartCrop,
        ToggleMarks,
        FinishCrop,
        CancelCrop,
        TurnLeft,
        TurnRight,
        Darker,
        Brighter,
        Cooler,
        Warmer,
        AskAi,
        AutoFix,
        Undo,
        Redo,
        Reset,
        CopyLook,
        PasteLook,
        TogglePick,
        PickAll,
        StopPicking,
        TrashPhotos,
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

/// Chọn màu phim theo thứ tự trong khay của hãng đang mở; 0 là không phim.
#[derive(Clone, PartialEq, Debug, Default, Action)]
#[action(namespace = mau_phim, no_json)]
pub struct PickFilm(pub usize);

/// Chọn trực tiếp một màu phim theo vị trí trong `FILMS` (từ thanh menu macOS).
#[derive(Clone, PartialEq, Debug, Default, Action)]
#[action(namespace = mau_phim, no_json)]
pub struct ChooseFilm(pub usize);

/// Mở mục thứ mấy của bảng, theo `Tool::ALL`.
#[derive(Clone, PartialEq, Debug, Default, Action)]
#[action(namespace = mau_phim, no_json)]
pub struct PickTool(pub usize);

#[derive(Clone, PartialEq, Debug, Default, Action)]
#[action(namespace = mau_phim, no_json)]
pub struct SetLanguage(pub Language);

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
            Self::Photos => tr("Ảnh", "Photo"),
            Self::Edit => tr("Chỉnh màu", "Edit"),
            Self::Ai => tr("AI và xuất ảnh", "AI and export"),
            Self::App => tr("Ứng dụng", "App"),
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
    const TOOLS: [&str; 5] = ["cmd-1", "cmd-2", "cmd-3", "cmd-4", "cmd-5"];
    let tools = TOOLS.iter().enumerate().map(|(n, key)| (*key, Box::new(PickTool(n)) as Box<dyn Action>)).collect();
    vec![
        two(
            tr("Ảnh trước, ảnh sau", "Previous photo, next photo"),
            Photos,
            Photo,
            "← →",
            ("left", Box::new(PreviousPhoto)),
            ("right", Box::new(NextPhoto)),
        ),
        two(
            tr("Ảnh hàng trên, ảnh hàng dưới", "Photo above, photo below"),
            Photos,
            Photo,
            "↑ ↓",
            ("up", Box::new(PhotoAbove)),
            ("down", Box::new(PhotoBelow)),
        ),
        one(
            tr("Phóng to 100%, về vừa khung", "Zoom to 100%, fit to window"),
            Photos,
            Photo,
            "Z",
            "z",
            Box::new(ToggleZoom),
        ),
        two(
            tr("Giữ ảnh, loại ảnh", "Keep photo, reject photo"),
            Photos,
            Photo,
            "P X",
            ("p", Box::new(Keep)),
            ("x", Box::new(Reject)),
        ),
        two(
            tr("Giữ rồi sang ảnh kế, loại rồi sang ảnh kế", "Keep and go to next, reject and go to next"),
            Photos,
            Photo,
            "⇧P ⇧X",
            ("shift-p", Box::new(KeepAndGo)),
            ("shift-x", Box::new(RejectAndGo)),
        ),
        one(tr("So hai ảnh cạnh nhau", "Compare two photos"), Photos, Photo, "D", "d", Box::new(Compare)),
        one(
            tr("Chọn hoặc bỏ chọn ảnh đang mở", "Select or deselect the open photo"),
            Photos,
            Photo,
            tr("dấu cách", "space"),
            "space",
            Box::new(TogglePick),
        ),
        one(tr("Chọn tất cả ảnh", "Select all photos"), Photos, Photo, "⌘A", "cmd-a", Box::new(PickAll)),
        one(tr("Thôi chọn", "Stop selecting"), Photos, Photo, "Esc", "escape", Box::new(StopPicking)),
        two(
            tr("Bỏ ảnh vào Thùng rác", "Move photos to the Trash"),
            Photos,
            Photo,
            "⌫",
            ("backspace", Box::new(TrashPhotos)),
            ("delete", Box::new(TrashPhotos)),
        ),
        Command {
            name: tr("Chọn màu phim; 0 là không phim", "Pick a film look; 0 is no film"),
            group: Edit,
            scope: Photo,
            shown: "1 … 9, 0",
            keys: films,
        },
        Command {
            name: tr("Mở mục: màu, chi tiết, vùng, xoá vết, cắt", "Open a tab: colour, detail, areas, spots, crop"),
            group: Edit,
            scope: Workspace,
            shown: "⌘1 … ⌘5",
            keys: tools,
        },
        two(
            tr("Tối đi, sáng lên", "Darker, brighter"),
            Edit,
            Photo,
            "[ ]",
            ("[", Box::new(Darker)),
            ("]", Box::new(Brighter)),
        ),
        two(
            tr("Lạnh hơn, ấm hơn", "Cooler, warmer"),
            Edit,
            Photo,
            "; '",
            (";", Box::new(Cooler)),
            ("'", Box::new(Warmer)),
        ),
        one(tr("Cắt và xoay", "Crop and rotate"), Edit, Photo, "C", "c", Box::new(StartCrop)),
        one(
            tr("Tô dấu chỗ cháy trắng, đen kịt", "Mark pure white and pure black"),
            Edit,
            Photo,
            "J",
            "j",
            Box::new(ToggleMarks),
        ),
        two(
            tr("Xoay trái, xoay phải", "Rotate left, rotate right"),
            Edit,
            Workspace,
            "⌘[ ⌘]",
            ("cmd-[", Box::new(TurnLeft)),
            ("cmd-]", Box::new(TurnRight)),
        ),
        // Cần biết lúc thả phím, nên `workspace` tự nghe phím này.
        Command {
            name: tr("Giữ để xem ảnh gốc", "Hold to see the original"),
            group: Edit,
            scope: Photo,
            shown: "\\",
            keys: Vec::new(),
        },
        one(tr("Tự chỉnh sáng và màu", "Auto light and colour"), Edit, Photo, "A", "a", Box::new(AutoFix)),
        one(tr("Hoàn tác", "Undo"), Edit, Photo, "⌘Z", "cmd-z", Box::new(Undo)),
        one(tr("Làm lại", "Redo"), Edit, Photo, "⇧⌘Z", "cmd-shift-z", Box::new(Redo)),
        one(tr("Đặt lại ảnh", "Reset photo"), Edit, Photo, "⌘⌫", "cmd-backspace", Box::new(Reset)),
        one(tr("Chép kiểu chỉnh", "Copy look"), Edit, Photo, "⌘C", "cmd-c", Box::new(CopyLook)),
        one(tr("Dán kiểu chỉnh", "Paste look"), Edit, Photo, "⌘V", "cmd-v", Box::new(PasteLook)),
        one(tr("AI chỉnh ảnh", "Edit with AI"), Ai, Workspace, "⌘↩", "cmd-enter", Box::new(AskAi)),
        one(tr("Xuất ảnh", "Export"), Ai, Workspace, "⌘E", "cmd-e", Box::new(Export)),
        one(tr("Mở thư mục ảnh", "Open photo folder"), Group::App, Workspace, "⌘O", "cmd-o", Box::new(OpenFolder)),
        one(tr("Bảng phím tắt", "Keyboard shortcuts"), Group::App, Workspace, "⌘/", "cmd-/", Box::new(ShowShortcuts)),
        one(tr("Ẩn MauPhim", "Hide MauPhim"), Group::App, Everywhere, "⌘H", "cmd-h", Box::new(HideApp)),
        one(tr("Thu nhỏ cửa sổ", "Minimise window"), Group::App, Everywhere, "⌘M", "cmd-m", Box::new(Minimize)),
        one(tr("Thoát", "Quit"), Group::App, Everywhere, "⌘Q", "cmd-q", Box::new(Quit)),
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
    // Khi đang cắt, hai phím này thuộc về việc cắt.
    bindings.push(KeyBinding::new("enter", FinishCrop, Some("Crop")));
    bindings.push(KeyBinding::new("escape", CancelCrop, Some("Crop")));
    // Khi đang so hai ảnh cũng vậy, trừ khi Enter là để bấm một nút.
    bindings.push(KeyBinding::new("enter", PreferRight, Some("Versus")));
    bindings.push(KeyBinding::new("escape", EndCompare, Some("Versus")));
    bindings.push(KeyBinding::new("enter", NoAction, Some("Versus > Button")));
    // Dấu cách và Enter trên một nút là bấm nút đó, không phải chọn ảnh.
    bindings.push(KeyBinding::new("space", NoAction, Some("Button")));
    cx.bind_keys(bindings);
}

/// Chú thích của nút: tên việc và phím.
pub fn tip(action: &dyn Action) -> SharedString {
    of(action).map(|command| format!("{} {}", command.name, command.shown)).unwrap_or_default().into()
}

/// Thanh menu của macOS. GPUI tự ghi phím cạnh mỗi mục, theo các phím đã gắn.
#[cfg(test)]
pub fn menus(language: Language) -> Vec<Menu> {
    menus_for(language, Maker::default())
}

pub fn menus_for(language: Language, maker: Maker) -> Vec<Menu> {
    let mut menus = Vec::new();
    for group in [Group::App, Group::Photos, Group::Edit, Group::Ai] {
        let mut items = Vec::new();
        for command in all().into_iter().filter(|command| command.group == group) {
            if command.keys.iter().any(|(_, action)| action.partial_eq(&PickTool(0))) {
                let tools = command.keys.into_iter().zip(crate::tools::Tool::ALL);
                let tools = tools.map(|((_, action), tool)| item(tool.name().into(), action));
                items.push(MenuItem::submenu(Menu::new(tr("Mục chỉnh", "Tab")).items(tools)));
                continue;
            }
            if command.keys.len() > 2 {
                let mut entries = vec![item(tr("Không phim", "No film").into(), Box::new(PickFilm(0)))];
                for each in Maker::ALL {
                    let sub_items = FILMS.iter().enumerate().filter(|(_, film)| film.maker == each).enumerate().map(
                        |(slot, (index, film))| {
                            let action: Box<dyn Action> =
                                if each == maker { Box::new(PickFilm(slot + 1)) } else { Box::new(ChooseFilm(index)) };
                            item(film.name.into(), action)
                        },
                    );
                    entries.push(MenuItem::submenu(Menu::new(each.name()).items(sub_items)));
                }
                items.push(MenuItem::submenu(Menu::new(tr("Màu phim", "Film look")).items(entries)));
                continue;
            }
            // Hai phím ngược nhau có tên dạng tr("Tối đi, sáng lên", "Darker, brighter"): mỗi phím một mục.
            for ((_, action), name) in command.keys.into_iter().zip(command.name.split(", ")) {
                let mut letters = name.chars();
                let first = letters.next().into_iter().flat_map(char::to_uppercase);
                items.push(item(first.chain(letters).collect(), action));
            }
        }
        if group == Group::App {
            // Tên các ngôn ngữ không dịch, để ai lỡ chọn nhầm cũng tìm được đường về.
            let choices = [
                (Language::System, tr("Theo máy", "Same as the system")),
                (Language::Vi, "Tiếng Việt"),
                (Language::En, "English"),
            ];
            let choices = choices.map(|(each, name)| MenuItem::Action {
                name: name.into(),
                action: Box::new(SetLanguage(each)),
                os_action: None,
                checked: each == language,
                disabled: false,
            });
            items.push(MenuItem::submenu(Menu::new(tr("Ngôn ngữ (Language)", "Language")).items(choices)));
        }
        let name = if group == Group::App { "MauPhim" } else { group.name() };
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
            "cmd-1",
            "cmd-5",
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
        let menus = menus(Language::System);
        let names: Vec<_> = menus.iter().map(|menu| menu.name.to_string()).collect();
        assert_eq!(names, ["MauPhim", "Ảnh", "Chỉnh màu", "AI và xuất ảnh"]);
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
            let from_other_maker = (0..FILMS.len()).any(|i| action.partial_eq(&ChooseFilm(i)));
            if action.partial_eq(&SetLanguage(Language::System))
                || ["Tiếng Việt", "English"].contains(&name.as_str())
                || from_other_maker
            {
                continue;
            }
            assert!(of(action.as_ref()).is_some(), "{name} không có trong bảng lệnh");
        }
        let name_of = |action: &dyn Action| &found.iter().find(|(_, each)| each.partial_eq(action)).unwrap().0;
        assert_eq!(name_of(&Brighter), "Sáng lên");
        assert_eq!(name_of(&PreviousPhoto), "Ảnh trước");
        assert_eq!(name_of(&PickFilm(2)), "Velvia");

        assert_eq!(tip(&Undo), "Hoàn tác ⌘Z");
        assert_eq!(tip(&Export), "Xuất ảnh ⌘E");
    }

    #[test]
    fn culling_keys_are_listed() {
        let command = of(&KeepAndGo).expect("⇧P phải có trong bảng phím");
        assert_eq!((command.shown, command.scope), ("⇧P ⇧X", Scope::Photo));
        let keys: Vec<_> = command.keys.iter().map(|(key, _)| *key).collect();
        assert_eq!(keys, ["shift-p", "shift-x"]);
        let menus = menus(Language::Vi);
        let names: Vec<_> = menus[1]
            .items
            .iter()
            .filter_map(|item| match item {
                MenuItem::Action { name, action, .. }
                    if action.partial_eq(&KeepAndGo) || action.partial_eq(&RejectAndGo) =>
                {
                    Some(name.to_string())
                }
                _ => None,
            })
            .collect();
        assert_eq!(names, ["Giữ rồi sang ảnh kế", "Loại rồi sang ảnh kế"]);
    }

    #[test]
    fn menus_list_all_camera_makers() {
        use gpui_kit::MenuItem;
        use mau_phim_core::{
            film::{FILMS, Maker},
            lang::{self, Lang},
        };

        fn film_menu(menus: &[Menu]) -> &Menu {
            menus[2]
                .items
                .iter()
                .find_map(|item| match item {
                    MenuItem::Submenu(menu) if ["Màu phim", "Film look"].contains(&menu.name.as_ref()) => Some(menu),
                    _ => None,
                })
                .expect("thiếu menu con Màu phim")
        }

        lang::use_lang(Lang::Vi);
        assert_eq!(crate::films::for_maker(Maker::Fujifilm).count(), 10);
        assert_eq!(crate::films::for_maker(Maker::Ricoh).count(), 6);
        let fuji_menus = menus_for(Language::Vi, Maker::Fujifilm);
        assert!(!fuji_menus.is_empty(), "chưa tạo menu theo hãng");
        let root = film_menu(&fuji_menus);
        match &root.items[0] {
            MenuItem::Action { name, action, .. } => {
                assert_eq!(name.as_ref(), "Không phim");
                assert!(action.partial_eq(&PickFilm(0)));
            }
            _ => panic!("mục đầu phải là Không phim"),
        }
        let submenus: Vec<&Menu> = root
            .items
            .iter()
            .skip(1)
            .map(|item| match item {
                MenuItem::Submenu(menu) => menu,
                _ => panic!("mỗi hãng phải là một menu con"),
            })
            .collect();
        let maker_names: Vec<&str> = submenus.iter().map(|m| m.name.as_ref()).collect();
        assert_eq!(maker_names, ["Fujifilm", "Ricoh GR", "Leica", "Nikon", "Sony", "Canon"]);
        let total_films: usize = submenus.iter().map(|m| m.items.len()).sum();
        assert_eq!(total_films, FILMS.len());

        // Khi đang mở Fujifilm: 9 màu Fujifilm gắn PickFilm(1..=9), Ricoh gắn ChooseFilm(9..14).
        for (slot, item) in submenus[0].items.iter().enumerate() {
            let MenuItem::Action { action, .. } = item else { panic!() };
            assert!(action.partial_eq(&PickFilm(slot + 1)));
        }
        for (offset, item) in submenus[1].items.iter().enumerate() {
            let MenuItem::Action { action, .. } = item else { panic!() };
            assert!(action.partial_eq(&ChooseFilm(9 + offset)));
        }

        // Đổi sang tiếng Anh và mở Ricoh GR (5 màu): Ricoh gắn PickFilm(1..=5), không có PickFilm(6..=9) (EC1).
        lang::use_lang(Lang::En);
        let ricoh_menus = menus_for(Language::En, Maker::Ricoh);
        let root_en = film_menu(&ricoh_menus);
        assert_eq!(root_en.name.as_ref(), "Film look");
        let MenuItem::Action { name, .. } = &root_en.items[0] else { panic!() };
        assert_eq!(name.as_ref(), "No film");
        let mut all_actions = Vec::new();
        for item in root_en.items.iter().skip(1) {
            if let MenuItem::Submenu(sub) = item {
                for sub_item in &sub.items {
                    if let MenuItem::Action { name, action, .. } = sub_item {
                        all_actions.push((sub.name.to_string(), name.to_string(), action.boxed_clone()));
                    }
                }
            }
        }
        assert_eq!(all_actions.len(), 34);
        for n in 1..=5 {
            assert_eq!(all_actions.iter().filter(|(_, _, a)| a.partial_eq(&PickFilm(n))).count(), 1);
        }
        for n in 6..=9 {
            assert_eq!(all_actions.iter().filter(|(_, _, a)| a.partial_eq(&PickFilm(n))).count(), 0);
        }
        assert!(all_actions.iter().any(|(m, f, a)| m == "Fujifilm" && f == "Velvia" && a.partial_eq(&ChooseFilm(1))));
        lang::use_lang(Lang::Vi);
    }
}
