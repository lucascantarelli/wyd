// @vitest-environment jsdom
import { act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("next/link", async () => {
	const React = await import("react");
	return {
		default: ({
			href,
			children,
			...props
		}: {
			href: string;
			children?: ReactNode;
			[key: string]: unknown;
		}) => React.createElement("a", { href, ...props }, children),
	};
});

import { ActionButton, ApiForm } from "@/componentes/api-form";
import { LoginForm } from "@/componentes/login-form";
import { LogoutButton } from "@/componentes/logout-button";
import { RecoverForm } from "@/componentes/recover-form";
import { RegisterForm } from "@/componentes/register-form";
import { ResetForm } from "@/componentes/reset-form";
import { ThemeToggle } from "@/componentes/theme-toggle";
import { VerifyForm } from "@/componentes/verify-form";

(
	globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

const raizes: Root[] = [];

function montar(node: ReactNode): HTMLElement {
	const container = document.createElement("div");
	document.body.appendChild(container);
	const root = createRoot(container);
	raizes.push(root);
	act(() => {
		root.render(node);
	});
	return container;
}

const localizacao = { assign: vi.fn(), reload: vi.fn() };

function instalarLocalizacao() {
	Object.defineProperty(window, "location", {
		configurable: true,
		value: { href: "http://localhost/", ...localizacao },
	});
}

function preencher(
	container: HTMLElement,
	valores: Record<string, string | boolean>,
) {
	for (const [nome, valor] of Object.entries(valores)) {
		const campo = container.querySelector(`[name="${nome}"]`) as
			| HTMLInputElement
			| HTMLSelectElement
			| null;
		if (!campo) throw new Error(`campo ausente: ${nome}`);
		if (typeof valor === "boolean") {
			(campo as HTMLInputElement).checked = valor;
		} else {
			campo.value = valor;
		}
	}
}

function botao(container: HTMLElement, texto: string): HTMLButtonElement {
	const encontrado = [...container.querySelectorAll("button")].find((b) =>
		(b.textContent ?? "").includes(texto),
	);
	if (!encontrado) throw new Error(`botão ausente: ${texto}`);
	return encontrado as HTMLButtonElement;
}

async function tarefa() {
	await new Promise<void>((resolve) => setImmediate(resolve));
}

async function submeter(form: HTMLFormElement) {
	await act(async () => {
		form.dispatchEvent(
			new Event("submit", { bubbles: true, cancelable: true }),
		);
		await tarefa();
	});
}

async function clicar(el: HTMLElement) {
	await act(async () => {
		el.click();
		await tarefa();
	});
}

function resposta(corpo: unknown, status = 200): Response {
	return new Response(JSON.stringify(corpo), {
		status,
		headers: { "content-type": "application/json" },
	});
}

function diferido<T>() {
	let resolva: (valor: T) => void = () => {};
	const promessa = new Promise<T>((resolve) => {
		resolva = resolve;
	});
	return { promessa, resolva };
}

beforeEach(() => {
	window.localStorage.clear();
	document.documentElement.removeAttribute("data-theme");
	instalarLocalizacao();
});

afterEach(async () => {
	for (const root of raizes.splice(0)) {
		await act(async () => {
			root.unmount();
		});
	}
	document.body.innerHTML = "";
	vi.unstubAllGlobals();
});

describe("ThemeToggle", () => {
	it("lê o tema guardado no useEffect e aplica no documento", () => {
		window.localStorage.setItem("wyd-theme", "light");
		const container = montar(<ThemeToggle />);
		expect(document.documentElement.dataset.theme).toBe("light");
		expect(window.localStorage.getItem("wyd-theme")).toBe("light");
		expect(botao(container, "Escuro").textContent).toBe("Escuro");
		expect(botao(container, "Escuro").getAttribute("aria-label")).toBe(
			"Ativar tema escuro",
		);
	});

	it("usa escuro quando não há tema guardado", () => {
		const container = montar(<ThemeToggle />);
		expect(document.documentElement.dataset.theme).toBe("dark");
		expect(botao(container, "Claro").getAttribute("title")).toBe("Tema claro");
	});

	it("alterna tema ao clicar e persiste no localStorage", async () => {
		const container = montar(<ThemeToggle />);
		await clicar(botao(container, "Claro"));
		expect(document.documentElement.dataset.theme).toBe("light");
		expect(window.localStorage.getItem("wyd-theme")).toBe("light");
		expect(botao(container, "Escuro").getAttribute("aria-label")).toBe(
			"Ativar tema escuro",
		);
		await clicar(botao(container, "Escuro"));
		expect(document.documentElement.dataset.theme).toBe("dark");
		expect(window.localStorage.getItem("wyd-theme")).toBe("dark");
	});
});

describe("ApiForm e ActionButton", () => {
	it("ApiForm envia campos, extra, número, select e mfa, mostra sucesso e recarrega", async () => {
		const fetchMock = vi.fn().mockResolvedValue(resposta({ ok: true }));
		vi.stubGlobal("fetch", fetchMock);
		const container = montar(
			<ApiForm
				endpoint="/api/x"
				submit="Salvar"
				success="Feito."
				extra={{ action: "x" }}
				fields={[
					{ name: "nome", label: "Nome", required: true },
					{ name: "qty", label: "Qtd", type: "number" },
					{
						name: "tipo",
						label: "Tipo",
						options: [{ value: "a", label: "A" }],
					},
					{ name: "mfa", label: "MFA" },
				]}
			/>,
		);
		preencher(container, {
			nome: "Espada",
			qty: "3",
			tipo: "a",
			mfa: "123456",
		});
		await submeter(container.querySelector("form") as HTMLFormElement);
		expect(fetchMock).toHaveBeenCalledTimes(1);
		const [url, init] = fetchMock.mock.calls[0] as [string, RequestInit];
		expect(url).toBe("/api/x");
		expect(init.method).toBe("POST");
		expect(JSON.parse(String(init.body))).toEqual({
			action: "x",
			nome: "Espada",
			qty: 3,
			tipo: "a",
			mfa: "123456",
		});
		const headers = init.headers as Record<string, string>;
		expect(headers["content-type"]).toBe("application/json");
		expect(headers["x-mfa-code"]).toBe("123456");
		expect(headers["idempotency-key"]).toBeTruthy();
		expect(container.textContent).toContain("Feito.");
		await vi.waitFor(() => expect(localizacao.reload).toHaveBeenCalledTimes(1));
	});

	it("ApiForm mostra erro do gateway, erro genérico e serviço indisponível", async () => {
		const fetchMock = vi
			.fn()
			.mockResolvedValueOnce(resposta({ error: "recusado" }, 400))
			.mockResolvedValueOnce(new Response("não-json", { status: 500 }))
			.mockRejectedValueOnce(new Error("rede"));
		vi.stubGlobal("fetch", fetchMock);
		const container = montar(
			<ApiForm
				endpoint="/api/x"
				submit="Salvar"
				fields={[{ name: "nome", label: "Nome" }]}
			/>,
		);
		const form = container.querySelector("form") as HTMLFormElement;
		await submeter(form);
		expect(container.textContent).toContain("recusado");
		await submeter(form);
		expect(container.textContent).toContain("operação recusada");
		await submeter(form);
		expect(container.textContent).toContain("serviço indisponível");
		expect(botao(container, "Salvar").disabled).toBe(false);
	});

	it("ApiForm fica pendente enquanto o envio não termina", async () => {
		const { promessa, resolva } = diferido<Response>();
		vi.stubGlobal(
			"fetch",
			vi.fn(() => promessa),
		);
		const container = montar(
			<ApiForm
				endpoint="/api/x"
				submit="Salvar"
				fields={[{ name: "nome", label: "Nome" }]}
			/>,
		);
		const form = container.querySelector("form") as HTMLFormElement;
		act(() => {
			form.dispatchEvent(
				new Event("submit", { bubbles: true, cancelable: true }),
			);
		});
		expect(botao(container, "Enviando…").disabled).toBe(true);
		await act(async () => {
			resolva(resposta({ ok: true }));
			await tarefa();
		});
		expect(container.textContent).toContain("Operação concluída.");
	});

	it("ActionButton envia clique, mostra erro e recarrega no sucesso", async () => {
		const fetchMock = vi
			.fn()
			.mockResolvedValueOnce(resposta({ ok: true }))
			.mockResolvedValueOnce(resposta({ error: "negado" }, 403))
			.mockRejectedValueOnce(new Error("rede"));
		vi.stubGlobal("fetch", fetchMock);
		const container = montar(
			<ActionButton
				endpoint="/api/y"
				payload={{ id: 1 }}
				label="Executar"
				headers={{ "x-extra": "1" }}
			/>,
		);
		const el = botao(container, "Executar");
		await clicar(el);
		const [, init] = fetchMock.mock.calls[0] as [string, RequestInit];
		expect(JSON.parse(String(init.body))).toEqual({ id: 1 });
		expect(init.headers).toEqual({
			"content-type": "application/json",
			"x-extra": "1",
		});
		expect(localizacao.reload).toHaveBeenCalledTimes(1);
		await clicar(el);
		expect(container.textContent).toContain("negado");
		await clicar(el);
		expect(container.textContent).toContain("serviço indisponível");
		expect(el.disabled).toBe(false);
	});
});

describe("formulários de autenticação", () => {
	it("LoginForm envia credenciais e navega pelo next seguro", async () => {
		const fetchMock = vi.fn().mockResolvedValue(resposta({ ok: true }));
		vi.stubGlobal("fetch", fetchMock);
		const container = montar(<LoginForm next="/mercado" />);
		preencher(container, { email: "a@b.test", password: "segredo123456" });
		await submeter(container.querySelector("form") as HTMLFormElement);
		const [, init] = fetchMock.mock.calls[0] as [string, RequestInit];
		expect(JSON.parse(String(init.body))).toEqual({
			email: "a@b.test",
			password: "segredo123456",
		});
		expect(localizacao.assign).toHaveBeenCalledWith("/mercado");
	});

	it("LoginForm recusa next externo e mostra erro e indisponibilidade", async () => {
		const fetchMock = vi
			.fn()
			.mockResolvedValueOnce(resposta({ ok: true }))
			.mockResolvedValueOnce(resposta({ error: "credenciais inválidas" }, 401))
			.mockRejectedValueOnce(new Error("rede"));
		vi.stubGlobal("fetch", fetchMock);
		const container = montar(<LoginForm next="//fora.test" />);
		const form = container.querySelector("form") as HTMLFormElement;
		preencher(container, { email: "a@b.test", password: "x" });
		await submeter(form);
		expect(localizacao.assign).toHaveBeenCalledWith("/conta");
		await submeter(form);
		expect(container.textContent).toContain("credenciais inválidas");
		await submeter(form);
		expect(container.textContent).toContain("serviço indisponível");
	});

	it("RegisterForm envia aceite e mostra link de verificação", async () => {
		const fetchMock = vi
			.fn()
			.mockResolvedValue(resposta({ verificationToken: "tok/1" }));
		vi.stubGlobal("fetch", fetchMock);
		const container = montar(<RegisterForm />);
		preencher(container, {
			displayName: "Jogador",
			email: "a@b.test",
			password: "senha-forte-123",
			acceptTerms: true,
			acceptPrivacy: true,
		});
		await submeter(container.querySelector("form") as HTMLFormElement);
		const [, init] = fetchMock.mock.calls[0] as [string, RequestInit];
		expect(JSON.parse(String(init.body))).toEqual({
			email: "a@b.test",
			password: "senha-forte-123",
			displayName: "Jogador",
			acceptTerms: true,
			acceptPrivacy: true,
		});
		const link = container.querySelector("a");
		expect(link?.getAttribute("href")).toBe("/verificar?token=tok%2F1");
		expect(container.textContent).toContain("Confirmar e-mail");
	});

	it("RegisterForm cobre erro de campo, erro sem token e indisponibilidade", async () => {
		const fetchMock = vi
			.fn()
			.mockResolvedValueOnce(
				resposta(
					{ fields: [{ path: "email", message: "e-mail inválido" }] },
					422,
				),
			)
			.mockResolvedValueOnce(resposta({ ok: true }))
			.mockRejectedValueOnce(new Error("rede"));
		vi.stubGlobal("fetch", fetchMock);
		const container = montar(<RegisterForm />);
		const form = container.querySelector("form") as HTMLFormElement;
		preencher(container, {
			displayName: "Jogador",
			email: "a@b.test",
			password: "senha-forte-123",
			acceptTerms: false,
			acceptPrivacy: false,
		});
		await submeter(form);
		expect(container.textContent).toContain("e-mail inválido");
		await submeter(form);
		expect(container.querySelector("a")?.getAttribute("href")).toBe(
			"/verificar",
		);
		vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new Error("rede")));
		const indisponivel = montar(<RegisterForm />);
		await submeter(indisponivel.querySelector("form") as HTMLFormElement);
		expect(indisponivel.textContent).toContain("serviço indisponível");
	});

	it("RecoverForm mostra link local, aviso sem token e erros", async () => {
		const fetchMock = vi
			.fn()
			.mockResolvedValueOnce(resposta({ resetToken: "tok" }))
			.mockResolvedValueOnce(resposta({ ok: true }))
			.mockResolvedValueOnce(resposta({ error: "limite" }, 429))
			.mockRejectedValueOnce(new Error("rede"));
		vi.stubGlobal("fetch", fetchMock);
		const container = montar(<RecoverForm />);
		preencher(container, { email: "a@b.test" });
		await submeter(container.querySelector("form") as HTMLFormElement);
		expect(container.querySelector("a")?.getAttribute("href")).toBe(
			"/redefinir?token=tok",
		);
		const semToken = montar(<RecoverForm />);
		preencher(semToken, { email: "a@b.test" });
		await submeter(semToken.querySelector("form") as HTMLFormElement);
		expect(semToken.textContent).toContain(
			"Se o e-mail existir, as instruções de recuperação foram geradas.",
		);
		expect(semToken.querySelector("a")).toBeNull();
		const erro = montar(<RecoverForm />);
		preencher(erro, { email: "a@b.test" });
		await submeter(erro.querySelector("form") as HTMLFormElement);
		expect(erro.textContent).toContain("limite");
		await submeter(erro.querySelector("form") as HTMLFormElement);
		expect(erro.textContent).toContain("serviço indisponível");
	});

	it("ResetForm recusa senhas diferentes, envia token e mostra sucesso/erro", async () => {
		const fetchMock = vi
			.fn()
			.mockResolvedValueOnce(resposta({ ok: true }))
			.mockResolvedValueOnce(resposta({ error: "token expirado" }, 400))
			.mockRejectedValueOnce(new Error("rede"));
		vi.stubGlobal("fetch", fetchMock);
		const container = montar(<ResetForm initialToken="tok" />);
		preencher(container, {
			password: "senha-forte-123",
			confirm: "senha-diferente-123",
		});
		await submeter(container.querySelector("form") as HTMLFormElement);
		expect(container.textContent).toContain(
			"as duas senhas precisam ser iguais",
		);
		expect(fetchMock).not.toHaveBeenCalled();
		preencher(container, { confirm: "senha-forte-123" });
		await submeter(container.querySelector("form") as HTMLFormElement);
		const [, init] = fetchMock.mock.calls[0] as [string, RequestInit];
		expect(JSON.parse(String(init.body))).toEqual({
			token: "tok",
			password: "senha-forte-123",
		});
		expect(container.textContent).toContain(
			"Senha alterada. Todas as sessões antigas foram revogadas.",
		);
		const erro = montar(<ResetForm initialToken="tok" />);
		preencher(erro, {
			password: "senha-forte-123",
			confirm: "senha-forte-123",
		});
		await submeter(erro.querySelector("form") as HTMLFormElement);
		expect(erro.textContent).toContain("token expirado");
		await submeter(erro.querySelector("form") as HTMLFormElement);
		expect(erro.textContent).toContain("serviço indisponível");
	});

	it("VerifyForm envia token e mostra sucesso, erro e indisponível", async () => {
		const fetchMock = vi
			.fn()
			.mockResolvedValueOnce(resposta({ ok: true }))
			.mockResolvedValueOnce(resposta({ error: "token inválido" }, 400))
			.mockRejectedValueOnce(new Error("rede"));
		vi.stubGlobal("fetch", fetchMock);
		const container = montar(<VerifyForm initialToken="tok" />);
		await submeter(container.querySelector("form") as HTMLFormElement);
		const [, init] = fetchMock.mock.calls[0] as [string, RequestInit];
		expect(JSON.parse(String(init.body))).toEqual({ token: "tok" });
		expect(container.textContent).toContain(
			"E-mail confirmado. Sua conta está ativa.",
		);
		const erro = montar(<VerifyForm initialToken="tok" />);
		await submeter(erro.querySelector("form") as HTMLFormElement);
		expect(erro.textContent).toContain("token inválido");
		await submeter(erro.querySelector("form") as HTMLFormElement);
		expect(erro.textContent).toContain("serviço indisponível");
	});
});

describe("LogoutButton", () => {
	it("chama logout ao clicar, mostra pendente e volta ao início", async () => {
		const { promessa, resolva } = diferido<Response>();
		const fetchMock = vi.fn(() => promessa);
		vi.stubGlobal("fetch", fetchMock);
		const container = montar(<LogoutButton />);
		const el = botao(container, "Sair da conta");
		act(() => {
			el.click();
		});
		expect(botao(container, "Saindo…").disabled).toBe(true);
		expect(fetchMock).toHaveBeenCalledWith("/api/auth/logout", {
			method: "POST",
		});
		await act(async () => {
			resolva(resposta({ ok: true }));
			await tarefa();
		});
		expect(localizacao.assign).toHaveBeenCalledWith("/");
	});
});
