import tailwindcss from "@tailwindcss/vite";
import { tanstackRouter } from "@tanstack/router-plugin/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

const apiProxyTarget =
  process.env.VITE_API_PROXY_TARGET ??
  `http://127.0.0.1:${process.env.API_PORT ?? "3000"}`;

const proxy = {
  "/health": {
    target: apiProxyTarget,
    changeOrigin: false,
  },
  "/api": {
    target: apiProxyTarget,
    changeOrigin: false,
  },
};

export default defineConfig({
  plugins: [
    tanstackRouter({
      target: "react",
      autoCodeSplitting: true,
    }),
    react(),
    tailwindcss(),
  ],
  server: {
    host: "127.0.0.1",
    port: Number(process.env.WEB_PORT ?? "5173"),
    strictPort: false,
    proxy,
  },
  preview: {
    host: "127.0.0.1",
    port: Number(process.env.WEB_PREVIEW_PORT ?? "4173"),
    strictPort: false,
    allowedHosts: ["localhost", "127.0.0.1", "host.docker.internal"],
    proxy,
  },
});
