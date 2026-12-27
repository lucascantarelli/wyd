import { describe, expect, it } from "vitest";

import {
	burnPasswordCheck,
	hashPassword,
	verifyPassword,
} from "@/auth/password";

describe("senha Argon2id", () => {
	it("gera hash argon2id, confere a senha certa e recusa a errada", async () => {
		const hash = await hashPassword("senha-de-teste-123");
		expect(hash.startsWith("$argon2id$")).toBe(true);
		await expect(verifyPassword(hash, "senha-de-teste-123")).resolves.toBe(
			true,
		);
		await expect(verifyPassword(hash, "outra-senha")).resolves.toBe(false);
	});

	it("trata hash malformado como senha errada e queima tempo sem lançar", async () => {
		await expect(verifyPassword("não-é-hash", "qualquer")).resolves.toBe(false);
		await expect(burnPasswordCheck("qualquer")).resolves.toBeUndefined();
	});
});
