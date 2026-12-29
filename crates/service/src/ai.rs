//! Nhờ Claude chọn màu phim và thông số. AI chỉ trả về con số, không vẽ lại ảnh.

use std::{
    io::{ErrorKind, Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use base64::{Engine, prelude::BASE64_STANDARD};
use mau_phim_core::{
    edits::{Params, Suggestion},
    film,
    lang::Lang,
};
use serde_json::{Value, json};

use crate::Failure;

/// Cạnh dài của ảnh gửi đi.
pub const SENT: u32 = 1000;
const REASON: usize = 400;
const WISH: usize = 300;

/// Các thanh, và cách giải thích chúng cho AI.
const SLIDERS: [(&str, &str); 9] = [
    ("strength", "0..100, độ mạnh của màu phim, thường 60..100"),
    ("exposure", "-3..3 EV, cả ảnh sáng lên hoặc tối đi, thường trong -1..1"),
    ("contrast", "-100..100"),
    ("highlights", "-100..100, âm để cứu trời và chỗ chói"),
    ("shadows", "-100..100, dương để thấy chi tiết trong bóng"),
    ("temperature", "-100..100, dương là ấm, âm là lạnh, thường trong -40..40"),
    ("tint", "-100..100, dương là hồng, âm là xanh lá, thường trong -25..25"),
    ("saturation", "-100..100, thường trong -30..30"),
    ("grain", "0..100, hạt phim, thường 0..40"),
];

pub struct Ai {
    claude: PathBuf,
    patience: Duration,
    running: AtomicBool,
}

impl Default for Ai {
    fn default() -> Self {
        Self::new("claude".into(), Duration::from_secs(90))
    }
}

/// Giữ chỗ cho yêu cầu đang chạy; tự trả lại khi xong, kể cả khi lỗi.
pub struct Turn<'a>(&'a Ai);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.running.store(false, Ordering::Release);
    }
}

impl Ai {
    pub fn new(claude: PathBuf, patience: Duration) -> Self {
        Self { claude, patience, running: AtomicBool::new(false) }
    }

    /// Mỗi lúc chỉ một yêu cầu.
    pub fn begin(&self) -> Result<Turn<'_>, Failure> {
        if self.running.swap(true, Ordering::Acquire) {
            return Err(Failure::new("busy", "an AI request is running"));
        }
        Ok(Turn(self))
    }
}

impl Turn<'_> {
    /// `photo` và `reference` là JPEG đã thu nhỏ, không còn thông tin chụp.
    pub fn suggest(
        &self,
        photo: &[u8],
        reference: Option<&[u8]>,
        wish: &str,
        lang: Lang,
    ) -> Result<Suggestion, Failure> {
        let wish: String = wish.trim().chars().take(WISH).collect();
        let picture = |bytes: &[u8]| {
            let data = BASE64_STANDARD.encode(bytes);
            json!({"type": "image", "source": {"type": "base64", "media_type": "image/jpeg", "data": data}})
        };
        let mut content =
            vec![json!({"type": "text", "text": prompt(&wish, reference.is_some(), lang)}), picture(photo)];
        content.extend(reference.map(picture));
        let message = json!({"type": "user", "message": {"role": "user", "content": content}});
        let mut suggestion = parse(&self.run(format!("{message}\n"), lang)?)?;
        suggestion.wish = wish;
        suggestion.at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs().to_string();
        Ok(suggestion)
    }

    fn run(&self, input: String, lang: Lang) -> Result<String, Failure> {
        let Ai { claude, patience, .. } = self.0;
        let failed = |e: std::io::Error| Failure::new("ai_failed", &e.to_string());
        // Thư mục trống: không có cấu hình dự án nào được nạp.
        let empty = std::env::temp_dir().join("mau-phim-ai");
        std::fs::create_dir_all(&empty).map_err(failed)?;
        let mut command = Command::new(claude);
        command
            .args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"])
            .args(["--no-session-persistence", "--tools", "", "--strict-mcp-config", "--setting-sources", "project"])
            .args(["--model", "sonnet", "--json-schema", &schema(lang).to_string()])
            .current_dir(&empty)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        if claude.components().count() == 1 {
            command.env("PATH", login_path());
        }
        // Bỏ khoá API để dùng tài khoản đã đăng nhập, và bỏ dấu vết của phiên Claude Code đang mở app.
        for (name, _) in std::env::vars_os() {
            if name.to_str().is_some_and(|n| n.starts_with("ANTHROPIC_") || n.starts_with("CLAUDE")) {
                command.env_remove(name);
            }
        }
        let mut child = command.spawn().map_err(|e| match e.kind() {
            ErrorKind::NotFound => Failure::new("ai_missing", &e.to_string()),
            _ => failed(e),
        })?;

        // Ghi và đọc ở luồng riêng, để `claude` có đứng im thì vẫn dừng đúng hạn.
        let (mut stdin, mut stdout) = (child.stdin.take().expect("piped"), child.stdout.take().expect("piped"));
        thread::spawn(move || {
            let _ = stdin.write_all(input.as_bytes());
        });
        let (send, answer) = mpsc::channel();
        thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = stdout.read_to_end(&mut bytes);
            let _ = send.send(String::from_utf8_lossy(&bytes).into_owned());
        });
        let answer = answer.recv_timeout(*patience);
        if answer.is_err() {
            let _ = child.kill();
        }
        let _ = child.wait();
        answer.map_err(|_| Failure::new("ai_timeout", "claude took too long"))
    }
}

/// PATH của shell đăng nhập: app mở từ Finder không thấy những gì người dùng tự cài.
fn login_path() -> &'static str {
    static PATH: OnceLock<String> = OnceLock::new();
    PATH.get_or_init(|| {
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
        let output = Command::new(shell).args(["-ilc", "printf '__PATH__%s' \"$PATH\""]).stdin(Stdio::null()).output();
        let text = output.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
        let found = text.rsplit_once("__PATH__").map(|(_, path)| path.trim().to_string());
        found.filter(|path| !path.is_empty()).unwrap_or_else(|| std::env::var("PATH").unwrap_or_default())
    })
}

fn schema(lang: Lang) -> Value {
    let language = language(lang);
    let films: Vec<&str> = std::iter::once("none").chain(film::FILMS.iter().map(|f| f.id)).collect();
    let mut fields = json!({
        "film": {"type": "string", "enum": films},
        "reason": {"type": "string", "description": format!("một hoặc hai câu {language} dễ hiểu, dưới 300 ký tự")},
    });
    for (name, help) in SLIDERS {
        fields[name] = json!({"type": "number", "description": help});
    }
    let required: Vec<&String> = fields.as_object().expect("object").keys().collect();
    json!({"type": "object", "required": required, "properties": fields})
}

fn language(lang: Lang) -> &'static str {
    match lang {
        Lang::Vi => "tiếng Việt",
        Lang::En => "tiếng Anh (English)",
    }
}

fn prompt(wish: &str, has_reference: bool, lang: Lang) -> String {
    let films: String =
        film::FILMS.iter().map(|f| format!("- {}: {}. {}\n", f.id, f.title(), f.description.vi)).collect();
    let sliders: String = SLIDERS.iter().map(|(name, help)| format!("- {name}: {help}\n")).collect();
    let reference = if has_reference {
        "Ảnh thứ hai là ảnh mẫu: đưa màu sắc, độ sáng và độ tương phản của ảnh thứ nhất lại gần ảnh mẫu.\n"
    } else {
        ""
    };
    let wish = if wish.is_empty() {
        String::new()
    } else {
        format!("Người chụp muốn ảnh trông thế này: \"{wish}\". Ưu tiên điều này.\n")
    };
    format!(
        "Bạn là người hậu kỳ ảnh. Ảnh thứ nhất chưa chỉnh gì. Hãy chọn một màu phim và vị trí của từng thanh \
         để ảnh đẹp và tự nhiên hơn. Bạn chỉ đặt thông số, không vẽ lại ảnh.\n\n\
         Màu phim (none là không dùng):\n{films}\nCác thanh, 0 là giữ nguyên:\n{sliders}\n\
         {reference}{wish}\
         Chỉ kéo những thanh ảnh thật sự cần. Giữ da người tự nhiên, đừng để cháy vùng sáng. \
         Màu phim đã tự đổi màu và tương phản, nên đừng cộng thêm quá tay. \
         Trong reason, nói ngắn gọn ảnh thiếu gì và bạn đã làm gì, cho người mới học chỉnh ảnh. \
         Viết reason bằng {}.",
        language(lang)
    )
}

/// Đọc những gì `claude -p --output-format stream-json` in ra.
pub fn parse(output: &str) -> Result<Suggestion, Failure> {
    let mut lines = output.lines().rev().filter_map(|line| serde_json::from_str::<Value>(line).ok());
    let Some(result) = lines.find(|v| v["type"] == "result") else {
        return Err(Failure::new("ai_failed", "claude printed no result"));
    };
    if result["is_error"] == true {
        let detail = result["result"].as_str().unwrap_or_default();
        let lower = detail.to_lowercase();
        let login = ["login", "log in", "api key", "authenticat", "401"].iter().any(|word| lower.contains(word));
        return Err(Failure::new(if login { "ai_login" } else { "ai_failed" }, detail));
    }
    let given = &result["structured_output"];
    let Some(reason) = given["reason"].as_str().map(str::trim).filter(|r| !r.is_empty()) else {
        return Err(Failure::new("ai_failed", "claude gave no suggestion"));
    };
    // Trường thiếu hoặc sai kiểu thì giữ mặc định, thay vì bỏ cả đề xuất.
    let mut params = json!(Params::default());
    for (name, _) in SLIDERS {
        if given[name].is_number() {
            params[name] = given[name].clone();
        }
    }
    if let Some(film) = given["film"].as_str().and_then(film::by_id) {
        params["film"] = json!(film.id);
    }
    let params: Params = serde_json::from_value(params).map_err(|e| Failure::new("ai_failed", &e.to_string()))?;
    Ok(Suggestion {
        params: params.in_range(),
        before: None,
        reason: reason.chars().take(REASON).collect(),
        wish: String::new(),
        at: String::new(),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn answer(structured: Value) -> String {
        let start = json!({"type": "system"});
        let end = json!({"type": "result", "is_error": false, "structured_output": structured});
        format!("{start}\n{end}\n")
    }

    #[test]
    fn reads_a_suggestion() {
        let given = json!({"film": "astia", "strength": 70, "exposure": 0.5, "contrast": -10, "highlights": -20,
            "shadows": 15, "temperature": 5, "tint": 0, "saturation": 8, "grain": 10, "reason": "Da mềm hơn."});
        let suggestion = parse(&answer(given)).unwrap();
        assert_eq!(suggestion.reason, "Da mềm hơn.");
        let p = suggestion.params;
        assert_eq!((p.film.as_str(), p.strength, p.exposure, p.contrast), ("astia", 70.0, 0.5, -10.0));
        assert_eq!(
            (p.highlights, p.shadows, p.temperature, p.tint, p.saturation, p.grain),
            (-20.0, 15.0, 5.0, 0.0, 8.0, 10.0)
        );
    }

    #[test]
    fn odd_answers_are_made_safe() {
        let long = "ấ".repeat(900);
        let odd = json!({"film": "kodak", "exposure": 40, "shadows": "nhiều", "grain": -5, "temperature": -999, "reason": long});
        let suggestion = parse(&answer(odd)).unwrap();
        let p = suggestion.params;
        assert_eq!((p.film.as_str(), p.strength), ("none", 100.0));
        assert_eq!((p.exposure, p.shadows, p.grain, p.temperature), (3.0, 0.0, 0.0, -100.0));
        assert_eq!(suggestion.reason.chars().count(), 400);
        for broken in ["", "không phải JSON", &answer(json!("chữ")), &answer(Value::Null), &answer(json!({}))] {
            assert_eq!(parse(broken).unwrap_err().kind, "ai_failed", "{broken}");
        }
    }
}
