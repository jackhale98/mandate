import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";
import { VitePWA } from "vite-plugin-pwa";
import { appPolicy, cspMeta } from "./csp.ts";

// One variable controls the deploy base path (DEC-064):
//   GitHub Pages project site: /mandate/   (default)
//   Custom domain / Cloudflare: /
// The landing page is served at the base and the game at <base>play/ (DEC-083).
// The landing page is a separate build (landing/vite.config.ts) into dist/.
const site = process.env.MANDATE_BASE ?? "/mandate/";
const base = `${site}play/`;

export default defineConfig({
  base,
  define: { __APP_VERSION__: JSON.stringify(process.env.npm_package_version ?? "dev") },
  plugins: [
    react(),
    cspMeta(appPolicy),
    VitePWA({
      // "prompt": a new build waits until the player taps Reload (UpdatePrompt),
      // so it never replaces the code under a running turn. "autoUpdate" would
      // skip the prompt and reload the page by itself.
      registerType: "prompt",
      injectRegister: false,
      manifest: {
        // Before DEC-083 the app's id was its start_url, the site base. Keeping
        // it lets browsers that update installed apps move an existing install
        // to play/ instead of treating this as a different app.
        id: site,
        name: "Mandate",
        short_name: "Mandate",
        description: "A political career roguelike.",
        start_url: base,
        scope: base,
        display: "standalone",
        orientation: "any",
        background_color: "#11131a",
        theme_color: "#11131a",
        icons: [
          { src: "icons/icon-192.png", sizes: "192x192", type: "image/png" },
          { src: "icons/icon-512.png", sizes: "512x512", type: "image/png" },
          { src: "icons/icon-maskable-512.png", sizes: "512x512", type: "image/png", purpose: "maskable" },
        ],
      },
      workbox: {
        globPatterns: ["**/*.{js,css,html,wasm,png,svg,woff2}"],
        // A size guard: the engine (WASM, names stripped) must be precached for offline play.
        // 9.23 MB raw (2.26 MB gzipped) after the size pass of 2026-11-25 (M6_CHECKLIST note 28);
        // 10.35 MB (2.55 MB gzipped) when it was merged on 2026-12-01, the features of the five days
        // between (the pack's text alone grew 292 KB) shipping with it, so the budget went from 9.25 to
        // 10.25 MiB; 9.61 MB (2.61 MB gzipped) the same day with the content pack stored deflated, so
        // 9.5 MiB; 9.88 MB after a week of features (2026-12-07), then 9.28 MB (2.58 MB gzipped) with
        // sorts and ordered-map building compiled once; 9.96 MB by 2026-12-09, then 8.21 MB (2.54 MB
        // gzipped) with internally tagged enums read in one pass. The CI wasm job fails above the same budget
        // (docs/development/TEST_STRATEGY.md, "Engine download size"). Raise both together, and only
        // with a reason.
        maximumFileSizeToCacheInBytes: 9.5 * 1024 * 1024,
        clientsClaim: true, // the first install takes control at once (offline readiness); later updates still wait for the prompt
        navigateFallback: `${base}index.html`,
        // Prototype pages published beside the app (DEC-050) are never served the
        // app shell. They are outside this worker's scope since DEC-083; kept as a guard.
        navigateFallbackDenylist: [/\/spike-/],
      },
    }),
  ],
  worker: { format: "es" },
  build: { target: "es2022", sourcemap: true, outDir: "dist/play" },
  test: {
    environment: "jsdom",
    globals: true,
    setupFiles: ["./src/test-setup.ts"],
    include: ["src/**/*.test.{ts,tsx}", "landing/src/**/*.test.ts"],
  },
});
