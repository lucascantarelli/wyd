import {
	listAllGuides,
	listAllNews,
	listReleases,
} from "@/aplicacao/caso_de_uso/cms";
import { ApiForm } from "@/componentes/api-form";

import { Shell } from "./shell";

export async function NewsAdmin() {
	const rows = await listAllNews();
	return (
		<Shell title="CMS · notícias">
			{rows.map((row) => (
				<article className="card" key={row.id}>
					<h2>{row.title}</h2>
					<p className="hint">
						{row.slug} · {row.status}
					</p>
					<ApiForm
						endpoint="/api/admin/conteudo"
						submit={row.status === "published" ? "Despublicar" : "Publicar"}
						extra={{
							action: "noticia",
							id: row.id,
							publish: row.status !== "published",
						}}
						fields={[{ name: "mfa", label: "Código TOTP", required: true }]}
					/>
				</article>
			))}
			{rows.length === 0 ? <p>Nenhuma notícia cadastrada.</p> : null}
		</Shell>
	);
}

export async function GuideAdmin() {
	const rows = await listAllGuides();
	return (
		<Shell title="CMS · WYDpedia">
			{rows.map((row) => (
				<article className="card" key={row.id}>
					<h2>{row.title}</h2>
					<p className="hint">
						{row.category} · {row.slug} · {row.status}
					</p>
					<ApiForm
						endpoint="/api/admin/conteudo"
						submit={row.status === "published" ? "Despublicar" : "Publicar"}
						extra={{
							action: "guia",
							id: row.id,
							publish: row.status !== "published",
						}}
						fields={[{ name: "mfa", label: "Código TOTP", required: true }]}
					/>
				</article>
			))}
			{rows.length === 0 ? <p>Nenhum guia cadastrado.</p> : null}
		</Shell>
	);
}

export async function LauncherAdmin() {
	const rows = await listReleases();
	return (
		<Shell title="CMS · launcher">
			<div className="table-wrap">
				<table className="table">
					<thead>
						<tr>
							<th>Versão</th>
							<th>Canal</th>
							<th>Status</th>
							<th>SHA-256</th>
						</tr>
					</thead>
					<tbody>
						{rows.map((row) => (
							<tr key={row.id}>
								<td>{row.version}</td>
								<td>{row.channel}</td>
								<td>{row.status}</td>
								<td>
									<code>{String(row.manifest_sha256).slice(0, 16)}…</code>
								</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
			<ApiForm
				endpoint="/api/admin/conteudo"
				submit="Publicar versão"
				success="Versão publicada."
				extra={{ action: "launcher" }}
				fields={[
					{
						name: "channel",
						label: "Canal",
						defaultValue: "stable",
						options: [
							{ value: "stable", label: "stable" },
							{ value: "beta", label: "beta" },
						],
					},
					{ name: "version", label: "Versão semver", required: true },
					{
						name: "manifestUrl",
						label: "URL HTTPS do manifesto",
						required: true,
					},
					{ name: "manifestSha256", label: "SHA-256 (64 hex)", required: true },
					{ name: "notesMd", label: "Notas" },
					{ name: "mfa", label: "Código TOTP", required: true },
				]}
			/>
		</Shell>
	);
}
