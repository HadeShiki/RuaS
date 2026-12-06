// Tauri doesn't have a Node.js server to do proper SSR
// so we use adapter-static with a fallback to index.html to put the site in SPA mode
// See: https://svelte.dev/docs/kit/single-page-apps
// See: https://v2.tauri.app/start/frontend/sveltekit/ for more info
import adapter from "@sveltejs/adapter-static";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";
import path from "node:path";

/** @type {import('@sveltejs/kit').Config} */
const config = {
  preprocess: vitePreprocess(),
  kit: {
    adapter: adapter({
      fallback: "index.html",
    }),
    alias: {
      $lib: path.resolve("./src/lib"),
      $components: path.resolve("./src/lib/components"),
      $stores: path.resolve("./src/lib/stores"),
      $hooks: path.resolve("./src/lib/hooks"),
      $types: path.resolve("./src/lib/types"),
      $utils: path.resolve("./src/lib/utils"),
      $api: path.resolve("./src/lib/api"),
      $styles: path.resolve("./src/lib/styles"),
    },
  },
};

export default config;