import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";

// The browser refuses anything that isn't part of this app, so no answer can be sent anywhere.
// Development needs looser rules, because Vite reloads changed code through a connection.
const POLICY = [
  "default-src 'none'",
  "script-src 'self' 'wasm-unsafe-eval'",
  "worker-src 'self'",
  "style-src 'self'",
  "img-src 'self'",
  "connect-src 'self'",
  "base-uri 'none'",
  "form-action 'none'",
].join("; ");

const policy: Plugin = {
  name: "content-security-policy",
  apply: "build",
  transformIndexHtml: () => [
    {
      tag: "meta",
      attrs: { "http-equiv": "Content-Security-Policy", content: POLICY },
      injectTo: "head-prepend",
    },
  ],
};

export default defineConfig({
  // Relative, so that the built app works from any folder.
  base: "./",
  plugins: [react(), policy],
  worker: { format: "es" },
  build: { target: "es2023", assetsInlineLimit: 0, modulePreload: { polyfill: false } },
  // Not `localhost`, which can mean only IPv6. VS Code forwards ports from a container over IPv4.
  server: { host: "127.0.0.1", port: 5173, strictPort: true, fs: { allow: [".", "../forms-src"] } },
  preview: { host: "127.0.0.1", port: 4173, strictPort: true },
});
