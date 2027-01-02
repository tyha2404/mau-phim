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


# Hỏi độ nét: trả lời theo sharpness.json cạnh file này ({"say": [...], "fail": "login"|"short"|"slow"}).
if "ĐỘ NÉT" in text:
    try:
        with open(os.path.join(os.path.dirname(log), "sharpness.json")) as file:
            wanted = json.load(file)
    except FileNotFoundError:
        wanted = {}
    if wanted.get("fail") == "login":
        result(is_error=True, result="Please run /login")
        sys.exit(1)
    if wanted.get("fail") == "slow":
        time.sleep(2)
    say = wanted.get("say", ["sharp"])
    photos = [{"verdict": say[i % len(say)], "why": f"vì ảnh {i + 1}"} for i in range(len(images))]
    result(structured_output={"photos": photos[:-1] if wanted.get("fail") == "short" else photos})
    sys.exit(0)

if "thử-đăng-nhập" in text:
    result(is_error=True, result="Invalid API key · Please run /login")
    sys.exit(1)
if "thử-hỏng" in text:
    print("không phải JSON")
    sys.exit(0)
review = "XEM LẠI" in text
if review and "thử-xem-lại-hỏng" in text:
    print("không phải JSON")
    sys.exit(0)
if "thử-chậm" in text or (review and "thử-xem-chậm" in text):
    time.sleep(2)
chosen_film = "ricoh-positive" if ("đường phố ricoh" in text or "thử-ricoh" in text) else "nostalgic-neg"
answer = {
    "film": chosen_film, "strength": 80, "exposure": 0.4, "contrast": 0, "highlights": -30, "shadows": 25,
    "temperature": 20, "tint": 0, "saturation": 0, "grain": 15,
    "reason": "The photo is a little dark and cold, so I added light and some warmth."
    if "English" in text
    else "Ảnh hơi tối và lạnh, nên thêm sáng và chút ấm.",
}
# Xem lại: mặc định ưng ý (trả y nguyên); "thử-sửa" sửa một lần, "thử-lặp" lần nào cũng sửa.
if review and "thử-sửa" in text:
    answer["exposure"] = 0.2
if "thử-lặp" in text:
    with open(log) as calls:
        answer["exposure"] = len(calls.readlines()) / 10
if "thử-đủ" in text:
    answer.update(clarity=20, mixer={"orange": {"depth": -10}}, curves={"all": [[0, 0], [0.5, 0.6], [1, 1]]})
if "Ấm hơn" in text:
    answer["temperature"] = 35
result(structured_output=answer)
