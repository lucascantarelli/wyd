/** Dublê da porta de leitura para testes de integração. */

import type { Leitura } from "../../src/aplicacao/porta/leitura";

export class DubleLeitura implements Leitura {
	async homeStats() {
		return {
			characters: 42,
			accounts: 10,
			online: 3,
			measured_at: "2026-01-01T00:00:00Z",
		};
	}
	async listNews(_limit: number) {
		return [];
	}
	async getNews() {
		return null;
	}
	async listRanking() {
		return [];
	}
	async getLauncher() {
		return null;
	}
	async listGuides() {
		return [];
	}
	async getGuide() {
		return null;
	}
	async getItem() {
		return null;
	}
	async listMaps() {
		return [];
	}
	async search() {
		return { items: [], guides: [], maps: [] };
	}
	async getCharacterArmory() {
		return null;
	}
}
