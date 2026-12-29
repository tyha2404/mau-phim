#!/usr/bin/env python3
"""`claude` giả cho test: ghi lại những gì nhận được vào calls.jsonl cạnh file này,
rồi trả lời theo từ khoá trong ý muốn. Không gọi mạng."""
import json, os, sys, time

message = json.loads(sys.stdin.readline())
content = message["message"]["content"]
text = "\n".join(part["text"] for part in content if part["type"] == "text")
images = [part["source"]["data"] for part in content if part["type"] == "image"]
secret = [name for name in os.environ if name.startswith(("ANTHROPIC_", "CLAUDE"))]
log = os.path.join(os.path.dirname(os.path.abspath(__file__)), "calls.jsonl")
with open(log, "a") as out:
    out.write(json.dumps({"args": sys.argv[1:], "env": secret, "text": text, "images": images}) + "\n")


def result(**fields):
    print(json.dumps({"type": "system", "subtype": "init"}))
    print(json.dumps({"type": "result", "is_error": False, **fields}), flush=True)


if "thử-đăng-nhập" in text:
    result(is_error=True, result="Invalid API key · Please run /login")
    sys.exit(1)
if "thử-hỏng" in text:
    print("không phải JSON")
    sys.exit(0)
if "thử-chậm" in text:
    time.sleep(2)
chosen_film = "ricoh-positive" if ("đường phố ricoh" in text or "thử-ricoh" in text) else "nostalgic-neg"
result(structured_output={
    "film": chosen_film, "strength": 80, "exposure": 0.4, "contrast": 0, "highlights": -30, "shadows": 25,
    "temperature": 20, "tint": 0, "saturation": 0, "grain": 15,
    "reason": "The photo is a little dark and cold, so I added light and some warmth."
    if "English" in text
    else "Ảnh hơi tối và lạnh, nên thêm sáng và chút ấm.",
})
