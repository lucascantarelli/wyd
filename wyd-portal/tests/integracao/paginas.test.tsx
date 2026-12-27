import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import {
	afterAll,
	afterEach,
	beforeAll,
	beforeEach,
	describe,
	expect,
	it,
	vi,
} from "vitest";

const m = vi.hoisted(() => ({
	getSession: vi.fn(),
	requireSession: vi.fn(),
	redirect: vi.fn((url: string): never => {
		throw new Error(`REDIRECT:${url}`);
	}),
	notFound: vi.fn((): never => {
		throw new Error("NOT_FOUND");
	}),
	forbidden: vi.fn((): never => {
		throw new Error("FORBIDDEN");
	}),
}));

vi.mock("@/auth/session", () => ({
	getSession: (...a: unknown[]) => m.getSession(...a),
	requireSession: (...a: unknown[]) => m.requireSession(...a),
}));
vi.mock("next/navigation", () => ({
	redirect: (...a: unknown[]) => m.redirect(...(a as [string])),
	notFound: () => m.notFound(),
	forbidden: () => m.forbidden(),
}));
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

import { ApiForm, ActionButton } from "@/componentes/api-form";
import {
	CheckField,
	Field,
	FormStatus,
	messageOf,
	postJson,
	safeNext,
	SubmitButton,
} from "@/componentes/form";
import { LoginForm } from "@/componentes/login-form";
import { LogoutButton } from "@/componentes/logout-button";
import { RecoverForm } from "@/componentes/recover-form";
import { RegisterForm } from "@/componentes/register-form";
import { ResetForm } from "@/componentes/reset-form";
import { ThemeToggle } from "@/componentes/theme-toggle";
import { VerifyForm } from "@/componentes/verify-form";

import AccountPage from "@/app/conta/page";
import AccountSection, {
	generateMetadata as accountSectionMetadata,
} from "@/app/conta/[secao]/page";
import { Consentimentos } from "@/app/conta/[secao]/_components/consentimentos";
import { ContasDeJogo } from "@/app/conta/[secao]/_components/personagens";
import { Sessoes } from "@/app/conta/[secao]/_components/seguranca";

import AtlasPage from "@/app/atlas/page";
import SearchPage from "@/app/busca/page";
import RegisterPage from "@/app/cadastro/page";
import DownloadPage from "@/app/download/page";
import LoginPage from "@/app/login/page";
import NotFound from "@/app/not-found";
import RecoverPage from "@/app/recuperar/page";
import ResetPage from "@/app/redefinir/page";
import VerifyPage from "@/app/verificar/page";
import Home from "@/app/page";
import NewsPage from "@/app/noticias/page";
import NewsItem from "@/app/noticias/[slug]/page";
import RankingsPage from "@/app/rankings/page";
import WikiPage from "@/app/wydpedia/page";
import GuidePage from "@/app/wydpedia/[slug]/page";
import ItemPage from "@/app/wydpedia/item/[id]/page";
import CharacterPage, {
	generateMetadata as characterMetadata,
} from "@/app/personagem/[id]/page";
import {
	PerfilCabecalho,
	instanteUTC,
} from "@/app/personagem/[id]/_components/cabecalho";
import { EquipamentoCartao } from "@/app/personagem/[id]/_components/equipamento";
import { HabilidadesCartao } from "@/app/personagem/[id]/_components/habilidades";

import RootLayout from "@/app/layout.jsx";
import robots from "@/app/robots";
import { money as moneyAdmin } from "@/app/admin/_components/format";

import AdminPage from "@/app/admin/[[...secao]]/page";
import { AccountDetail } from "@/app/admin/_components/account-detail";
import { Accounts } from "@/app/admin/_components/accounts";
import { Channels } from "@/app/admin/_components/channels";
import {
	GuideAdmin,
	LauncherAdmin,
	NewsAdmin,
} from "@/app/admin/_components/cms";
import { Config } from "@/app/admin/_components/config";
import { Economy } from "@/app/admin/_components/economy";
import { Logs } from "@/app/admin/_components/logs";
import { MarketAdmin } from "@/app/admin/_components/market";
import { Monitoring } from "@/app/admin/_components/monitoring";
import { Overview } from "@/app/admin/_components/overview";
import { Players } from "@/app/admin/_components/players";
import { Security } from "@/app/admin/_components/security";
import { Shell } from "@/app/admin/_components/shell";

import MarketPage from "@/app/mercado/[[...secao]]/page";
import { AnuncioDetalhe } from "@/app/mercado/[[...secao]]/_components/anuncio";
import { Avisos } from "@/app/mercado/[[...secao]]/_components/avisos";
import { Carteira } from "@/app/mercado/[[...secao]]/_components/carteira";
import { Entrar } from "@/app/mercado/[[...secao]]/_components/entrar";
import { MercadoLista } from "@/app/mercado/[[...secao]]/_components/lista";
import { MeusAnuncios } from "@/app/mercado/[[...secao]]/_components/meus-anuncios";

import {
	type Resposta,
	type Upstream,
	rotas,
	subirUpstream,
} from "../comum/upstream";

let upstream: Upstream;

const agora = "2026-12-13T12:00:00.000Z";

const MAPA: Record<string, Resposta> = {
	"GET /stats": {
		body: {
			data: {
				characters: 10,
				accounts: 5,
				online: 2,
				measured_at: agora,
			},
		},
	},
	"GET /news": {
		body: {
			data: [
				{
					id: 1,
					slug: "nota",
					title: "Nota pública",
					summary: "Resumo",
					published_at: agora,
					pinned: false,
				},
			],
		},
	},
	"GET /news/nota": {
		body: {
			data: {
				slug: "nota",
				title: "Nota pública",
				summary: "Resumo",
				body_md: "Texto da notícia",
				published_at: agora,
			},
		},
	},
	"GET /ranking": {
		body: {
			data: [
				{
					id: 1,
					name: "Herói",
					class: 0,
					level: 10,
					exp: 20,
					guild_name: "Guilda",
				},
				{
					id: 2,
					name: "SemGuilda",
					class: 9,
					level: 5,
					exp: 6,
					guild_name: null,
				},
			],
		},
	},
	"GET /launcher": {
		body: {
			data: {
				version: "1.0.0",
				channel: "stable",
				manifest_url: "https://exemplo.test/m.json",
				manifest_sha256: "a".repeat(64),
				notes_md: "Notas",
				released_at: agora,
			},
		},
	},
	"GET /guides": {
		body: {
			data: [
				{
					slug: "guia",
					category: "classe",
					title: "Guia",
					published_at: agora,
				},
				{
					slug: "outro",
					category: "mapa",
					title: "Outro",
					published_at: agora,
				},
			],
		},
	},
	"GET /guides/guia": {
		body: {
			data: {
				slug: "guia",
				category: "classe",
				title: "Guia",
				body_md: "Texto do guia",
				published_at: agora,
			},
		},
	},
	"GET /items/5": {
		body: {
			data: {
				item_index: 5,
				name: "Espada",
				kind_slug: "arma",
				grade: 1,
				effect_names: ["dano"],
				effect_labels: ["Dano extra"],
				req_level: 1,
				req_str: 2,
				req_int: 3,
				req_dex: 4,
				req_con: 5,
				stat_source: "seed",
			},
		},
	},
	"GET /maps": {
		body: {
			data: [
				{
					map_id: 1,
					name: "Armia",
					region_id: 2,
					teleports: [{ id: 1, to_map_id: 2, to_x: 10, to_y: 20 }],
				},
				{
					map_id: 2,
					name: "Vazio",
					region_id: null,
					teleports: [],
				},
			],
		},
	},
	"GET /search": {
		body: {
			data: {
				items: [{ item_index: 5, name: "Espada" }],
				guides: [{ slug: "guia", title: "Guia" }],
				maps: [{ map_id: 1, name: "Armia" }],
			},
		},
	},
	"GET /characters/9/armory": {
		body: {
			data: {
				character: {
					character_id: "9",
					name: "Herói",
					class: 0,
					level: 10,
					tier: "A",
					content_version: 3,
					guild_id: "1",
					guild_name: "Guilda",
					guild_role: "líder",
				},
				equipment: [
					{
						slot: 5,
						item_index: 100,
						qty: 1,
						refine: 2,
						ancient: true,
						gem_effect: 3,
						gem_value: 4,
						flags: 0,
						name: "Espada",
						kind_slug: "arma",
						grade: 2,
						effect_names: ["dano"],
						effect_labels: ["Dano extra"],
						stat_source: "seed",
					},
					{
						slot: 0,
						item_index: 101,
						qty: 1,
						refine: 0,
						ancient: false,
						gem_effect: 0,
						gem_value: 0,
						flags: 0,
						name: null,
						kind_slug: null,
						grade: null,
						effect_names: null,
						effect_labels: null,
						stat_source: null,
					},
				],
				skills: [
					{
						category: 0,
						skill_index: 1,
						mastery: 2,
						name: "Golpe",
						lineage_name: "Linhagem",
					},
					{
						category: 1,
						skill_index: 2,
						mastery: 0,
						name: null,
						lineage_name: null,
					},
				],
			},
		},
	},
	"GET /portal-persons/7/consents": {
		body: {
			data: [
				{
					kind: "terms",
					version: "v1",
					granted_at: agora,
					revoked_at: null,
				},
				{
					kind: "privacy",
					version: "v1",
					granted_at: agora,
					revoked_at: agora,
				},
			],
		},
	},
	"GET /portal-persons/7/accounts": {
		body: {
			data: [
				{
					id: "55",
					slot: 1,
					login: "login",
					status: "active",
					role: "player",
					created_at: agora,
					characters: [],
				},
				{
					id: "56",
					slot: 2,
					login: "login2",
					status: "active",
					role: "player",
					created_at: agora,
					characters: [{ id: "9", name: "Herói", level: 10, class: 0 }],
				},
			],
		},
	},
	"GET /portal-persons/7/sessions": {
		body: {
			sessions: [
				{
					id: 3,
					created_at: agora,
					last_seen_at: agora,
					expires_at: agora,
					user_agent:
						"Navegador muito comprido para testar o corte de sessenta caracteres no texto",
				},
				{
					id: 4,
					created_at: agora,
					last_seen_at: agora,
					expires_at: agora,
					user_agent: null,
				},
			],
		},
	},
	"GET /portal-channels": {
		body: {
			data: [
				{
					group_id: 1,
					channel: 2,
					host: "h",
					status_url: "s",
					enabled: true,
					max_players: 100,
					maintenance: false,
					role: "player",
					note: "n",
					updated_at: agora,
				},
			],
		},
	},
	"GET /portal-audit": {
		body: {
			data: [
				{
					id: "1",
					occurred_at: agora,
					actor_kind: "staff",
					actor_id: null,
					action: "acao",
					target: "alvo",
					detail: null,
				},
				{
					id: "2",
					occurred_at: agora,
					actor_kind: "staff",
					actor_id: "7",
					action: "acao2",
					target: "alvo2",
					detail: "detalhe",
				},
			],
		},
	},
	"GET /portal-config-revisions": {
		body: {
			data: [
				{
					id: "1",
					author_kind: "staff",
					author_id: "7",
					note: "nota",
					created_at: agora,
					applied_at: null,
					changes: [
						{
							schema: "ops",
							table: "config",
							key: "x",
							old: null,
							new: "1",
						},
						{
							schema: "ops",
							table: "config",
							key: "y",
							old: "1",
							new: null,
						},
					],
				},
			],
		},
	},
	"GET /portal-accounts": {
		body: {
			data: [
				{
					id: "55",
					slot: 1,
					login: "login",
					status: "active",
					role: "player",
					created_at: agora,
					email: "p@example.test",
					person_id: "7",
				},
			],
		},
	},
	"GET /portal-accounts/55": {
		body: {
			data: {
				id: "55",
				slot: 1,
				login: "login",
				status: "active",
				role: "player",
				created_at: agora,
				last_login_at: null,
			},
		},
	},
	"GET /portal-accounts/56": {
		body: {
			data: {
				id: "56",
				slot: 2,
				login: "login2",
				status: "active",
				role: "player",
				created_at: agora,
				last_login_at: agora,
			},
		},
	},
	"GET /portal-characters": {
		body: {
			data: [
				{
					id: "9",
					name: "Herói",
					class: "TransKnight",
					level: 10,
					tier: 1,
					deleted_at: null,
					login: "login",
				},
				{
					id: "10",
					name: "Apagado",
					class: "Foema",
					level: 5,
					tier: 1,
					deleted_at: agora,
					login: "login2",
				},
			],
		},
	},
	"GET /portal-economy": {
		body: {
			data: [{ id: "55", login: "login", coin: 1000, ledger_rows: 2 }],
		},
	},
	"GET /portal-dashboard": {
		body: {
			data: {
				persons: 1,
				accounts: 2,
				characters: 3,
				online: 4,
				listings: 5,
				open_disputes: 6,
			},
		},
	},
	"GET /portal-news": {
		body: {
			data: [
				{
					id: "1",
					slug: "nota",
					title: "Nota",
					status: "published",
					pinned: false,
					published_at: agora,
					updated_at: agora,
				},
				{
					id: "2",
					slug: "rascunho",
					title: "Rascunho",
					status: "draft",
					pinned: false,
					published_at: null,
					updated_at: agora,
				},
			],
		},
	},
	"GET /portal-guides": {
		body: {
			data: [
				{
					id: "1",
					slug: "guia",
					category: "classe",
					title: "Guia",
					status: "published",
					published_at: agora,
					updated_at: agora,
				},
			],
		},
	},
	"GET /portal-releases": {
		body: {
			data: [
				{
					id: "1",
					channel: "stable",
					version: "1.0.0",
					manifest_url: "https://exemplo.test/m.json",
					manifest_sha256: "a".repeat(64),
					status: "published",
					released_at: agora,
					revoked_at: null,
				},
			],
		},
	},
	"GET /portal-market/listings": {
		body: {
			data: [
				{
					id: "10",
					kind: "venda",
					item_index: 100,
					qty: 1,
					refine: 0,
					ancient: false,
					price: 100,
					buyout_price: null,
					fee_bps: 500,
					ends_at: null,
					status: "ativo",
					bid_count: 0,
					created_at: agora,
					item_name: "Espada",
					grade: null,
					effect_names: null,
					stat_source: null,
					seller_account_id: "55",
				},
				{
					id: "11",
					kind: "leilao",
					item_index: 101,
					qty: 1,
					refine: 0,
					ancient: false,
					price: 200,
					buyout_price: null,
					fee_bps: 500,
					ends_at: agora,
					status: "ativo",
					bid_count: 2,
					created_at: agora,
					item_name: null,
					grade: null,
					effect_names: null,
					stat_source: null,
					seller_account_id: "55",
				},
			],
		},
	},
	"GET /portal-market/accounts/7/account": { body: { id: 55 } },
	"GET /portal-persons/7/account": { body: { id: 55 } },
	"GET /portal-market/listings/10": {
		body: {
			data: {
				id: "10",
				kind: "venda",
				item_index: 100,
				qty: 1,
				refine: 2,
				ancient: false,
				price: 100,
				buyout_price: null,
				fee_bps: 500,
				ends_at: null,
				status: "ativo",
				bid_count: 0,
				created_at: agora,
				item_name: "Espada",
				grade: "1",
				effect_names: null,
				stat_source: null,
				seller_account_id: "55",
			},
		},
	},
	"GET /portal-market/listings/11": {
		body: {
			data: {
				id: "11",
				kind: "leilao",
				item_index: 101,
				qty: 1,
				refine: 0,
				ancient: false,
				price: 200,
				buyout_price: null,
				fee_bps: 500,
				ends_at: agora,
				status: "ativo",
				bid_count: 2,
				created_at: agora,
				item_name: null,
				grade: null,
				effect_names: ["dano"],
				stat_source: "seed",
				seller_account_id: "55",
			},
		},
	},
	"GET /portal-market/listings/999": { status: 404, body: {} },
	"GET /portal-market/accounts/55/reputation": {
		body: {
			data: {
				sales_completed: 2,
				sales_disputed: 0,
				disputes_lost: 0,
				rating_sum: 9,
				rating_count: 2,
				average: "4.5",
			},
		},
	},
	"GET /portal-market/accounts/55/notifications": {
		body: {
			items: [
				{
					id: "1",
					kind: "vendido",
					ref_kind: "listing",
					ref_id: "10",
					item_name: "Espada",
					amount: null,
					read_at: null,
					created_at: agora,
				},
				{
					id: "2",
					kind: "outro",
					ref_kind: "listing",
					ref_id: "10",
					item_name: null,
					amount: "50",
					read_at: agora,
					created_at: agora,
				},
			],
			unread: 1,
		},
	},
	"GET /portal-market/accounts/55/wallet": {
		body: {
			data: { balance: "100", currency: "portal_credit", ledger_sum: "90" },
		},
	},
	"GET /portal-market/accounts/55/ledger": {
		body: {
			data: [
				{
					id: "1",
					kind: "credito",
					amount: 100,
					balance_after: 100,
					ref_kind: "x",
					ref_id: null,
					created_at: agora,
				},
			],
		},
	},
	"GET /portal-market/accounts/55/listings": {
		body: {
			data: [
				{
					id: "10",
					kind: "venda",
					item_index: 100,
					price: 100,
					status: "ativo",
					escrow_ref: "e",
					ends_at: null,
					created_at: agora,
				},
				{
					id: "11",
					kind: "leilao",
					item_index: 101,
					price: 200,
					status: "ativo",
					escrow_ref: "e2",
					ends_at: agora,
					created_at: agora,
				},
			],
		},
	},
	"GET /portal-market/disputes": {
		body: {
			data: [
				{
					id: "20",
					transaction_id: "4",
					reason_code: "outro",
					state: "aberta",
					resolution: null,
					created_at: agora,
					opened_by_account_id: "55",
					price_gross: 100,
				},
				{
					id: "21",
					transaction_id: "5",
					reason_code: "outro",
					state: "resolvida",
					resolution: "resolvida_vendedor",
					created_at: agora,
					opened_by_account_id: "55",
					price_gross: 200,
				},
			],
		},
	},
};

const sessaoAdmin = {
	personId: "7",
	email: "staff@example.test",
	role: "admin",
	displayName: "Staff",
	expiresAt: new Date(agora),
};

function usar(mapa: Record<string, Resposta>) {
	upstream.definir(rotas(mapa));
	upstream.limpar();
}

async function html(node: ReactNode | Promise<ReactNode>): Promise<string> {
	return renderToStaticMarkup(await node);
}

beforeAll(async () => {
	upstream = await subirUpstream(rotas(MAPA));
});

afterAll(async () => {
	await upstream.fechar();
});

beforeEach(() => {
	vi.clearAllMocks();
	m.getSession.mockResolvedValue(sessaoAdmin);
	m.requireSession.mockResolvedValue(sessaoAdmin);
	process.env.WYD_ADMIN_URL = upstream.url;
	process.env.WYD_ADMIN_TOKEN = "fixture-service-token";
	process.env.WYD_OPS_METRICS_URL = `${upstream.url}/metrics`;
	usar(MAPA);
});

afterEach(() => {
	delete process.env.WYD_ADMIN_URL;
	delete process.env.WYD_ADMIN_TOKEN;
	delete process.env.WYD_OPS_METRICS_URL;
});

describe("páginas públicas", () => {
	it("home mostra estatísticas e notícias, ou estado vazio", async () => {
		const cheia = await html(Home());
		expect(cheia).toContain("Nota pública");
		expect(cheia).toContain("Medido agora");
		usar({
			...MAPA,
			"GET /news": { body: { data: [] } },
		});
		const vazia = await html(Home());
		expect(vazia).toContain("Nenhuma notícia publicada.");
	});

	it("atlas, busca, download, notícias, rankings, guias e itens renderizam", async () => {
		expect(await html(AtlasPage())).toContain("Armia");
		expect(await html(AtlasPage())).toContain("Sem pinos de teleporte.");
		usar({ ...MAPA, "GET /maps": { body: { data: [] } } });
		expect(await html(AtlasPage())).toContain("atlas está vazio");

		usar(MAPA);
		expect(
			await html(
				SearchPage({ searchParams: Promise.resolve({ q: "espada" }) }),
			),
		).toContain("Espada");
		expect(
			await html(SearchPage({ searchParams: Promise.resolve({ q: "x" }) })),
		).toContain("Nada encontrado");
		usar({
			...MAPA,
			"GET /search": { body: { data: { items: [], guides: [], maps: [] } } },
		});
		expect(
			await html(SearchPage({ searchParams: Promise.resolve({ q: "nada" }) })),
		).toContain("Nada encontrado");

		usar(MAPA);
		expect(await html(DownloadPage())).toContain("Versão 1.0.0");
		usar({ ...MAPA, "GET /launcher": { status: 404, body: {} } });
		expect(await html(DownloadPage())).toContain("Nenhuma versão publicada");
		usar({
			...MAPA,
			"GET /launcher": {
				body: {
					data: {
						version: "1.0.0",
						channel: "stable",
						manifest_url: "https://exemplo.test/m.json",
						manifest_sha256: "a".repeat(64),
						notes_md: "",
						released_at: agora,
					},
				},
			},
		});
		expect(await html(DownloadPage())).not.toContain("body-text");

		usar(MAPA);
		expect(await html(NewsPage())).toContain("Nota pública");
		usar({ ...MAPA, "GET /news": { body: { data: [] } } });
		expect(await html(NewsPage())).toContain("Nenhuma notícia publicada");

		usar(MAPA);
		expect(await html(RankingsPage())).toContain("Herói");
		expect(await html(RankingsPage())).toContain("Guilda");
		usar({ ...MAPA, "GET /ranking": { body: { data: [] } } });
		expect(await html(RankingsPage())).toContain("Nenhum personagem");

		usar(MAPA);
		expect(await html(WikiPage())).toContain("classe");
		usar({ ...MAPA, "GET /guides": { body: { data: [] } } });
		expect(await html(WikiPage())).toContain("Nenhum guia publicado");

		usar(MAPA);
		expect(
			await html(GuidePage({ params: Promise.resolve({ slug: "guia" }) })),
		).toContain("Texto do guia");
		usar({ ...MAPA, "GET /guides/guia": { status: 404, body: {} } });
		await expect(
			GuidePage({ params: Promise.resolve({ slug: "guia" }) }),
		).rejects.toThrow("NOT_FOUND");

		usar(MAPA);
		expect(
			await html(ItemPage({ params: Promise.resolve({ id: "5" }) })),
		).toContain("Dano extra");
		expect(
			await html(ItemPage({ params: Promise.resolve({ id: "5" }) })),
		).toContain("seed");
		await expect(
			ItemPage({ params: Promise.resolve({ id: "abc" }) }),
		).rejects.toThrow("NOT_FOUND");
		usar({ ...MAPA, "GET /items/9": { status: 404, body: {} } });
		await expect(
			ItemPage({ params: Promise.resolve({ id: "9" }) }),
		).rejects.toThrow("NOT_FOUND");
	});

	it("notícia e personagem cobrem achado, ausência e filtros", async () => {
		usar(MAPA);
		expect(
			await html(NewsItem({ params: Promise.resolve({ slug: "nota" }) })),
		).toContain("Nota pública");
		usar({ ...MAPA, "GET /news/nota": { status: 404, body: {} } });
		await expect(
			NewsItem({ params: Promise.resolve({ slug: "nota" }) }),
		).rejects.toThrow("NOT_FOUND");

		usar(MAPA);
		const perfil = await html(
			CharacterPage({
				params: Promise.resolve({ id: "9" }),
				searchParams: Promise.resolve({
					ordem: "nome",
					categoria: "arma",
					texto: "espada",
					slot: "5",
					grau: "2",
				}),
			}),
		);
		expect(perfil).toContain("Herói");
		expect(perfil).toContain("Guilda");
		expect(perfil).toContain("Golpe");
		expect(perfil).toContain("de 16 slots com o filtro");
		const vazio = await html(
			CharacterPage({
				params: Promise.resolve({ id: "9" }),
				searchParams: Promise.resolve({
					ordem: "refino",
					categoria: "armadura",
					slot: "15",
					grau: "99",
					texto: "nada",
				}),
			}),
		);
		expect(vazio).toContain("Nenhum item corresponde ao filtro");
		const semFiltro = await html(
			CharacterPage({
				params: Promise.resolve({ id: "9" }),
				searchParams: Promise.resolve({}),
			}),
		);
		expect(semFiltro).toContain("vazio");
		await expect(
			CharacterPage({
				params: Promise.resolve({ id: "abc" }),
				searchParams: Promise.resolve({}),
			}),
		).rejects.toThrow("NOT_FOUND");
		expect(await characterMetadata()).toEqual({
			robots: { index: false, follow: false },
		});
	});

	it("robots, layout, 404 e formulários estáticos renderizam", async () => {
		expect(robots().rules).toEqual([
			{ userAgent: "*", allow: "/", disallow: ["/personagem/"] },
		]);
		const layout = await html(RootLayout({ children: <p>filho</p> }));
		expect(layout).toContain('lang="pt-BR"');
		expect(layout).toContain("Navegação principal");
		expect(await html(NotFound())).toContain("Página não encontrada");
		expect(await html(RegisterPage())).toContain("Criar conta");
		expect(await html(RecoverPage())).toContain("Recuperar acesso");
		expect(await html(<RegisterForm />)).toContain("Li e aceito");
		expect(await html(<RecoverForm />)).toContain("E-mail da conta");
		expect(await html(<ResetForm initialToken="token" />)).toContain(
			"Repita a nova senha",
		);
		expect(await html(<VerifyForm initialToken="token" />)).toContain(
			"Token de confirmação",
		);
		expect(await html(<LoginForm next="/conta" />)).toContain("Entrar");
		expect(await html(<ThemeToggle />)).toContain("Tema");
		expect(await html(<LogoutButton />)).toContain("Sair da conta");
		const loginPage = await html(
			LoginPage({ searchParams: Promise.resolve({ next: "/conta" }) }),
		);
		expect(loginPage).toContain("Esqueceu a senha");
		await html(
			LoginPage({ searchParams: Promise.resolve({ next: ["/a", "/b"] }) }),
		);
		const resetPage = await html(
			ResetPage({ searchParams: Promise.resolve({ token: "abc" }) }),
		);
		expect(resetPage).toContain("Redefinir senha");
		await html(
			ResetPage({ searchParams: Promise.resolve({ token: ["a", "b"] }) }),
		);
		const verifyPage = await html(
			VerifyPage({ searchParams: Promise.resolve({ token: "abc" }) }),
		);
		expect(verifyPage).toContain("Confirmar e-mail");
		await html(
			VerifyPage({ searchParams: Promise.resolve({ token: ["a", "b"] }) }),
		);
	});
});

describe("conta, componentes de formulário e helpers", () => {
	it("página da conta exige sessão e cobre papéis", async () => {
		const pagina = await html(AccountPage());
		expect(pagina).toContain("staff@example.test");
		expect(pagina).toContain("Administrador");
		m.requireSession.mockResolvedValueOnce({
			...sessaoAdmin,
			role: "outro",
		});
		const outro = await html(AccountPage());
		expect(outro).toContain("outro");
		m.requireSession.mockRejectedValueOnce(
			new Error("REDIRECT:/login?next=%2Fconta"),
		);
		await expect(AccountPage()).rejects.toThrow("REDIRECT");
	});

	it("seção da conta escolhe componente e metadados", async () => {
		const personagens = await AccountSection({
			params: Promise.resolve({ secao: "personagens" }),
		});
		expect(personagens).toBeTruthy();
		await AccountSection({ params: Promise.resolve({ secao: "seguranca" }) });
		await AccountSection({
			params: Promise.resolve({ secao: "consentimentos" }),
		});
		await expect(
			AccountSection({ params: Promise.resolve({ secao: "outra" }) }),
		).rejects.toThrow("NOT_FOUND");
		expect(
			await accountSectionMetadata({
				params: Promise.resolve({ secao: "personagens" }),
			}),
		).toEqual({ title: "Personagens" });
		expect(
			await accountSectionMetadata({
				params: Promise.resolve({ secao: "outra" }),
			}),
		).toEqual({ title: "Minha conta" });
	});

	it("componentes da conta cobrem listas vazias e preenchidas", async () => {
		expect(await html(await Consentimentos({ personId: "7" }))).toContain(
			"Histórico de consentimentos",
		);
		expect(await html(await ContasDeJogo({ personId: "7" }))).toContain(
			"Sem personagem visível",
		);
		expect(await html(await Sessoes({ personId: "7" }))).toContain(
			"Revogar todas",
		);
		usar({
			...MAPA,
			"GET /portal-persons/7/consents": { body: { data: [] } },
			"GET /portal-persons/7/accounts": { body: { data: [] } },
			"GET /portal-persons/7/sessions": { body: { sessions: [] } },
		});
		expect(await html(await ContasDeJogo({ personId: "7" }))).toContain(
			"Nenhuma conta de jogo ainda",
		);
		expect(await html(await Sessoes({ personId: "7" }))).toContain(
			"Nenhuma sessão viva",
		);
	});

	it("componentes de formulário e utilitários puros", async () => {
		expect(
			await html(
				<>
					<Field label="E-mail" name="email" required />
					<CheckField label="Aceito" name="ok" />
					<FormStatus />
					<FormStatus message="feito" />
					<FormStatus error="falhou" />
					<SubmitButton pending={false}>Enviar</SubmitButton>
					<SubmitButton pending>Enviar</SubmitButton>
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
				</>,
			),
		).toContain("Salvar");
		expect(safeNext("/conta")).toBe("/conta");
		expect(safeNext("//fora")).toBe("/conta");
		expect(safeNext("https://fora")).toBe("/conta");
		expect(safeNext(undefined)).toBe("/conta");
		const fetchMock = vi
			.fn()
			.mockResolvedValueOnce(
				new Response(JSON.stringify({ ok: true }), { status: 200 }),
			)
			.mockResolvedValueOnce(new Response("não-json", { status: 400 }));
		vi.stubGlobal("fetch", fetchMock);
		try {
			expect(await postJson("/api/x", { a: 1 })).toEqual({
				ok: true,
				status: 200,
				data: { ok: true },
			});
			expect(await postJson("/api/x", {})).toEqual({
				ok: false,
				status: 400,
				data: {},
			});
		} finally {
			vi.unstubAllGlobals();
		}
		expect(
			messageOf(
				{
					ok: false,
					status: 422,
					data: { fields: [{ path: "x", message: "campo" }] },
				},
				"fallback",
			),
		).toBe("campo");
		expect(
			messageOf(
				{ ok: false, status: 400, data: { error: "erro" } },
				"fallback",
			),
		).toBe("erro");
		expect(
			messageOf(
				{ ok: false, status: 400, data: { message: "mensagem" } },
				"fallback",
			),
		).toBe("mensagem");
		expect(messageOf({ ok: false, status: 400, data: {} }, "fallback")).toBe(
			"fallback",
		);
		expect(moneyAdmin(1000)).toBe("1.000");
	});
});

describe("páginas e componentes do admin", () => {
	it("AdminPage protege acesso e despacha todas as seções", async () => {
		await expect(
			AdminPage({ params: Promise.resolve({ secao: [] }) }),
		).resolves.toBeTruthy();
		m.getSession.mockResolvedValueOnce(null);
		await expect(
			AdminPage({ params: Promise.resolve({ secao: [] }) }),
		).rejects.toThrow("REDIRECT:/login?next=/admin");
		m.getSession.mockResolvedValueOnce({ ...sessaoAdmin, role: "member" });
		await expect(
			AdminPage({ params: Promise.resolve({ secao: [] }) }),
		).rejects.toThrow("FORBIDDEN");

		const caminhos: string[][] = [
			[],
			["canais"],
			["logs"],
			["config"],
			["monitoramento", "jogadores"],
			["monitoramento"],
			["jogadores"],
			["contas"],
			["contas", "55"],
			["contas"],
			["economia"],
			["seguranca"],
			["conteudo", "noticias"],
			["conteudo", "wydpedia"],
			["launcher"],
			["mercado"],
			["mercado", "disputas"],
			["desconhecida"],
		];
		for (const secao of caminhos) {
			const elemento = await AdminPage({
				params: Promise.resolve({ secao }),
			});
			expect(elemento).toBeTruthy();
		}
		const desconhecida = await AdminPage({
			params: Promise.resolve({ secao: ["desconhecida"] }),
		});
		expect(await html(desconhecida)).toContain(
			"Seção administrativa não encontrada",
		);
		expect(await html(await Overview())).toContain("Painel administrativo");
	});

	it("componentes do admin renderizam dados e estados vazios", async () => {
		expect(await html(await Channels())).toContain("Alterar canal");
		expect(await html(await Logs())).toContain("acao2");
		expect(await html(await Config())).toContain("Revisão #1");
		expect(await html(await Players())).toContain("Apagado");
		expect(await html(await Accounts())).toContain("p@example.test");
		expect(await html(await AccountDetail({ id: "55" }))).toContain("Conta 55");
		expect(await html(await AccountDetail({ id: "56" }))).toContain("login2");
		expect(await html(await AccountDetail({}))).toContain(
			"Conta não encontrada",
		);
		expect(await html(await Economy())).toContain("1.000");
		expect(await html(await Security({ personId: "7" }))).toContain(
			"pessoa #7",
		);
		expect(await html(await NewsAdmin())).toContain("Nota");
		expect(await html(await GuideAdmin())).toContain("Guia");
		expect(await html(await LauncherAdmin())).toContain("Publicar versão");
		expect(await html(await MarketAdmin())).toContain("Disputa #20");
		expect(await html(<Shell title="T">conteúdo</Shell>)).toContain("conteúdo");

		usar({
			...MAPA,
			"GET /portal-news": { body: { data: [] } },
			"GET /portal-guides": { body: { data: [] } },
			"GET /portal-market/disputes": { body: { data: [] } },
		});
		expect(await html(await NewsAdmin())).toContain(
			"Nenhuma notícia cadastrada",
		);
		expect(await html(await GuideAdmin())).toContain("Nenhum guia cadastrado");
		expect(await html(await MarketAdmin())).toContain("Nenhuma disputa");

		usar({
			...MAPA,
			"GET /portal-channels": { body: { data: [] } },
		});
		expect(await html(await Channels())).toContain("Alterar canal");
	});

	it("monitoramento cobre tela desconhecida, erro e métricas", async () => {
		expect(await html(await Monitoring({ screen: "jogadores" }))).toContain(
			"Não medido",
		);
		usar({
			...MAPA,
			"GET /metrics": {
				raw: "up 1\n",
				headers: { "content-type": "text/plain" },
			},
		});
		process.env.WYD_OPS_METRICS_URL = `${upstream.url}/metrics`;
		expect(await html(await Monitoring({ screen: "economia" }))).toContain(
			"Amostra de",
		);
		expect(await html(await Monitoring({ screen: "inexistente" }))).toContain(
			"Tela de monitoramento inválida",
		);
	});
});

describe("páginas e componentes do mercado", () => {
	it("MarketPage despacha seções e exige login quando precisa", async () => {
		await MarketPage({ params: Promise.resolve({ secao: [] }) });
		await MarketPage({ params: Promise.resolve({ secao: ["carteira"] }) });
		await MarketPage({ params: Promise.resolve({ secao: ["minhas"] }) });
		await MarketPage({ params: Promise.resolve({ secao: ["notificacoes"] }) });
		await MarketPage({ params: Promise.resolve({ secao: ["10"] }) });
		await expect(
			MarketPage({ params: Promise.resolve({ secao: ["abc"] }) }),
		).rejects.toThrow("NOT_FOUND");
		m.getSession.mockResolvedValueOnce(null);
		await MarketPage({ params: Promise.resolve({ secao: ["carteira"] }) });
		expect(await html(Entrar())).toContain("Entre na sua conta");
		expect(await html(await MercadoLista())).toContain("Espada");
		usar({ ...MAPA, "GET /portal-market/listings": { body: { data: [] } } });
		expect(await html(await MercadoLista())).toContain("Nenhum anúncio ativo");
	});

	it("detalhe do anúncio cobre compra, lance, login e 404", async () => {
		usar(MAPA);
		expect(
			await html(await AnuncioDetalhe({ id: "10", personId: "7" })),
		).toContain("Comprar");
		expect(await html(await AnuncioDetalhe({ id: "10" }))).toContain(
			"Entre para comprar",
		);
		expect(
			await html(await AnuncioDetalhe({ id: "11", personId: "7" })),
		).toContain("Dar lance");
		await expect(AnuncioDetalhe({ id: "999", personId: "7" })).rejects.toThrow(
			"NOT_FOUND",
		);
	});

	it("avisos, carteira e meus anúncios cobrem sessão vazia e preenchida", async () => {
		usar(MAPA);
		expect(await html(await Avisos({}))).toContain("Entre na sua conta");
		expect(await html(await Carteira({}))).toContain("Entre na sua conta");
		expect(await html(await MeusAnuncios({}))).toContain("Entre na sua conta");
		expect(await html(await Avisos({ personId: "7" }))).toContain("não lidos");
		expect(await html(await Carteira({ personId: "7" }))).toContain(
			"Soma do ledger",
		);
		expect(await html(await MeusAnuncios({ personId: "7" }))).toContain(
			"Anunciar item",
		);
		usar({
			...MAPA,
			"GET /portal-market/accounts/55/notifications": {
				body: { items: [], unread: 0 },
			},
			"GET /portal-market/accounts/55/listings": { body: { data: [] } },
			"GET /portal-market/accounts/55/ledger": { body: { data: [] } },
		});
		expect(await html(await Avisos({ personId: "7" }))).toContain(
			"Nenhum aviso",
		);
		expect(await html(await MeusAnuncios({ personId: "7" }))).toContain(
			"Nenhum anúncio",
		);
	});

	it("perfil e habilidades renderizam componentes isolados", async () => {
		expect(instanteUTC(new Date(agora))).toBe("2026-12-13 12:00:00 UTC");
		expect(
			await html(
				<PerfilCabecalho
					character={{
						character_id: "9",
						name: "Herói",
						class: 0,
						level: 10,
						tier: "A",
						content_version: 3,
						guild_id: null,
						guild_name: null,
						guild_role: null,
					}}
				/>,
			),
		).toContain("sem guilda");
		const equipamento = await html(
			<EquipamentoCartao
				characterId="9"
				equipment={[]}
				filtro={{ termo: "" }}
			/>,
		);
		expect(equipamento).toContain("Slot");
		expect(await html(<HabilidadesCartao skills={[]} />)).toContain(
			"Nenhuma habilidade aprendida",
		);
		expect(
			await html(
				<PerfilCabecalho
					character={{
						character_id: "9",
						name: "Herói",
						class: 0,
						level: 10,
						tier: "A",
						content_version: 3,
						guild_id: "1",
						guild_name: "Guilda",
						guild_role: "líder",
					}}
				/>,
			),
		).toContain("guilda Guilda");
	});
});
