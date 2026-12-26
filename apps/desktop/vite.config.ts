import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";
import { computeBuildStampHere } from "./build-stamp.mjs";

// The stamp is computed once, here, when the bundle is produced. It is injected
// as a string literal, so the shipped app reports the commit it was built from
// rather than whatever the working tree looks like when it starts.
const stamp = computeBuildStampHere();
if (process.env.CORESMART_BUILD_STAMP_ECHO === "1") {
  console.log(`build stamp: ${stamp.text}`);
}

export default defineConfig({
  plugins: [react()],
  define: {
    __CORESMART_BUILD_COMMIT__: JSON.stringify(stamp.commit),
    __CORESMART_BUILD_DIRTY__: JSON.stringify(stamp.dirty),
    __CORESMART_BUILD_TIME__: JSON.stringify(stamp.builtAt),
  },
  server: {
    fs: { allow: ["../..", "."] },
    port: 1420,
    strictPort: true,
  },
  test: {
    environment: "node",
    include: ["src/**/*.test.ts", "src/**/*.test.tsx"],
  },
});
