import {
	createCipheriv,
	createDecipheriv,
	createHmac,
	randomBytes,
} from "node:crypto";

import { DomainError } from "@/bff/dominio/erros";

/** Chave AES-256-GCM em hex (64 caracteres). Nunca vai para o banco nem para o navegador. */
function mfaKey(): Buffer {
	const raw = process.env.MFA_KEY?.trim();
	if (!raw || !/^[0-9a-fA-F]{64}$/.test(raw)) {
		throw new DomainError(
			"mfa_indisponivel",
			"segundo fator não configurado",
			503,
		);
	}
	return Buffer.from(raw, "hex");
}

export function sealTotpSecret(secret: string): Buffer {
	const iv = randomBytes(12);
	const cipher = createCipheriv("aes-256-gcm", mfaKey(), iv);
	const ciphertext = Buffer.concat([
		cipher.update(secret, "utf8"),
		cipher.final(),
	]);
	return Buffer.concat([iv, cipher.getAuthTag(), ciphertext]);
}

export function openTotpSecret(sealed: Buffer): string {
	const iv = sealed.subarray(0, 12);
	const tag = sealed.subarray(12, 28);
	const ciphertext = sealed.subarray(28);
	const decipher = createDecipheriv("aes-256-gcm", mfaKey(), iv);
	decipher.setAuthTag(tag);
	return Buffer.concat([
		decipher.update(ciphertext),
		decipher.final(),
	]).toString("utf8");
}

function base32Decode(value: string): Buffer {
	const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
	const clean = value.toUpperCase().replace(/=+$/, "").replace(/\s/g, "");
	let bits = 0;
	let buffer = 0;
	const out: number[] = [];
	for (const char of clean) {
		const index = alphabet.indexOf(char);
		if (index < 0)
			throw new DomainError("totp_invalido", "segredo TOTP inválido");
		buffer = (buffer << 5) | index;
		bits += 5;
		if (bits >= 8) {
			out.push((buffer >>> (bits - 8)) & 0xff);
			bits -= 8;
		}
	}
	return Buffer.from(out);
}

export function totpCode(
	secret: string,
	step = Math.floor(Date.now() / 30_000),
): string {
	const counter = Buffer.alloc(8);
	counter.writeBigUInt64BE(BigInt(step));
	const digest = createHmac("sha1", base32Decode(secret))
		.update(counter)
		.digest();
	const offset = digest.readUInt8(digest.length - 1) & 0x0f;
	const code =
		((digest.readUInt8(offset) & 0x7f) << 24) |
		(digest.readUInt8(offset + 1) << 16) |
		(digest.readUInt8(offset + 2) << 8) |
		digest.readUInt8(offset + 3);
	return String(code % 1_000_000).padStart(6, "0");
}

/** Aceita a janela de ±1 passo e devolve o passo usado para impedir replay. */
export function verifyTotp(secret: string, code: string): number | null {
	const current = Math.floor(Date.now() / 30_000);
	for (const step of [current, current - 1, current + 1]) {
		if (totpCode(secret, step) === code.trim()) return step;
	}
	return null;
}
