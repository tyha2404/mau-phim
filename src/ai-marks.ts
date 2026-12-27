import type { Params } from "./params";

/** Thanh nào AI đã kéo, kèm vị trí trước đó của nó. */
export type Marks = Partial<Record<Exclude<keyof Params, "film">, number>>;

/** Một thanh hết là của AI ngay khi người dùng kéo nó đi chỗ khác. */
export function marks(before: Params, suggested: Params, now: Params): Marks {
  const found: Marks = {};
  for (const key of Object.keys(before) as (keyof Params)[]) {
    if (key !== "film" && suggested[key] !== before[key] && now[key] === suggested[key]) found[key] = before[key];
  }
  return found;
}
