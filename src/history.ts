/** Các bước chỉnh của một ảnh. */
export type History<T> = { past: T[]; now: T; future: T[] };

const LIMIT = 200;

export const start = <T>(now: T): History<T> => ({ past: [], now, future: [] });

/** `sameMove`: vẫn trong một lần kéo thanh, nên không tạo thêm bước. */
export const change = <T>({ past, now }: History<T>, next: T, sameMove = false): History<T> => ({
  past: sameMove ? past : [...past, now].slice(-LIMIT),
  now: next,
  future: [],
});

export function undo<T>(history: History<T>): History<T> {
  const { past, now, future } = history;
  if (past.length === 0) return history;
  return { past: past.slice(0, -1), now: past[past.length - 1], future: [now, ...future] };
}

export function redo<T>(history: History<T>): History<T> {
  const { past, now, future } = history;
  if (future.length === 0) return history;
  return { past: [...past, now], now: future[0], future: future.slice(1) };
}
