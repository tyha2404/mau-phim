//! Không câu nào người dùng thấy được thiếu bản tiếng Anh.

use std::{fs, path::Path};

/// Chữ giống nhau ở cả hai ngôn ngữ.
const SAME: [&str; 2] = ["Màu Phim", "Tiếng Việt"];

fn is_vietnamese(text: &str) -> bool {
    text.chars().any(|c| matches!(c, 'À'..='ỹ') && !"×÷".contains(c))
}

/// Các chuỗi tiếng Việt không nằm trong `tr`, `both`, `say!`, hay thông điệp dành cho người viết code.
fn untranslated(code: &str) -> Vec<String> {
    let code: Vec<char> = code.chars().collect();
    let (mut at, mut calls, mut word, mut found) = (0, Vec::<String>::new(), String::new(), Vec::new());
    while at < code.len() {
        match code[at] {
            '/' if code.get(at + 1) == Some(&'/') => {
                while at < code.len() && code[at] != '\n' {
                    at += 1;
                }
            }
            // Ký tự đơn như '"' hay '\''; dấu nháy của lifetime thì bỏ qua.
            '\'' if code.get(at + 1) == Some(&'\\') => at += 3,
            '\'' if code.get(at + 2) == Some(&'\'') => at += 2,
            '"' => {
                let start = at + 1;
                at = start;
                while code[at] != '"' {
                    at += if code[at] == '\\' { 2 } else { 1 };
                }
                let text: String = code[start..at].iter().collect();
                let known = calls.iter().any(|call| ["tr", "both", "say!", "expect", "assert!"].contains(&&**call));
                if is_vietnamese(&text) && !known && !SAME.contains(&&*text) {
                    found.push(text);
                }
            }
            '(' => calls.push(std::mem::take(&mut word)),
            ')' => {
                calls.pop();
            }
            _ => {}
        }
        match code.get(at) {
            Some(c) if c.is_alphanumeric() || "_!".contains(*c) => word.push(*c),
            _ => word.clear(),
        }
        at += 1;
    }
    found
}

#[test]
fn every_text_has_two_languages() {
    assert_eq!(untranslated(r#"f("Một"); tr("Hai", "Two"); // "Ba""#), ["Một"]);
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut missing = Vec::new();
    for folder in ["src", "../service/src"] {
        for file in fs::read_dir(root.join(folder)).unwrap() {
            let path = file.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            // `ai.rs` của service là lời nhắc cho Claude, không hiện lên màn hình.
            if name.ends_with("_ui_tests.rs") || ["test_support.rs", "texts.rs", "ai.rs"].contains(&&*name) {
                continue;
            }
            let code = fs::read_to_string(&path).unwrap();
            let end = ["\n#[cfg(test)]\nimpl", "\n#[cfg(test)]\nmod tests {"].iter().filter_map(|mark| code.find(mark));
            let code = &code[..end.min().unwrap_or(code.len())];
            missing.extend(untranslated(code).into_iter().map(|text| format!("{name}: {text}")));
        }
    }
    assert!(missing.is_empty(), "chưa có tiếng Anh:\n{}", missing.join("\n"));
}
