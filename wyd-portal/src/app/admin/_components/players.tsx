import Link from "next/link";
import { characters } from "@/aplicacao/caso_de_uso/admin";
import { ApiForm } from "@/componentes/api-form";
import { nomeDaClasse } from "@/dominio/classe";

import { Shell } from "./shell";

export async function Players() {
	const rows = await characters();
	return (
		<Shell title="Jogadores">
			<div className="table-wrap">
				<table className="table">
					<thead>
						<tr>
							<th>ID</th>
							<th>Nome</th>
							<th>Classe</th>
							<th>Nível</th>
							<th>Conta</th>
							<th>Apagado</th>
						</tr>
					</thead>
					<tbody>
						{rows.map((row) => (
							<tr key={row.id}>
								<td>{row.id}</td>
								<td>
									<Link href={`/personagem/${row.id}`}>{row.name}</Link>
								</td>
								<td>{nomeDaClasse(row.class)}</td>
								<td>{row.level}</td>
								<td>{row.login}</td>
								<td>
									{row.deleted_at
										? row.deleted_at.toLocaleString("pt-BR")
										: "—"}
								</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
			<ApiForm
				endpoint="/api/admin/acoes"
				submit="Executar no wyd-admin"
				success="Ação enviada ao wyd-admin."
				extra={{ action: "moderacao" }}
				fields={[
					{ name: "accountId", label: "Conta", required: true },
					{
						name: "blocked",
						label: "Bloquear",
						defaultValue: "true",
						options: [
							{ value: "true", label: "Sim" },
							{ value: "false", label: "Não" },
						],
					},
					{
						name: "reason",
						label: "Motivo (obrigatório para bloquear)",
						required: true,
					},
					{ name: "mfa", label: "Código TOTP", required: true },
				]}
			/>
		</Shell>
	);
}
