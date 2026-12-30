import { pedirLista } from "@/adaptadores/saida/gateway/portal";

export interface CanalPortalBruto {
	group_id: number;
	channel: number;
	host: string | null;
	status_url: string | null;
	enabled: boolean;
	maintenance: boolean | null;
	updated_at: string | null;
}

export interface CanalPublico {
	group_id: number;
	channel: number;
	host: string;
	status_url: string;
	enabled: boolean;
	maintenance: boolean;
}

export interface ListaCanaisPublica {
	list_version: string;
	channels: CanalPublico[];
}

/**
 * Lista pública de canais para o launcher.
 *
 * O gateway é o dono do SQL; o portal só remove nota/auditoria e devolve a versão da lista
 * (`maior updated_at`), usada pelo launcher no cache local. Canal desabilitado/manutenção
 * continua na lista para o launcher decidir o que publicar sem esconder configuração.
 */
export async function publicChannels(): Promise<ListaCanaisPublica> {
	const rows = await pedirLista<CanalPortalBruto>("GET", "/portal-channels");
	const channels = rows
		.filter(
			(row) => Number.isInteger(row.group_id) && Number.isInteger(row.channel),
		)
		.map((row) => ({
			group_id: row.group_id,
			channel: row.channel,
			host: row.host ?? "",
			status_url: row.status_url ?? "",
			enabled: Boolean(row.enabled),
			maintenance: Boolean(row.maintenance),
		}));
	const list_version = rows.reduce(
		(maior, row) =>
			typeof row.updated_at === "string" && row.updated_at > maior
				? row.updated_at
				: maior,
		"",
	);
	return { list_version, channels };
}
