import type { Edit } from "./api";

export type Saver = { queue: (path: string, edit: Edit) => void; flush: () => Promise<void> };

/** Tự lưu: gom các thay đổi liên tiếp, và ghi lần lượt để bản mới không bị bản cũ đè. */
export function createSaver(
  save: (path: string, edit: Edit) => Promise<unknown>,
  report: (path: string, error: unknown | null) => void,
): Saver {
  const waiting = new Map<string, Edit>();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let writing = Promise.resolve();

  async function writeAll() {
    for (const [path, edit] of [...waiting]) {
      waiting.delete(path);
      try {
        await save(path, edit);
        report(path, null);
      } catch (error) {
        // Giữ lại để lần sau ghi tiếp, trừ khi đã có bản mới hơn.
        if (!waiting.has(path)) waiting.set(path, edit);
        report(path, error);
      }
    }
  }

  const flush = () => {
    clearTimeout(timer);
    writing = writing.then(writeAll);
    return writing;
  };

  return {
    queue(path, edit) {
      waiting.set(path, edit);
      clearTimeout(timer);
      timer = setTimeout(flush, 300);
    },
    flush,
  };
}
