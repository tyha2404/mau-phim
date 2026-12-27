import { defineConfig, devices } from "@playwright/test";

export default defineConfig({
  testDir: "e2e",
  timeout: 60_000,
  workers: 2,
  use: { ...devices["Desktop Safari"], baseURL: "http://localhost:1440", viewport: { width: 1440, height: 900 } },
  webServer: [
    { command: "npx vite", url: "http://localhost:1440", reuseExistingServer: false },
    {
      command: "cargo run --release -p mau-phim-service --bin dev-server -- 1441 e2e/fake-claude/claude",
      url: "http://127.0.0.1:1441/films",
      reuseExistingServer: false,
      timeout: 300_000,
    },
  ],
});
