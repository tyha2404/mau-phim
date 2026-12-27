import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { Edit } from "./api";
import { DEFAULTS, isEdited } from "./params";
import { createSaver } from "./saver";

const edit = (exposure: number): Edit => ({ version: 1, params: { ...DEFAULTS, exposure } });

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

test("saves the last change once, in order", async () => {
  const saved: [string, number][] = [];
  let finish = () => {};
  const slow = () => new Promise<void>((done) => (finish = done));
  const saver = createSaver(
    async (path, { params }) => {
      saved.push([path, params.exposure]);
      if (saved.length === 1) await slow();
    },
    () => {},
  );
  saver.queue("a", edit(1));
  saver.queue("a", edit(2));
  await vi.advanceTimersByTimeAsync(299);
  expect(saved).toEqual([]);
  await vi.advanceTimersByTimeAsync(1);
  expect(saved).toEqual([["a", 2]]);

  // Lần ghi trước chưa xong thì bản mới phải đợi, để không bị bản cũ đè.
  saver.queue("a", edit(3));
  saver.queue("b", edit(4));
  const flushed = saver.flush();
  await vi.advanceTimersByTimeAsync(1000);
  expect(saved).toHaveLength(1);
  finish();
  await flushed;
  expect(saved.slice(1)).toEqual([["a", 3], ["b", 4]]);
});

test("reports a failed save and goes on", async () => {
  const reports: [string, unknown][] = [];
  const saver = createSaver(
    async (path) => {
      if (path === "a") throw "locked";
    },
    (path, error) => reports.push([path, error]),
  );
  saver.queue("a", edit(1));
  saver.queue("b", edit(1));
  await saver.flush();
  expect(reports).toEqual([["a", "locked"], ["b", null]]);
});

test("strength alone is not an edit", () => {
  expect(isEdited(DEFAULTS)).toBe(false);
  expect(isEdited({ ...DEFAULTS, strength: 40 })).toBe(false);
  expect(isEdited({ ...DEFAULTS, film: "velvia" })).toBe(true);
  expect(isEdited({ ...DEFAULTS, grain: 1 })).toBe(true);
});

test("tries a failed save again", async () => {
  let locked = true;
  const saved: [string, number][] = [];
  const saver = createSaver(
    async (path, { params }) => {
      if (locked) throw "locked";
      saved.push([path, params.exposure]);
    },
    () => {},
  );
  saver.queue("a", edit(1));
  await saver.flush();
  locked = false;
  await saver.flush();
  await saver.flush();
  expect(saved).toEqual([["a", 1]]);
});
