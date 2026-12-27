import { expect, test } from "vitest";
import { marks } from "./ai-marks";
import { DEFAULTS } from "./params";

test("marks what AI moved", () => {
  const before = { ...DEFAULTS, exposure: 0.2, grain: 10 };
  const suggested = { ...DEFAULTS, film: "astia", exposure: 0.8, shadows: 30, grain: 10 };
  // Mỗi dấu nhớ vị trí cũ của thanh.
  expect(marks(before, suggested, suggested)).toEqual({ exposure: 0.2, shadows: 0 });
  // Người dùng sửa một thanh: thanh đó hết là của AI, các thanh khác giữ nguyên.
  expect(marks(before, suggested, { ...suggested, exposure: 1 })).toEqual({ shadows: 0 });
  expect(marks(before, suggested, before)).toEqual({});
});
