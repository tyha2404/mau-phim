import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, test, type Page } from "@playwright/test";

// Cả hai test dùng chung một `claude` giả và một dev-server, mà mỗi lúc AI chỉ chạy một yêu cầu.
test.describe.configure({ mode: "serial" });

const log = "e2e/fake-claude/calls.jsonl";
const calls = () => (existsSync(log) ? readFileSync(log, "utf8").trim().split("\n") : []);
const slider = (page: Page, name: string) => page.getByRole("slider", { name, exact: true });
const askButton = (page: Page) => page.getByRole("button", { name: "AI chỉnh ảnh" });

async function open(page: Page) {
  rmSync(log, { force: true });
  const folder = mkdtempSync(join(tmpdir(), "mau-phim-"));
  for (const name of ["IMG_1.JPG", "IMG_2.JPG"]) copyFileSync("samples/m3.jpg", join(folder, name));
  await page.goto(`/?folder=${encodeURIComponent(folder)}`);
  await expect(page.getByRole("img", { name: "Ảnh đang chỉnh" })).toBeVisible();
}

test("AI moves the sliders", async ({ page }) => {
  await open(page);
  await slider(page, "Sáng").fill("-0.5");
  await page.getByRole("textbox", { name: "Bạn muốn ảnh trông thế nào?" }).fill("ấm, hoài cổ");
  await askButton(page).click();
  await expect(page.getByText("gửi tới Claude")).toBeVisible();
  await page.getByRole("button", { name: "Không gửi" }).click();
  await expect(page.getByText("gửi tới Claude")).toHaveCount(0);
  expect(calls()).toEqual([]);

  await askButton(page).click();
  await page.getByRole("button", { name: "Đồng ý và chỉnh" }).click();
  await expect(page.getByText("Ảnh hơi tối và lạnh, nên thêm sáng và chút ấm.")).toBeVisible();
  await expect(page.getByRole("radio", { name: "Nostalgic Negative" })).toBeChecked();
  await expect(slider(page, "Sáng")).toHaveValue("0.4");
  await expect(slider(page, "Ấm / lạnh")).toHaveValue("20");
  await expect(slider(page, "Sáng")).toHaveAccessibleDescription(/AI đã kéo từ −0,50/);
  await expect(page.getByText("AI đã chỉnh 3 thanh")).toBeVisible();
  expect(JSON.parse(calls()[0]).text).toContain("ấm, hoài cổ");

  // Sửa một thanh thì chỉ thanh đó đổi và hết dấu.
  await slider(page, "Sáng").fill("1");
  await expect(slider(page, "Sáng")).not.toHaveAccessibleDescription(/AI đã kéo/);
  await expect(slider(page, "Ấm / lạnh")).toHaveValue("20");
  await page.keyboard.press("Meta+z");
  await page.keyboard.press("Meta+z");
  await expect(slider(page, "Sáng")).toHaveValue("-0.5");
  await expect(page.getByRole("radio", { name: "Không phim" })).toBeChecked();

  // Đã đồng ý một lần thì không hỏi lại; lỗi thì thông số đang có giữ nguyên.
  await page.getByRole("textbox", { name: "Bạn muốn ảnh trông thế nào?" }).fill("thử-đăng-nhập");
  await askButton(page).click();
  await expect(page.getByRole("alert")).toContainText("đăng nhập");
  await expect(slider(page, "Sáng")).toHaveValue("-0.5");
});

test("a late answer goes to its own photo", async ({ page }) => {
  await open(page);
  await page.getByRole("textbox", { name: "Bạn muốn ảnh trông thế nào?" }).fill("thử-chậm");
  await askButton(page).click();
  await page.getByRole("button", { name: "Đồng ý và chỉnh" }).dblclick();
  await expect(page.getByRole("button", { name: "AI đang xem ảnh" })).toBeDisabled();
  await page.getByRole("option", { name: "IMG_2" }).click();
  await expect(page.getByRole("button", { name: "AI đang chỉnh IMG_1" })).toBeDisabled();
  await expect(askButton(page)).toBeEnabled({ timeout: 10_000 });
  await expect(slider(page, "Sáng")).toHaveValue("0");
  await expect(page.getByRole("radio", { name: "Không phim" })).toBeChecked();
  expect(calls()).toHaveLength(1);
  await page.getByRole("option", { name: "IMG_1" }).click();
  await expect(slider(page, "Sáng")).toHaveValue("0.4");
  await expect(page.getByRole("radio", { name: "Nostalgic Negative" })).toBeChecked();
});

test("the old slider position is remembered", async ({ page }) => {
  await open(page);
  await slider(page, "Sáng").fill("-0.5");
  await askButton(page).click();
  await page.getByRole("button", { name: "Đồng ý và chỉnh" }).click();
  await expect(slider(page, "Sáng")).toHaveAccessibleDescription(/AI đã kéo từ −0,50/);
  await expect(page.getByRole("button", { name: "Hoàn tác đề xuất" })).toBeVisible();
  await page.waitForTimeout(600);
  await page.reload();
  await expect(slider(page, "Sáng")).toHaveValue("0.4");
  await expect(slider(page, "Sáng")).toHaveAccessibleDescription(/AI đã kéo từ −0,50/);
});
