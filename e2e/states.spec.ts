import { copyFileSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, test } from "@playwright/test";

const temp = () => mkdtempSync(join(tmpdir(), "mau-phim-"));
const open = (folder: string) => `/?folder=${encodeURIComponent(folder)}`;

test("empty folder says what to do", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Mở một thư mục ảnh" })).toBeVisible();

  const full = temp();
  copyFileSync("samples/m3.jpg", join(full, "IMG_0002.jpg"));
  await page.goto(open(temp()));
  await expect(page.getByText("Thư mục này chưa có ảnh CR2 hoặc JPEG")).toBeVisible();
  page.once("dialog", (dialog) => dialog.accept(full));
  await page.getByRole("button", { name: "Chọn thư mục khác" }).click();
  await expect(page.getByRole("option", { name: "IMG_0002" })).toBeVisible();
});

test("a missing folder can be retried", async ({ page }) => {
  const folder = join(temp(), "thẻ nhớ");
  await page.goto(open(folder));
  await expect(page.getByRole("alert")).toContainText("Không tìm thấy");
  mkdirSync(folder);
  copyFileSync("samples/m3.jpg", join(folder, "IMG_0003.jpg"));
  await page.getByRole("button", { name: "Thử lại" }).click();
  await expect(page.getByRole("option", { name: "IMG_0003" })).toBeVisible();
});

test("a broken photo does not block the others", async ({ page }) => {
  const folder = temp();
  writeFileSync(join(folder, "A_hỏng.CR2"), "khong phai anh");
  copyFileSync("samples/m3.jpg", join(folder, "IMG_0004.jpg"));
  await page.goto(open(folder));
  await expect(page.getByRole("alert")).toContainText("Không đọc được ảnh này");
  await expect(page.getByRole("button", { name: "Xuất ảnh" })).toBeDisabled();
  await page.keyboard.press("ArrowRight");
  await expect(page.getByRole("img", { name: "Ảnh đang chỉnh" })).toBeVisible();
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("the smallest window keeps the photo and the main buttons", async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 640 });
  const folder = temp();
  copyFileSync("samples/m3.jpg", join(folder, "Một cái tên file rất dài không có chỗ xuống dòng_IMG_0005_bản_cuối.jpg"));
  await page.goto(open(folder));
  const photo = page.getByRole("img", { name: "Ảnh đang chỉnh" });
  await expect(photo).toBeInViewport({ ratio: 1 });
  expect((await photo.boundingBox())!.width).toBeGreaterThan(400);
  await expect(page.getByRole("button", { name: "Xuất ảnh" })).toBeInViewport({ ratio: 1 });
  await expect(page.getByRole("button", { name: "Ảnh gốc" })).toBeInViewport({ ratio: 1 });
  for (const film of ["Provia", "Acros"]) await expect(page.getByText(film, { exact: true })).toBeInViewport({ ratio: 1 });
  // Tên màu phim không được bị cắt, ở cả cửa sổ nhỏ nhất lẫn cửa sổ thường.
  for (const width of [960, 1440]) {
    await page.setViewportSize({ width, height: 640 });
    const name = page.getByText("Nostalgic Negative", { exact: true });
    expect(await name.evaluate((e) => e.scrollHeight <= e.clientHeight && e.scrollWidth <= e.clientWidth)).toBe(true);
  }
  await page.setViewportSize({ width: 960, height: 640 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(960);
});
