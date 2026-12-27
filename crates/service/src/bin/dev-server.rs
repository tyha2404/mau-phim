//! Các lệnh của app qua HTTP, chỉ ở máy này, cho e2e test và khi phát triển giao diện.

use std::{path::Path, sync::Arc, thread, time::Duration};

use mau_phim_service::{Reply, Service};
use serde_json::{Value, json};
use tiny_http::{Header, Request, Response, Server};

fn main() {
    let port = std::env::args().nth(1).unwrap_or_else(|| "1441".into());
    let server = Arc::new(Server::http(format!("127.0.0.1:{port}")).expect("không mở được cổng"));
    println!("http://{}", server.server_addr());
    // Tham số thứ hai: một `claude` khác, để test không gọi AI thật.
    let service = match std::env::args().nth(2) {
        Some(claude) => {
            let claude = Path::new(&claude).canonicalize().expect("không thấy claude thay thế");
            Service::with_claude(claude, Duration::from_secs(20))
        }
        None => Service::default(),
    };
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let (server, service) = (server.clone(), service.clone());
            thread::spawn(move || server.incoming_requests().for_each(|request| answer(&service, request)))
        })
        .collect();
    workers.into_iter().for_each(|worker| worker.join().expect("luồng trả lời"));
}

fn answer(service: &Service, mut request: Request) {
    // Trang web lạ mở trong trình duyệt cũng gửi được tới localhost: chỉ nhận trang của chính máy này.
    let foreign = request.headers().iter().any(|h| {
        h.field.equiv("Origin")
            && !["http://localhost:", "http://127.0.0.1:"].iter().any(|o| h.value.as_str().starts_with(o))
    });
    let mut body = String::new();
    let (status, kind, bytes) = if foreign {
        (403, "text/plain", b"forbidden".to_vec())
    } else if request.as_reader().read_to_string(&mut body).is_err() {
        (400, "text/plain", b"bad request".to_vec())
    } else {
        let args = serde_json::from_str(&body).unwrap_or(Value::Null);
        match service.call(request.url().trim_start_matches('/'), args) {
            Ok(Reply::Json(value)) => (200, "application/json", value.to_string().into_bytes()),
            Ok(Reply::Jpeg(bytes)) => (200, "image/jpeg", bytes),
            Err(failure) => (400, "application/json", json!(failure).to_string().into_bytes()),
        }
    };
    let header = Header::from_bytes("Content-Type", kind).expect("tiêu đề hợp lệ");
    let _ = request.respond(Response::from_data(bytes).with_status_code(status).with_header(header));
}
