import react from "@vitejs/plugin-react";
import path from "path";
import process from "process";
import { defineConfig } from "vite";

const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(() => ({
    plugins: [react()],

    // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
    //
    // 1. prevent Vite from obscuring rust errors
    clearScreen: false,
    // 2. tauri expects a fixed port, fail if that port is not available
    server: {
        port: 1420,
        strictPort: true,
        host: host || false,
        hmr: host ? { host, port: 1421, protocol: "ws" } : undefined,
        // 3. tell Vite to ignore watching `src-tauri`
        watch: { ignored: ["**/src-tauri/**"] },
    },
    resolve: { alias: { "@": path.resolve(import.meta.url, "/src") } },
}));
