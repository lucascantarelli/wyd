/** Smoke com os seeds de desenvolvimento: uma sequência, sem paralelismo. */
export default {
	testDir: "./tests/smoke",
	fullyParallel: false,
	workers: 1,
	timeout: 60_000,
	expect: { timeout: 10_000 },
	use: {
		baseURL: process.env.SMOKE_BASE_URL ?? "http://127.0.0.1:3110",
		trace: "retain-on-failure",
	},
};
