use std::{
    fs,
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use base64::{Engine, prelude::BASE64_STANDARD};
use mau_phim_core::{
    edits::{Params, Suggestion},
    lang::Lang,
};
use mau_phim_service::{Failure, Service};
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
        fs::copy(root.join("crates/app/tests/fake-claude.py"), &claude).unwrap();
        fs::set_permissions(&claude, fs::Permissions::from_mode(0o755)).unwrap();
        fs::copy(root.join("samples/m3.CR2"), dir.path().join("a.CR2")).expect("chạy scripts/fetch-sample.sh");
        fs::copy(root.join("samples/m3.jpg"), dir.path().join("mau.jpg")).unwrap();
        Self { service: Service::with_claude(claude, patience), dir }
    }

    fn photo(&self) -> PathBuf {
        self.dir.path().join("a.CR2")
    }

    fn suggest(&self, wish: &str) -> Result<Suggestion, Failure> {
        self.service.suggest(&self.photo(), &Params::default(), wish, None, true, Lang::Vi)
    }

    fn calls(&self) -> Vec<Value> {
        let log = fs::read_to_string(self.dir.path().join("calls.jsonl")).unwrap_or_default();
        log.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
    }
}

#[test]
fn sends_only_what_was_agreed() {
    let setup = Setup::new(Duration::from_secs(60));
    let refused = setup.service.suggest(&setup.photo(), &Params::default(), "", None, false, Lang::Vi).unwrap_err();
    assert_eq!(refused.kind, "consent_needed");
    assert!(setup.calls().is_empty(), "chưa đồng ý thì không gửi gì");

    let reference = setup.dir.path().join("mau.jpg");
    let suggestion = setup
        .service
        .suggest(&setup.photo(), &Params::default(), "ấm, hoài cổ", Some(&reference), true, Lang::Vi)
        .unwrap();
    assert_eq!(suggestion.params.film, "nostalgic-neg");
    assert_eq!(suggestion.wish, "ấm, hoài cổ");
    assert!(suggestion.reason.contains("ấm"));
    assert!(!suggestion.at.is_empty());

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
    let setup = Setup::new(Duration::from_secs(60));
    let failure = missing.suggest(&setup.photo(), &Params::default(), "", None, true, Lang::Vi).unwrap_err();
    assert_eq!(failure.kind, "ai_missing");
    assert!(failure.message.vi.contains("Cài"), "{}", failure.message.vi);

    for (wish, kind, advice) in [("thử-đăng-nhập", "ai_login", "claude"), ("thử-hỏng", "ai_failed", "Thử lại")]
    {
        let failure = setup.suggest(wish).unwrap_err();
        assert_eq!(failure.kind, kind);
        assert!(failure.message.vi.contains(advice), "{kind}: {}", failure.message.vi);
    }

    // AI đứng im rất lâu: quá hạn là dừng, không đợi nó. Hai mốc cách xa nhau để máy bận vẫn đúng.
    let setup = Setup::new(Duration::from_secs(1));
    let claude = setup.dir.path().join("claude");
    let fake = fs::read_to_string(&claude).unwrap();
    assert!(fake.contains("time.sleep(2)"));
    fs::write(&claude, fake.replace("time.sleep(2)", "time.sleep(120)")).unwrap();
    let started = Instant::now();
    let failure = setup.suggest("thử-chậm").unwrap_err();
    assert_eq!(failure.kind, "ai_timeout");
    assert!(failure.message.vi.contains("Thử lại"), "{}", failure.message.vi);
    assert!(started.elapsed() < Duration::from_secs(60), "phải dừng đúng hạn");

    // Mỗi lúc chỉ một yêu cầu; xong rồi thì nhờ tiếp được.
    let setup = Setup::new(Duration::from_secs(60));
    setup.suggest("").unwrap();
    thread::scope(|scope| {
        let slow = scope.spawn(|| setup.suggest("thử-chậm"));
        // Tới khi yêu cầu chậm đã tới AI.
        let started = Instant::now();
        while setup.calls().len() < 2 {
            assert!(started.elapsed() < Duration::from_secs(60), "yêu cầu chậm không chạy");
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(setup.suggest("").unwrap_err().kind, "busy");
        slow.join().unwrap().unwrap();
    });
    setup.suggest("").unwrap();
    assert_eq!(setup.calls().len(), 3);
}

#[test]
fn reason_follows_the_language() {
    let setup = Setup::new(Duration::from_secs(60));
    let ask = |lang| setup.service.suggest(&setup.photo(), &Params::default(), "", None, true, lang).unwrap().reason;
    assert!(ask(Lang::Vi).contains("Ảnh hơi tối"));
    assert!(ask(Lang::En).contains("a little dark"));
    let schema = setup.calls()[1]["args"].to_string();
    assert!(schema.contains("English") && !schema.contains("tiếng Việt"), "{schema}");
}

#[test]
fn suggests_films_from_all_camera_makers() {
    let setup = Setup::new(Duration::from_secs(60));
    let suggestion = setup.suggest("đường phố ricoh").unwrap();
    assert_eq!(suggestion.params.film, "ricoh-positive");

    let call = &setup.calls()[0];
    let text = call["text"].as_str().unwrap();
    for expected in [
        "Fujifilm · Provia",
        "Ricoh GR · Positive Film",
        "Leica · Monochrome",
        "Nikon · Rich Tone Portrait",
        "Sony · FL",
        "Canon · Monochrome",
    ] {
        assert!(text.contains(expected), "prompt thiếu {expected}");
    }
    let args: Vec<&str> = call["args"].as_array().unwrap().iter().map(|a| a.as_str().unwrap()).collect();
    let schema_str = args[args.iter().position(|a| *a == "--json-schema").unwrap() + 1];
    let schema: Value = serde_json::from_str(schema_str).unwrap();
    let allowed = schema["properties"]["film"]["enum"].as_array().unwrap();
    assert_eq!(allowed.len(), 1 + mau_phim_core::film::FILMS.len());
    for film in &mau_phim_core::film::FILMS {
        assert!(allowed.iter().any(|v| v.as_str() == Some(film.id)), "schema thiếu {}", film.id);
    }
}
