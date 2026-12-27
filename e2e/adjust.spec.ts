import { chmodSync, copyFileSync, existsSync, mkdtempSync, readdirSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, test, type Page } from "@playwright/test";

const folderWithPhotos = () => {
  const folder = mkdtempSync(join(tmpdir(), "mau-phim-"));
  for (const name of ["IMG_1.JPG", "IMG_2.JPG"]) copyFileSync("samples/m3.jpg", join(folder, name));
  return folder;
};
const photo = (page: Page) => page.getByRole("img", { name: "Ảnh đang chỉnh" });
const slider = (page: Page, name: string) => page.getByRole("slider", { name, exact: true });

async function open(page: Page, folder: string, extra = "") {
  await page.goto(`/?folder=${encodeURIComponent(folder)}${extra}`);
  await expect(photo(page)).toBeVisible();
}

test("edits are still there", async ({ page }) => {
  const folder = folderWithPhotos();
  await open(page, folder);
  const plain = await photo(page).getAttribute("src");
  await slider(page, "Sáng").fill("1");
  await expect(photo(page)).not.toHaveAttribute("src", plain!);
  await page.getByRole("radio", { name: "Velvia" }).click();
  // Đổi ảnh ngay sau khi chỉnh thì bản chỉnh vẫn phải được lưu.
  await page.getByRole("option", { name: "IMG_2" }).click();
  await expect(slider(page, "Sáng")).toHaveValue("0");
  const saved = join(folder, ".mauphim", "IMG_1.JPG.json");
  await expect.poll(() => existsSync(saved) && JSON.parse(readFileSync(saved, "utf8")).params.film).toBe("velvia");

  await open(page, folder);
  await expect(slider(page, "Sáng")).toHaveValue("1");
  await expect(page.getByRole("radio", { name: "Velvia" })).toBeChecked();

  await page.getByRole("button", { name: "Đặt lại" }).click();
  await expect(slider(page, "Sáng")).toHaveValue("0");
  await page.keyboard.press("Meta+z");
  await expect(slider(page, "Sáng")).toHaveValue("1");
  await page.keyboard.press("Meta+Shift+z");
  await expect(slider(page, "Sáng")).toHaveValue("0");
  await page.getByRole("button", { name: "Hoàn tác" }).click();
  await expect(slider(page, "Sáng")).toHaveValue("1");
});

test("keeps it simple for beginners", async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 640 });
  const folder = folderWithPhotos();
  const out = mkdtempSync(join(tmpdir(), "xuất "));
  await open(page, folder, `&out=${encodeURIComponent(out)}`);
  for (const name of ["Cường độ", "Sáng", "Ấm / lạnh"]) await expect(slider(page, name)).toBeVisible();
  await expect(page.getByRole("slider")).toHaveCount(3);
  await expect(page.getByRole("button", { name: "Xuất ảnh" })).toBeInViewport({ ratio: 1 });
  await page.getByText("Nâng cao").click();
  for (const name of ["Tương phản", "Vùng sáng", "Vùng tối", "Xanh lá / hồng", "Độ đậm màu", "Hạt phim"]) {
    await slider(page, name).scrollIntoViewIfNeeded();
    await expect(slider(page, name)).toHaveAccessibleDescription(/\S+ \S+ \S+/);
  }
  await expect(page.getByRole("button", { name: "Xuất ảnh" })).toBeInViewport({ ratio: 1 });

  // Thẻ nhớ bị khoá: báo ngay, vẫn chỉnh và xuất ra chỗ khác được.
  chmodSync(folder, 0o555);
  await slider(page, "Sáng").fill("0.5");
  await expect(page.getByRole("alert")).toContainText("Chưa lưu được bản chỉnh");
  await expect(slider(page, "Sáng")).toHaveValue("0.5");
  await page.getByRole("button", { name: "Xuất ảnh" }).click();
  await expect(page.getByText("Đã xuất IMG_1.jpg")).toBeVisible();
  chmodSync(folder, 0o755);
  expect(readdirSync(out)).toEqual(["IMG_1.jpg"]);
});
