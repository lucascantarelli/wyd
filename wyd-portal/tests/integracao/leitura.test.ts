import { describe, expect, it } from "vitest";
import { DubleLeitura } from "./dublê-leitura";

describe("dublê de leitura", () => {
	it("retorna stats fixos", async () => {
		const duble = new DubleLeitura();
		const stats = await duble.homeStats();
		expect(stats.characters).toBe(42);
		expect(stats.accounts).toBe(10);
	});
	it("retorna lista vazia para notícias", async () => {
		const duble = new DubleLeitura();
		const news = await duble.listNews(5);
		expect(news).toEqual([]);
	});
});
