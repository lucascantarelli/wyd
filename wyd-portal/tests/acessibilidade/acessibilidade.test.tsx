import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";

vi.mock("next/link", async () => {
	const React = await import("react");
	return {
		default: ({
			href,
			children,
			...props
		}: {
			href: string;
			children?: React.ReactNode;
			[key: string]: unknown;
		}) => React.createElement("a", { href, ...props }, children),
	};
});

import { ApiForm, ActionButton } from "@/componentes/api-form";
import { CheckField, Field, SubmitButton } from "@/componentes/form";
import { LoginForm } from "@/componentes/login-form";
import { LogoutButton } from "@/componentes/logout-button";
import { RecoverForm } from "@/componentes/recover-form";
import { RegisterForm } from "@/componentes/register-form";
import { ResetForm } from "@/componentes/reset-form";
import { ThemeToggle } from "@/componentes/theme-toggle";
import { VerifyForm } from "@/componentes/verify-form";
import NotFound from "@/app/not-found";

const css = readFileSync(
	fileURLToPath(new URL("../../src/app/globals.css", import.meta.url)),
	"utf8",
);
const layout = readFileSync(
	fileURLToPath(new URL("../../src/app/layout.jsx", import.meta.url)),
	"utf8",
);

function bloco(seletor: string): Record<string, string> {
	const esc = seletor.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
	const match = css.match(new RegExp(`${esc}\\s*\\{([^}]*)\\}`));
	expect(match, `bloco CSS ${seletor}`).toBeTruthy();
	const tokens: Record<string, string> = {};
	const corpo = match?.[1];
	if (!corpo) return tokens;
	for (const par of corpo.matchAll(/([\w-]+)\s*:\s*([^;]+);/g)) {
		const nome = par[1];
		const valor = par[2];
		if (nome && valor !== undefined) tokens[nome] = valor.trim();
	}
	return tokens;
}

function luminancia(hex: string): number {
	const canais = (hex.match(/[0-9a-f]{2}/gi) ?? []).map((x) => {
		const v = Number.parseInt(x, 16) / 255;
		return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
	});
	const [r = 0, g = 0, b = 0] = canais;
	return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contraste(a: string, b: string): number {
	const la = luminancia(a);
	const lb = luminancia(b);
	return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

const TEMAS = [
	{ nome: "escuro", seletor: ":root" },
	{ nome: "claro", seletor: 'html[data-theme="light"]' },
] as const;

const PARES_TEXTO = [
	["text", "bg"],
	["text", "panel"],
	["text", "panel-2"],
	["muted", "bg"],
	["muted", "panel"],
	["muted", "panel-2"],
	["accent", "bg"],
	["accent", "panel"],
	["accent-strong", "bg"],
	["accent-strong", "panel"],
	["accent-ink", "accent"],
	["accent-ink", "accent-strong"],
	["ok", "panel"],
	["danger", "panel"],
] as const;

describe("acessibilidade dos temas", () => {
	for (const tema of TEMAS) {
		it(`tokens do tema ${tema.nome} mantêm contraste de texto AA`, () => {
			const tokens = bloco(tema.seletor);
			for (const token of [
				"--bg",
				"--panel",
				"--panel-2",
				"--text",
				"--muted",
				"--accent",
				"--accent-strong",
				"--accent-ink",
				"--ok",
				"--danger",
				"--focus",
			]) {
				expect(tokens[token], `${token} em ${tema.seletor}`).toMatch(
					/^#[0-9a-f]{6}$/i,
				);
			}
			for (const [frente, fundo] of PARES_TEXTO) {
				const razao = contraste(
					tokens[`--${frente}`] ?? "",
					tokens[`--${fundo}`] ?? "",
				);
				expect(
					razao,
					`${frente} sobre ${fundo} (${tema.nome}) = ${razao.toFixed(2)}`,
				).toBeGreaterThanOrEqual(4.5);
			}
		});

		it(`tokens do tema ${tema.nome} mantêm contraste de foco e color-scheme`, () => {
			const tokens = bloco(tema.seletor);
			for (const fundo of ["--bg", "--panel"]) {
				const razao = contraste(tokens["--focus"] ?? "", tokens[fundo] ?? "");
				expect(
					razao,
					`foco sobre ${fundo} (${tema.nome}) = ${razao.toFixed(2)}`,
				).toBeGreaterThanOrEqual(3);
			}
			expect(tokens["color-scheme"]).toBe(
				tema.nome === "claro" ? "light" : "dark",
			);
		});
	}

	it("define foco visível forte sem remover o indicador do campo", () => {
		expect(css).toMatch(
			/:focus-visible\s*\{[^}]*outline:\s*3px solid var\(--focus\)/,
		);
		expect(css).toMatch(/:focus-visible\s*\{[^}]*outline-offset:\s*3px/);
		const campoFoco = css.match(/\.field input:focus\s*\{([^}]*)\}/)?.[1] ?? "";
		expect(campoFoco).toContain("border-color: var(--focus)");
		expect(campoFoco).toMatch(/box-shadow:[^;]*var\(--focus\)/);
	});

	it("respeita movimento reduzido e oferece alvos de toque mínimos", () => {
		expect(css).toMatch(
			/@media\s*\(prefers-reduced-motion:\s*reduce\)\s*\{[^}]*\.button\s*\{[^}]*transition:\s*none/,
		);
		const botao = css.match(/\.button\s*\{([^}]*)\}/)?.[1] ?? "";
		const altura = botao.match(/min-height:\s*([\d.]+)rem/);
		expect(altura).toBeTruthy();
		expect(Number(altura?.[1]) * 16).toBeGreaterThanOrEqual(44);
	});

	it("estrutura semântica do layout tem idioma e marcos rotulados", () => {
		expect(layout).toContain('lang="pt-BR"');
		expect(layout).toMatch(/<nav[^>]*aria-label="Navegação principal"/);
		expect(layout).toContain("<header");
		expect(layout).toContain("{children}");
		expect(layout).toContain("<footer");
	});
});

function semHtml(no: React.ReactNode): string {
	return renderToStaticMarkup(no);
}

function verificarCamposRotulados(html: string) {
	const labels = [...html.matchAll(/<label\b([^>]*)>([\s\S]*?)<\/label>/g)].map(
		(m) => ({ attrs: m[1] ?? "", conteudo: m[2] ?? "" }),
	);
	const idsDeLabels = new Set(
		labels
			.map((l) => l.attrs.match(/\bfor="([^"]+)"/)?.[1])
			.filter((id): id is string => Boolean(id)),
	);
	const inputs = [...html.matchAll(/<input\b[^>]*>/g)].map((m) => m[0]);
	expect(inputs.length).toBeGreaterThan(0);
	for (const input of inputs) {
		const id = input.match(/\bid="([^"]+)"/)?.[1];
		const envolvidoPorLabel = labels.some((label) => {
			if (!label.conteudo.includes(input)) return false;
			const texto = label.conteudo
				.replace(/<input\b[^>]*>/g, "")
				.replace(/<[^>]+>/g, "")
				.trim();
			return texto.length > 0;
		});
		const temNome = /\baria-label="[^"]+"|\baria-labelledby="[^"]+"/.test(
			input,
		);
		expect(
			envolvidoPorLabel ||
				temNome ||
				(Boolean(id) && idsDeLabels.has(id ?? "")),
			`input sem label em ${input}`,
		).toBe(true);
	}
}

function verificarBotoesRotulados(html: string) {
	const botoes = [...html.matchAll(/<button\b([^>]*)>([\s\S]*?)<\/button>/g)];
	expect(botoes.length).toBeGreaterThan(0);
	for (const m of botoes) {
		const attrs = m[1] ?? "";
		const texto = m[2] ?? "";
		expect(attrs, `botão sem type: ${attrs}`).toContain("type=");
		const visivel = texto.replace(/<[^>]+>/g, "").trim();
		const aria = attrs.match(/aria-label="([^"]*)"/)?.[1]?.trim();
		expect(
			visivel.length > 0 || Boolean(aria),
			`botão sem nome: ${attrs}`,
		).toBe(true);
	}
}

describe("acessibilidade dos formulários e controles", () => {
	it("formulários de autenticação têm campos rotulados e botões nomeados", () => {
		const formularios = [
			semHtml(<LoginForm next="/conta" />),
			semHtml(<RegisterForm />),
			semHtml(<RecoverForm />),
			semHtml(<ResetForm initialToken="t" />),
			semHtml(<VerifyForm initialToken="t" />),
		];
		for (const html of formularios) {
			verificarCamposRotulados(html);
			verificarBotoesRotulados(html);
			expect(html).toContain("<form");
			expect(html).toContain("noValidate");
		}
	});

	it("ApiForm e componentes reutilizáveis mantêm labels, status e tipos", () => {
		const html = semHtml(
			<div>
				<Field label="Nome" name="nome" required />
				<CheckField label="Aceito os termos" name="aceite" />
				<ApiForm
					endpoint="/api/x"
					submit="Salvar"
					extra={{ action: "x" }}
					fields={[
						{ name: "nome", label: "Nome", required: true },
						{
							name: "tipo",
							label: "Tipo",
							options: [{ value: "a", label: "A" }],
						},
					]}
				/>
				<ActionButton endpoint="/api/y" payload={{}} label="Executar" />
				<SubmitButton pending={false}>Enviar</SubmitButton>
				<ThemeToggle />
				<LogoutButton />
			</div>,
		);
		verificarCamposRotulados(html);
		verificarBotoesRotulados(html);
		expect(html).toContain('aria-label="Ativar tema claro"');
	});

	it("página 404 usa título principal e link de volta rotulado", () => {
		const html = semHtml(<NotFound />);
		expect(html).toMatch(/<h1[^>]*>Página não encontrada<\/h1>/);
		expect(html).toMatch(/<a\b[^>]*href="\/"[^>]*>Voltar ao início<\/a>/);
	});
});
