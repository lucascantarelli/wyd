import { describe, it, expect } from "vitest";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";

const SRC = join(process.cwd(), "src");

function collectFiles(dir: string, ext: string): string[] {
	const result: string[] = [];
	for (const entry of readdirSync(dir)) {
		const full = join(dir, entry);
		if (statSync(full).isDirectory()) result.push(...collectFiles(full, ext));
		else if (entry.endsWith(ext)) result.push(full);
	}
	return result;
}

function readFile(p: string): string {
	return readFileSync(p, "utf-8");
}

describe("guarda de arquitetura", () => {
	it("dominio/ não importa de bff, aplicacao, adaptadores, infra ou bootstrap", () => {
		const files = collectFiles(join(SRC, "dominio"), ".ts");
		for (const f of files) {
			const content = readFile(f);
			const lines = content.split("\n");
			for (const line of lines) {
				if (
					line.includes('from "@/bff') ||
					line.includes('from "@/aplicacao') ||
					line.includes('from "@/adaptadores') ||
					line.includes('from "@/infra') ||
					line.includes('from "@/bootstrap')
				) {
					throw new Error(
						`${relative(SRC, f)}: import proibido em dominio/: ${line.trim()}`,
					);
				}
			}
		}
	});

	it("dominio/ não usa async/await", () => {
		const files = collectFiles(join(SRC, "dominio"), ".ts");
		for (const f of files) {
			const content = readFile(f);
			if (/\basync\b/.test(content) || /\bawait\b/.test(content)) {
				throw new Error(`${relative(SRC, f)}: uso de async/await em dominio/`);
			}
		}
	});

	it("dominio/ não importa pg ou sql", () => {
		const files = collectFiles(join(SRC, "dominio"), ".ts");
		for (const f of files) {
			const content = readFile(f);
			if (
				content.includes('from "pg"') ||
				content.includes("sqlx") ||
				content.includes('from "@/banco')
			) {
				throw new Error(`${relative(SRC, f)}: import de banco em dominio/`);
			}
		}
	});

	it("lista módulos acima de 300 linhas", () => {
		const allFiles = collectFiles(SRC, ".ts").concat(collectFiles(SRC, ".tsx"));
		const over300 = allFiles.filter(
			(f) => readFile(f).split("\n").length > 300,
		);
		// Módulos conhecidos acima de 300 linhas (a serem refatorados em P3/P4)
		const known = new Set([
			"aplicacao/caso_de_uso/mercado/anuncios.ts",
			"aplicacao/caso_de_uso/mercado/leilao.ts",
		]);
		for (const f of over300) {
			const rel = relative(SRC, f).replace(/\\/g, "/");
			if (!known.has(rel)) {
				throw new Error(`módulo acima de 300 linhas não listado: ${rel}`);
			}
		}
	});
});
