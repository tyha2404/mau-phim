import { expect, test } from "vitest";
import { createRenderQueue } from "./render-queue";

const settle = () => new Promise((done) => setTimeout(done));

test("keeps the latest render", async () => {
  const started: number[] = [];
  const shown: number[] = [];
  const failed: unknown[] = [];
  const finish: { ok: () => void; bad: () => void }[] = [];
  const queue = createRenderQueue(
    (n: number) => {
      started.push(n);
      return new Promise<number>((ok, bad) => finish.push({ ok: () => ok(n), bad: () => bad(n) }));
    },
    (n) => shown.push(n),
    (error) => failed.push(error),
  );

  for (const n of [1, 2, 3, 4]) queue.request(n);
  expect(started).toEqual([1]);
  finish[0].ok();
  await settle();
  expect(started).toEqual([1, 4]);
  finish[1].ok();
  await settle();
  expect(shown).toEqual([1, 4]);

  // Một lần hỏng không làm kẹt hàng đợi.
  queue.request(5);
  queue.request(6);
  finish[2].bad();
  await settle();
  expect(failed).toEqual([5]);
  expect(started.at(-1)).toBe(6);

  // Đổi sang ảnh khác: kết quả của ảnh cũ không được hiện, ảnh mới không phải chờ.
  queue.clear();
  queue.request(7);
  expect(started.at(-1)).toBe(7);
  finish[4].ok();
  finish[3].ok();
  await settle();
  expect(shown).toEqual([1, 4, 7]);
});
