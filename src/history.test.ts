import { expect, test } from "vitest";
import { change, redo, start, undo } from "./history";

test("undoes a reset", () => {
  let h = start(0);
  h = change(h, 1);
  // Một lần kéo thanh sinh ra nhiều giá trị nhưng chỉ là một bước.
  h = change(h, 2);
  h = change(h, 3, true);
  h = change(h, 4, true);
  h = change(h, 0);
  expect(h.now).toBe(0);
  h = undo(h);
  expect(h.now).toBe(4);
  h = undo(h);
  expect(h.now).toBe(1);
  h = redo(h);
  expect(h.now).toBe(4);
  h = change(undo(h), 9);
  expect(redo(h).now).toBe(9);
  h = undo(undo(undo(undo(h))));
  expect(h.now).toBe(0);
  expect(undo(h)).toBe(h);
});
