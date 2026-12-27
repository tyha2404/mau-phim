use std::{
    fs,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use base64::{Engine, prelude::BASE64_STANDARD};
use mau_phim_service::{Failure, Reply, Service};
use serde_json::{Value, json};

struct Setup {
    dir: tempfile::TempDir,
    service: Service,
}

impl Setup {
    fn new(patience: Duration) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let claude = dir.path().join("claude");
        fs::copy(root.join("e2e/fake-claude/claude"), &claude).unwrap();
        fs::copy(root.join("samples/m3.CR2"), dir.path().join("a.CR2")).expect("chạy scripts/fetch-sample.sh");
        fs::copy(root.join("samples/m3.jpg"), dir.path().join("mau.jpg")).unwrap();
        Self { service: Service::with_claude(claude, patience), dir }
    }

    fn photo(&self) -> PathBuf {
        self.dir.path().join("a.CR2")
    }

    fn suggest(&self, wish: &str, more: Value) -> Result<Value, Failure> {
        let mut args = json!({"path": self.photo(), "wish": wish, "consent": true});
        args.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        match self.service.call("suggest", args)? {
            Reply::Json(value) => Ok(value),
            Reply::Jpeg(_) => panic!("cần JSON"),
        }
    }

    fn calls(&self) -> Vec<Value> {
        let log = fs::read_to_string(self.dir.path().join("calls.jsonl")).unwrap_or_default();
        log.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
    }
}

#[test]
fn sends_only_what_was_agreed() {
    let setup = Setup::new(Duration::from_secs(20));
    for consent in [json!(false), json!(null), json!("true")] {
        let refused = setup.suggest("", json!({"consent": consent})).unwrap_err();
        assert!(["consent_needed", "unknown"].contains(&refused.kind), "{refused:?}");
    }
    let unasked = json!({"path": setup.photo(), "wish": ""});
    assert_eq!(setup.service.call("suggest", unasked).unwrap_err().kind, "consent_needed");
    assert!(setup.calls().is_empty(), "chưa đồng ý thì không gửi gì");

    let reference = setup.dir.path().join("mau.jpg");
    let suggestion = setup.suggest("ấm, hoài cổ", json!({"reference": reference})).unwrap();
    assert_eq!(suggestion["params"]["film"], "nostalgic-neg");
    assert_eq!(suggestion["wish"], "ấm, hoài cổ");
    assert!(suggestion["reason"].as_str().unwrap().contains("ấm"));
    assert!(!suggestion["at"].as_str().unwrap().is_empty());

    let calls = setup.calls();
    assert_eq!(calls.len(), 1);
    let call = &calls[0];
    let text = call["text"].as_str().unwrap();
    assert!(text.contains("ấm, hoài cổ") && text.contains("classic-chrome"));
    assert!(!text.contains(setup.dir.path().to_str().unwrap()), "không gửi đường dẫn");
    let images = call["images"].as_array().unwrap();
    assert_eq!(images.len(), 2);
    for image in images {
        let bytes = BASE64_STANDARD.decode(image.as_str().unwrap()).unwrap();
        assert!(!bytes.windows(4).any(|w| w == b"Exif"), "không gửi thông tin chụp");
        // Khung SOF0 của JPEG: chiều cao rồi chiều rộng.
        let at = bytes.windows(2).position(|w| w == [0xff, 0xc0]).unwrap();
        assert_eq!(u16::from_be_bytes([bytes[at + 7], bytes[at + 8]]), 1000);
    }
    let args: Vec<&str> = call["args"].as_array().unwrap().iter().map(|a| a.as_str().unwrap()).collect();
    let after = |name: &str| args[args.iter().position(|a| *a == name).unwrap_or_else(|| panic!("thiếu {name}")) + 1];
    assert_eq!(after("--tools"), "", "không cấp công cụ nào");
    assert!(args.contains(&"--strict-mcp-config") && args.contains(&"--no-session-persistence"));
    assert_eq!(call["env"], json!([]), "không truyền khoá API");
}

#[test]
fn ai_problems_are_explained() {
    let missing = Service::with_claude("/khong/co/claude".into(), Duration::from_secs(5));
    let setup = Setup::new(Duration::from_secs(1));
    let args = json!({"path": setup.photo(), "wish": "", "consent": true});
    let failure = missing.call("suggest", args).unwrap_err();
    assert_eq!(failure.kind, "ai_missing");
    assert!(failure.message.contains("Cài"), "{}", failure.message);

    for (wish, kind, advice) in [
        ("thử-đăng-nhập", "ai_login", "claude"),
        ("thử-hỏng", "ai_failed", "Thử lại"),
        ("thử-chậm", "ai_timeout", "Thử lại"),
    ] {
        let started = Instant::now();
        let failure = setup.suggest(wish, json!({})).unwrap_err();
        assert_eq!(failure.kind, kind);
        assert!(failure.message.contains(advice), "{kind}: {}", failure.message);
        assert!(started.elapsed() < Duration::from_millis(2800), "{kind}: phải dừng đúng hạn");
    }

    // Mỗi lúc chỉ một yêu cầu; xong rồi thì nhờ tiếp được.
    let setup = Setup::new(Duration::from_secs(20));
    setup.suggest("", json!({})).unwrap();
    thread::scope(|scope| {
        let slow = scope.spawn(|| setup.suggest("thử-chậm", json!({})));
        thread::sleep(Duration::from_millis(800));
        assert_eq!(setup.suggest("", json!({})).unwrap_err().kind, "busy");
        slow.join().unwrap().unwrap();
    });
    setup.suggest("", json!({})).unwrap();
    assert_eq!(setup.calls().len(), 3);
}
