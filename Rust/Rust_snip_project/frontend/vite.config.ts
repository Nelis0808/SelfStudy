// Build tool configuration (Vite). `vitest/config` is Vite's config plus a `test` section.
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  server: {
    port: 5173,
    // In development the browser talks to Vite (port 5173). Any request starting
    // with /api is forwarded to the Rust backend, so the frontend code can just
    // call "/api/..." and there are no CORS problems.
    proxy: {
      "/api": "http://localhost:3000",
    },
  },
  test: {
    environment: "node",
  },
});
