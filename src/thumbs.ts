import { api } from "./api";

/** Ảnh thu nhỏ đọc cả file, nên chỉ làm vài ảnh một lúc; ảnh vừa hiện ra được làm trước. */
const LIMIT = 3;
const done = new Map<string, Promise<string>>();
const waiting: (() => void)[] = [];
let running = 0;

function next() {
  while (running < LIMIT && waiting.length > 0) {
    running += 1;
    waiting.pop()!();
  }
}

export function thumbnail(path: string): Promise<string> {
  const known = done.get(path);
  if (known) return known;
  const made = new Promise<string>((resolve, reject) => {
    waiting.push(() =>
      api
        .thumbnail(path)
        .then(resolve, reject)
        .finally(() => {
          running -= 1;
          next();
        }),
    );
  });
  done.set(path, made);
  // Lần sau thử lại, thay vì nhớ mãi lỗi.
  made.catch(() => done.delete(path));
  next();
  return made;
}
