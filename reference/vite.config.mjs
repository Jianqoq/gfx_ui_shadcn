import { defineConfig } from "vite";
import tailwindcss from "@tailwindcss/vite";
import path from "node:path";
export default defineConfig({
  plugins: [tailwindcss()],
  // Prebuild newly enabled Base primitives with the same React instance before first paint.
  // Some capture pages require their own aliases and dependency sets.
  // Scan the default entry here and discover other pages when requested.
  optimizeDeps: { entries: ["index.html"], include: ["@base-ui/react/select", "@base-ui/react/avatar", "@base-ui/react/preview-card", "@base-ui/react/alert-dialog", "@base-ui/react/collapsible", "@base-ui/react/accordion", "@base-ui/react/dialog", "@base-ui/react/radio-group", "@base-ui/react/radio", "@base-ui/react/direction-provider"] },
  resolve: { dedupe: ["react", "react-dom", "@base-ui/react", "lucide-react", "class-variance-authority"], alias: {
    cn: path.resolve(import.meta.dirname, "cn.ts"),
    "@/registry/bases/base/ui": path.resolve(import.meta.dirname, "../upstream/base"),
    "@/app/(create)/components/icon-placeholder": path.resolve(import.meta.dirname, "icons.tsx"),
  } },
  oxc: { jsx: { runtime: "automatic" } },
  server: { host: "127.0.0.1", port: 4185, strictPort: true, fs: { allow: [path.resolve(import.meta.dirname, "..")] } },
});
