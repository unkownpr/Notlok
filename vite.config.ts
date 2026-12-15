import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  // Keeps Rust errors readable: `tauri dev` prints them to the same terminal.
  clearScreen: false,
  // `tauri dev` expects the page on this exact port.
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
  // The oldest webviews the app runs in: WebView2 and the WKWebView of macOS 13.
  build: { target: ["chrome105", "safari16"] },
  test: { environment: "jsdom", include: ["tests/**/*.test.{ts,tsx}"] },
});
