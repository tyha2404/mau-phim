import { copyFileSync, mkdtempSync, readdirSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, test } from "@playwright/test";

test("picks a film and exports", async ({ page }) => {
  const folder = mkdtempSync(join(tmpdir(), "ảnh thử "));
  const out = mkdtempSync(join(tmpdir(), "xuất "));
  copyFileSync("samples/m3.CR2", join(folder, "IMG_0001.CR2"));
  await page.goto(`/?folder=${encodeURIComponent(folder)}&out=${encodeURIComponent(out)}`);

  await page.getByRole("option", { name: "IMG_0001" }).click();
  const photo = page.getByRole("img", { name: "Ảnh đang chỉnh" });
  await expect(photo).toBeVisible();
  const plain = await photo.getAttribute("src");

  const film = page.getByRole("radio", { name: "Classic Chrome" });
  await film.click();
  await expect(film).toBeChecked();
  await expect(photo).not.toHaveAttribute("src", plain!);
  const edited = await photo.getAttribute("src");

  await page.getByRole("button", { name: "Ảnh gốc" }).hover();
  await page.mouse.down();
  await expect(photo).not.toHaveAttribute("src", edited!);
  await page.mouse.up();
  await expect(photo).toHaveAttribute("src", edited!);

  await page.getByRole("button", { name: "Xuất ảnh" }).click();
  await expect(page.getByText("Đã xuất IMG_0001.jpg")).toBeVisible();
  expect(readdirSync(out)).toEqual(["IMG_0001.jpg"]);
  expect(readFileSync(join(out, "IMG_0001.jpg")).subarray(0, 2)).toEqual(Buffer.from([0xff, 0xd8]));
});
