import { logs } from "@/aplicacao/caso_de_uso/admin";

import { Shell } from "./shell";

export async function Logs() {
	const rows = await logs();
	return (
		<Shell title="Logs de auditoria">
			<div className="table-wrap">
				<table className="table">
					<thead>
						<tr>
							<th>Quando</th>
							<th>Ator</th>
							<th>Ação</th>
							<th>Alvo</th>
							<th>Detalhe</th>
						</tr>
					</thead>
					<tbody>
						{rows.map((row) => (
							<tr key={row.id}>
								<td>{row.occurred_at.toLocaleString("pt-BR")}</td>
								<td>
									{row.actor_kind}:{row.actor_id ?? "—"}
								</td>
								<td>{row.action}</td>
								<td>{row.target}</td>
								<td>{row.detail ?? "—"}</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
		</Shell>
	);
}
