import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { describe, it } from "vitest";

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

function sourceFiles(): string[] {
	return collectFiles(SRC, ".ts").concat(collectFiles(SRC, ".tsx"));
}

function rel(p: string): string {
	return relative(SRC, p).replace(/\\/g, "/");
}

describe("guarda de arquitetura", () => {
	it("dominio/ não importa aplicacao, adaptadores, infra ou bootstrap", () => {
		for (const f of collectFiles(join(SRC, "dominio"), ".ts")) {
			for (const line of readFile(f).split("\n")) {
				if (/from "@\/(aplicacao|adaptadores|infra|bootstrap)/.test(line)) {
					throw new Error(
						`${rel(f)}: import proibido em dominio/: ${line.trim()}`,
					);
				}
			}
		}
	});

	it("dominio/ não faz IO", () => {
		const proibido = /\bfetch\(|"(node|bun):(fs|http|https|net|dns)"/;
		for (const f of collectFiles(join(SRC, "dominio"), ".ts")) {
			const hit = readFile(f).match(proibido);
			if (hit) throw new Error(`${rel(f)}: IO em dominio/: ${hit[0]}`);
		}
	});

	it("src/ não importa pg nem monta consulta SQL", () => {
		for (const f of sourceFiles()) {
			const content = readFile(f);
			const hit = content.match(
				/from "pg"|require\("pg"\)|new Pool\(|\.query\(|from "@\/banco/,
			);
			if (hit) throw new Error(`${rel(f)}: PostgreSQL em src/: ${hit[0]}`);
		}
	});

	it("dominio/ não exporta alias em inglês", () => {
		for (const f of collectFiles(join(SRC, "dominio"), ".ts")) {
			const hit = readFile(f).match(
				/export (async )?(function|const|class) (assert|get|list|create)\b/,
			);
			if (hit) throw new Error(`${rel(f)}: nome em inglês: ${hit[0]}`);
		}
	});

	it("lista módulos acima de 300 linhas", () => {
		// Nenhum módulo pode passar de 300 linhas; a exceção some quando o arquivo é dividido.
		const known = new Set<string>([]);
		for (const f of sourceFiles()) {
			if (readFile(f).split("\n").length <= 300) continue;
			if (!known.has(rel(f))) {
				throw new Error(`módulo acima de 300 linhas não listado: ${rel(f)}`);
			}
		}
	});
});
