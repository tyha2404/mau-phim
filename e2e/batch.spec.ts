import { copyFileSync, mkdtempSync, readdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, test } from "@playwright/test";

test("edits a whole set", async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 640 });
  const folder = mkdtempSync(join(tmpdir(), "mau-phim-"));
  const out = mkdtempSync(join(tmpdir(), "xuất "));
  for (const n of [1, 2, 3]) copyFileSync("samples/m3.jpg", join(folder, `IMG_${n}.JPG`));
  writeFileSync(join(folder, "IMG_4.JPG"), "không phải ảnh");
  const option = (n: number) => page.getByRole("option", { name: `IMG_${n}` });
  const button = (name: string) => page.getByRole("button", { name });
  await page.goto(`/?folder=${encodeURIComponent(folder)}&out=${encodeURIComponent(out)}`);
  await page.getByRole("radio", { name: "Velvia" }).click();

  await button("Chọn nhiều ảnh").click();
  await expect(page.getByText("Đã chọn 1 ảnh")).toBeVisible();
  await option(2).click();
  await option(4).click({ modifiers: ["Shift"] });
  await expect(page.getByText("Đã chọn 4 ảnh")).toBeVisible();
  await option(3).click();
  await expect(option(3)).toHaveAttribute("aria-selected", "false");
  await option(3).click();
  await button("Áp kiểu này cho 3 ảnh").click();
  await expect(page.getByText("Đã áp cho 3 ảnh")).toBeVisible();

  await expect(button("Xuất 4 ảnh")).toBeInViewport({ ratio: 1 });
  await button("Xuất 4 ảnh").click();
  await expect(page.getByRole("progressbar")).toBeVisible();
  await expect(page.getByText("Đã xuất 3 ảnh")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByRole("alert")).toContainText("IMG_4");
  expect(readdirSync(out).sort()).toEqual(["IMG_1.jpg", "IMG_2.jpg", "IMG_3.jpg"]);

  await button("Xuất 4 ảnh").click();
  await button("Dừng").click();
  await expect(page.getByText(/Đã dừng/)).toBeVisible({ timeout: 20_000 });
  expect(readdirSync(out).length).toBeLessThan(6);

  await button("Thôi chọn").click();
  await option(2).click();
  await expect(page.getByRole("radio", { name: "Velvia" })).toBeChecked();
  await expect(page.getByRole("img", { name: "Ảnh đang chỉnh" })).toBeVisible();
  await page.keyboard.press("Meta+z");
  await expect(page.getByRole("radio", { name: "Không phim" })).toBeChecked();
});
