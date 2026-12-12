import { listSessions } from "@/aplicacao/caso_de_uso/conta";
import { ActionButton } from "@/componentes/api-form";

/** Sessões vivas da pessoa, com o botão que revoga uma ou todas. */
export async function Sessoes({ personId }: { personId: string }) {
	const sessions = await listSessions(personId);
	return (
		<section className="card">
			<h2>Sessões vivas</h2>
			<p className="hint">
				Revogar derruba o cookie na próxima requisição, mesmo que a assinatura
				ainda valha.
			</p>
			{sessions.length === 0 ? <p>Nenhuma sessão viva.</p> : null}
			<div className="table-wrap">
				<table className="table">
					<thead>
						<tr>
							<th>Início</th>
							<th>Último sinal</th>
							<th>Navegador</th>
							<th />
						</tr>
					</thead>
					<tbody>
						{sessions.map((item) => (
							<tr key={item.id}>
								<td>{item.created_at.toLocaleString("pt-BR")}</td>
								<td>{item.last_seen_at.toLocaleString("pt-BR")}</td>
								<td>{item.user_agent?.slice(0, 60) ?? "—"}</td>
								<td>
									<ActionButton
										endpoint="/api/conta/seguranca"
										label="Revogar"
										payload={{ sessionId: item.id }}
									/>
								</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
			<ActionButton
				endpoint="/api/conta/seguranca"
				label="Revogar todas"
				payload={{ action: "revogar-todas" }}
			/>
		</section>
	);
}
