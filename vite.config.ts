import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  server: {
    port: 1440,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**"] },
    // Ngoài app (test và phát triển), các lệnh đi qua dev-server.
    proxy: { "/api": { target: "http://127.0.0.1:1441", rewrite: (path) => path.replace(/^\/api/, "") } },
  },
  test: { include: ["src/**/*.test.ts"] },
});
