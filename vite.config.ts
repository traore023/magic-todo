/// <reference types="vitest/config" />
import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

const host = process.env.TAURI_DEV_HOST;
const root = import.meta.dirname;

// One HTML entry per window: bubble, panel, settings and the break screen.
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  resolve: {
    alias: { $lib: `${root}/src/lib` },
  },
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  build: {
    target: "es2022",
    rollupOptions: {
      input: {
        bubble: `${root}/bubble.html`,
        panel: `${root}/panel.html`,
        settings: `${root}/settings.html`,
        break: `${root}/break.html`,
      },
    },
  },
  test: {
    include: ["src/**/*.test.ts"],
  },
});
