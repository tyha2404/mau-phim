import { chmodSync, copyFileSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, test, type Page } from "@playwright/test";

const slider = (page: Page, name: string) => page.getByRole("slider", { name, exact: true });
const option = (page: Page, n: number) => page.getByRole("option", { name: `IMG_${n}` });
const photo = (page: Page) => page.getByRole("img", { name: "Ảnh đang chỉnh" });

function folderWith(count: number) {
  const folder = mkdtempSync(join(tmpdir(), "mau-phim-"));
  for (let n = 1; n <= count; n++) copyFileSync("samples/m3.jpg", join(folder, `IMG_${n}.JPG`));
  return folder;
}

test("retry stays on the same photo", async ({ page }) => {
  const folder = folderWith(1);
  writeFileSync(join(folder, "IMG_2.JPG"), "chép dở");
  await page.goto(`/?folder=${encodeURIComponent(folder)}`);
  await expect(photo(page)).toBeVisible();
  await option(page, 2).click();
  await expect(page.getByRole("alert")).toContainText("IMG_2");
  copyFileSync("samples/m3.jpg", join(folder, "IMG_2.JPG"));
  await page.getByRole("button", { name: "Thử lại" }).click();
  await expect(photo(page)).toBeVisible();
  await expect(option(page, 2)).toHaveAttribute("aria-selected", "true");
  await expect(option(page, 2)).not.toContainText("Không đọc được");
});

test("an unsaved photo is named until it is saved", async ({ page }) => {
  const folder = folderWith(2);
  await page.goto(`/?folder=${encodeURIComponent(folder)}`);
  await expect(photo(page)).toBeVisible();
  chmodSync(folder, 0o555);
  await slider(page, "Sáng").fill("1");
  await expect(page.getByRole("alert")).toContainText("Chưa lưu được bản chỉnh");
  await option(page, 2).click();
  await expect(photo(page)).toBeVisible();
  await expect(page.getByRole("alert")).toContainText("IMG_1");
  chmodSync(folder, 0o755);
  await page.getByRole("button", { name: "Lưu lại" }).click();
  await expect(page.getByRole("alert")).toHaveCount(0);
  await page.reload();
  await expect(slider(page, "Sáng")).toHaveValue("1");
});

test("the strip keeps the keyboard focus on the open photo", async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 640 });
  await page.goto(`/?folder=${encodeURIComponent(folderWith(3))}`);
  await option(page, 1).click();
  await page.keyboard.press("ArrowRight");
  await expect(option(page, 2)).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(option(page, 3)).toBeFocused();
  await expect(option(page, 3)).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("ArrowUp");
  await expect(option(page, 2)).toBeFocused();
});
