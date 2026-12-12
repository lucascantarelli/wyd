import { ApiForm } from "@/componentes/api-form";
import { listConsents } from "@/aplicacao/caso_de_uso/conta";
import { termsVersion } from "@/infra/env";

/** Histórico de consentimentos e os botões que aceitam a versão corrente. */
export async function Consentimentos({ personId }: { personId: string }) {
	const consents = await listConsents(personId);
	return (
		<section className="card">
			<h2>Histórico de consentimentos</h2>
			<p className="hint">
				Aceitar uma versão nova acrescenta uma linha; o histórico não é
				sobrescrito.
			</p>
			<div className="table-wrap">
				<table className="table">
					<thead>
						<tr>
							<th>Tipo</th>
							<th>Versão</th>
							<th>Concedido</th>
							<th>Revogado</th>
						</tr>
					</thead>
					<tbody>
						{consents.map((item) => (
							<tr
								key={`${item.kind}-${item.version}-${item.granted_at.toISOString()}`}
							>
								<td>{item.kind}</td>
								<td>{item.version}</td>
								<td>{item.granted_at.toLocaleString("pt-BR")}</td>
								<td>{item.revoked_at?.toLocaleString("pt-BR") ?? "—"}</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
			<div className="grid-two">
				{["terms", "privacy"].map((kind) => (
					<ApiForm
						key={kind}
						endpoint="/api/conta/consentimentos"
						submit={`Aceitar ${kind === "terms" ? "termos" : "privacidade"} ${termsVersion()}`}
						extra={{ kind, version: termsVersion() }}
						fields={[]}
					/>
				))}
			</div>
		</section>
	);
}
