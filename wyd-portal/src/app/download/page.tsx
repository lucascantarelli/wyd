import { ultimaVersao } from "@/aplicacao/caso_de_uso/download";
import { GatewayLeitura } from "@/adaptadores/saida/gateway/leitura";

export const dynamic = "force-dynamic";
export const metadata = { title: "Download" };

export default async function DownloadPage() {
	const leitura = new GatewayLeitura();
	const release = await ultimaVersao(leitura);
	return (
		<main className="page">
			<p className="eyebrow">Cliente</p>
			<h1>Download</h1>
			{!release ? (
				<p>Nenhuma versão publicada ainda.</p>
			) : (
				<section className="card">
					<h2>
						Versão {release.version} · {release.channel}
					</h2>
					<p className="hint">
						Publicada em {release.released_at.toLocaleString("pt-BR")}.
					</p>
					<p>
						Manifesto: <code>{release.manifest_url}</code>
					</p>
					<p>
						SHA-256: <code>{release.manifest_sha256}</code>
					</p>
					<a className="button" href={release.manifest_url}>
						Abrir manifesto assinado
					</a>
					{release.notes_md ? (
						<pre className="body-text">{release.notes_md}</pre>
					) : null}
				</section>
			)}
		</main>
	);
}
