import { fileURLToPath } from "node:url";

import tsconfigPaths from "vite-tsconfig-paths";
import { defineConfig } from "vitest/config";

export default defineConfig({
	plugins: [tsconfigPaths()],
	// `src/app/*.jsx` fica fora do `include` do tsconfig, então o plugin sozinho não resolve `@/app/*`.
	resolve: {
		alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) },
	},
	test: {
		environment: "node",
		globals: false,
		clearMocks: true,
		restoreMocks: true,
		include: ["tests/**/*.test.{ts,tsx,mts,mjs}"],
		exclude: ["tests/e2e/**", "node_modules/**", ".next/**"],
		coverage: {
			provider: "v8",
			reporter: ["text", "lcov", "html"],
			reportsDirectory: "./coverage",
			include: ["src/**/*.{ts,tsx}"],
			exclude: ["**/*.d.ts", "**/*.test.*", "tests/**"],
		},
	},
});
