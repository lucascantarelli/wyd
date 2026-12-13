import { expect, test } from "@playwright/test";

const email = process.env.SMOKE_ADMIN_EMAIL;
if (!email) throw new Error("defina SMOKE_ADMIN_EMAIL");
const password = process.env.SMOKE_ADMIN_PASSWORD;
if (!password) throw new Error("defina SMOKE_ADMIN_PASSWORD");
const classes = /^(TransKnight|Foema|BeastMaster|Huntress|—)$/;

test("fumaça: login, rankings, mercado, carteira e admin com os seeds", async ({
	page,
}) => {
	await test.step("login do staff", async () => {
		await page.goto("/login");
		await page.getByLabel("E-mail").fill(email);
		await page.getByLabel("Senha").fill(password);
		await page.getByRole("button", { name: "Entrar" }).click();
		await expect(page).toHaveURL(/\/conta/);
		await expect(page.getByRole("heading", { level: 1 })).toContainText(email);
	});

	await test.step("rankings com classe legível", async () => {
		await page.goto("/rankings");
		await expect(
			page.getByRole("heading", { name: "Maiores personagens" }),
		).toBeVisible();
		const cells = page.locator("tbody tr td:nth-child(3)");
		await expect(cells.first()).toBeVisible();
		expect(await cells.count()).toBeGreaterThan(0);
		for (const text of await cells.allInnerTexts()) {
			expect(text.trim()).toMatch(classes);
		}
		await expect(page.locator("tbody")).toContainText("Huntress");
	});

	await test.step("mercado com tipo legível", async () => {
		await page.goto("/mercado");
		await expect(page.getByRole("heading", { name: "Mercado" })).toBeVisible();
		const tipos = page.locator("tbody tr td:nth-child(2)");
		expect(await tipos.count()).toBeGreaterThan(0);
		const textos = await tipos.allInnerTexts();
		expect(textos.join(" ")).toMatch(/Leilão/);
		expect(textos.join(" ")).toMatch(/Venda direta/);
		for (const texto of textos) {
			expect(["Leilão", "Venda direta"]).toContain(texto.trim());
		}
	});

	await test.step("carteira com extrato em ordem decrescente", async () => {
		await page.goto("/mercado/carteira");
		await expect(page.getByRole("heading", { level: 1 })).toContainText(
			/créditos/,
		);
		const datas = page.locator("tbody tr td:nth-child(4)");
		expect(await datas.count()).toBeGreaterThan(1);
		const instantes = (await datas.allInnerTexts()).map((texto) => {
			const [data = "", hora = "00:00:00"] = texto.split(", ");
			const [dia = "0", mes = "0", ano = "0"] = data.split("/");
			return new Date(`${ano}-${mes}-${dia}T${hora}`).getTime();
		});
		expect(instantes).toEqual([...instantes].sort((a, b) => b - a));
	});

	await test.step("painel admin com jogadores legíveis", async () => {
		await page.goto("/admin");
		await expect(
			page.getByRole("heading", { name: "Painel administrativo" }),
		).toBeVisible();
		await page.getByRole("link", { name: "Jogadores" }).click();
		await expect(page).toHaveURL(/\/admin\/jogadores/);
		await expect(
			page.getByRole("heading", { name: "Jogadores" }),
		).toBeVisible();
		const cells = page.locator("tbody tr td:nth-child(3)");
		await expect(cells.first()).toBeVisible();
		expect(await cells.count()).toBeGreaterThan(0);
		for (const text of await cells.allInnerTexts()) {
			expect(text.trim()).toMatch(classes);
		}
	});
});
