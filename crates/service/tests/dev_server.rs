use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpStream},
    process::{Child, Command, Stdio},
};

use serde_json::{Value, json};

struct Server(Child, SocketAddr);

impl Server {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_dev-server")).arg("0").stdout(Stdio::piped()).spawn().unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap()).read_line(&mut line).unwrap();
        let address = line.trim().strip_prefix("http://").and_then(|a| a.parse().ok());
        Self(child, address.unwrap_or_else(|| panic!("không có địa chỉ: {line:?}")))
    }

    fn send(&self, head: &str, body: &str) -> (u16, Vec<u8>) {
        let mut stream = TcpStream::connect(self.1).unwrap();
        write!(stream, "{head} HTTP/1.0\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).unwrap();
        let split = answer.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let status = String::from_utf8_lossy(&answer[9..12]).parse().unwrap();
        (status, answer[split + 4..].to_vec())
    }

    fn post(&self, command: &str, args: Value) -> (u16, Vec<u8>) {
        self.send(&format!("POST /{command}"), &args.to_string())
    }

    fn json(&self, command: &str, args: Value) -> Value {
        let (status, body) = self.post(command, args);
        assert_eq!(status, 200, "{command}: {}", String::from_utf8_lossy(&body));
        serde_json::from_slice(&body).unwrap()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn dev_server_answers_locally() {
    let server = Server::start();
    assert!(server.1.ip().is_loopback());

    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("IMG_1.CR2");
    fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/m3.CR2"), &photo)
        .expect("chạy scripts/fetch-sample.sh");

    let films = server.json("films", json!({}));
    assert_eq!(films.as_array().unwrap().len(), 9);
    assert_eq!(films[3]["name"], "Classic Chrome");
    let list = server.json("list_folder", json!({"folder": dir.path()}));
    assert_eq!(list, json!([{"path": photo, "name": "IMG_1.CR2", "edited": false}]));
    let opened = server.json("open_photo", json!({"path": photo}));
    assert_eq!((&opened["width"], &opened["height"]), (&json!(6000), &json!(4000)));
    assert_eq!((&opened["camera"], &opened["taken"]), (&json!("Canon EOS M3"), &json!("2017-01-20 17:34:55")));

    for draft in [true, false] {
        let args = json!({"path": photo, "params": {"film": "acros"}, "draft": draft});
        let (status, jpeg) = server.post("render", args);
        assert_eq!((status, &jpeg[..2]), (200, &[0xff, 0xd8][..]));
    }
    let small = json!({"path": photo, "params": {}, "draft": true, "size": 200});
    let (_, jpeg) = server.post("render", small);
    // Khung SOF0 của JPEG: chiều cao rồi chiều rộng.
    let at = jpeg.windows(2).position(|w| w == [0xff, 0xc0]).unwrap();
    assert_eq!(u16::from_be_bytes([jpeg[at + 7], jpeg[at + 8]]), 200);
    let (status, body) = server.post("open_photo", json!({"path": dir.path().join("none.jpg")}));
    assert_eq!(status, 400);
    assert_eq!(serde_json::from_slice::<Value>(&body).unwrap()["kind"], "not_found");

    // Một trang web lạ có thể gửi POST tới localhost, nhưng luôn kèm Origin của nó.
    let foreign = "POST /films HTTP/1.0\r\nOrigin: https://example.com";
    let mut stream = TcpStream::connect(server.1).unwrap();
    write!(stream, "{foreign}\r\nContent-Length: 2\r\n\r\n{{}}").unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    assert!(answer.contains(" 403 "), "{answer}");
}
