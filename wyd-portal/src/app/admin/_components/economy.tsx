import { ApiForm } from "@/componentes/api-form";
import { economy } from "@/aplicacao/caso_de_uso/admin";

import { money } from "./format";
import { Shell } from "./shell";

export async function Economy() {
	const rows = await economy();
	return (
		<Shell title="Economia">
			<div className="table-wrap">
				<table className="table">
					<thead>
						<tr>
							<th>Conta</th>
							<th>Login</th>
							<th>Moeda</th>
							<th>Linhas no ledger</th>
						</tr>
					</thead>
					<tbody>
						{rows.map((row) => (
							<tr key={row.id}>
								<td>{row.id}</td>
								<td>{row.login}</td>
								<td>{money(row.coin)}</td>
								<td>{row.ledger_rows}</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
			<ApiForm
				endpoint="/api/admin/acoes"
				submit="Ajustar no wyd-admin"
				success="Ajuste enviado; o admin grava o ledger."
				extra={{ action: "economia" }}
				fields={[
					{ name: "accountId", label: "Conta", required: true },
					{
						name: "delta",
						label: "Delta (inteiro)",
						type: "number",
						required: true,
					},
					{ name: "reason", label: "Motivo", required: true },
					{ name: "mfa", label: "Código TOTP", required: true },
				]}
			/>
		</Shell>
	);
}
