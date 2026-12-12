import { logs } from "@/aplicacao/caso_de_uso/admin";

import { Shell } from "./shell";

export async function Security({ personId }: { personId: string }) {
	const rows = await logs(50);
	return (
		<Shell title="Segurança">
			<p>
				Segundo fator obrigatório nas ações; o passo TOTP aceito é gravado e o
				mesmo código não vale duas vezes.
			</p>
			<p className="hint">Sessão administrativa: pessoa #{personId}.</p>
			<div className="table-wrap">
				<table className="table">
					<thead>
						<tr>
							<th>Ação</th>
							<th>Alvo</th>
							<th>Quando</th>
						</tr>
					</thead>
					<tbody>
						{rows.map((row) => (
							<tr key={row.id}>
								<td>{row.action}</td>
								<td>{row.target}</td>
								<td>{row.occurred_at.toLocaleString("pt-BR")}</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
		</Shell>
	);
}
