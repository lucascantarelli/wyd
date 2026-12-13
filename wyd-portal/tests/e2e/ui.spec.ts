import { expect, test } from "@playwright/test";

const segredoInterno = /PROMETHEUS_URL|LOKI_URL|GRAFANA_URL|postgres:\/\//;

test("login renderiza o formulário e não vaza URL interna", async ({
	page,
}) => {
	const resposta = await page.goto("/login");
	expect(resposta?.status()).toBe(200);
	await expect(page.getByRole("heading", { name: "Entrar" })).toBeVisible();
	await expect(page.getByLabel("E-mail")).toBeVisible();
	await expect(page.getByLabel("Senha")).toBeVisible();
	expect(await page.content()).not.toMatch(segredoInterno);
});

test("rota administrativa sem sessão manda para o login", async ({ page }) => {
	await page.goto("/admin");
	await expect(page).toHaveURL(/\/login\?next=%2Fadmin|\/login\?next=\/admin/);
	await expect(page.getByRole("heading", { name: "Entrar" })).toBeVisible();
});

test("login com senha errada mostra erro do gateway", async ({ page }) => {
	await page.goto("/login");
	await page.getByLabel("E-mail").fill(`ui-${Date.now()}@wyd.dev`);
	await page.getByLabel("Senha").fill("senha-errada-123");
	await page.getByRole("button", { name: "Entrar" }).click();
	await expect(page.getByRole("status")).toContainText(
		/senha|inválid|incorret/i,
	);
	await expect(page).toHaveURL(/\/login/);
});

const telasPrincipais = [
	"/noticias",
	"/rankings",
	"/wydpedia",
	"/atlas",
	"/busca",
	"/download",
];

test("telas principais respondem 200 sem segredo no HTML", async ({ page }) => {
	for (const tela of telasPrincipais) {
		const resposta = await page.goto(tela);
		expect(resposta?.status(), tela).toBe(200);
		await expect(page.locator("main"), tela).toBeVisible();
		expect(await page.content(), tela).not.toMatch(segredoInterno);
	}
});
