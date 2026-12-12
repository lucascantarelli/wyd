import { ApiForm } from "@/componentes/api-form";
import { channels } from "@/aplicacao/caso_de_uso/admin";

import { Shell } from "./shell";

export async function Channels() {
	const rows = await channels();
	return (
		<Shell title="Canais">
			<div className="table-wrap">
				<table className="table">
					<thead>
						<tr>
							<th>Grupo</th>
							<th>Canal</th>
							<th>Host</th>
							<th>Ativo</th>
							<th>Manutenção</th>
							<th>Máx.</th>
						</tr>
					</thead>
					<tbody>
						{rows.map((row) => (
							<tr key={`${row.group_id}-${row.channel}`}>
								<td>{row.group_id}</td>
								<td>{row.channel}</td>
								<td>{row.host}</td>
								<td>{String(row.enabled)}</td>
								<td>{String(row.maintenance)}</td>
								<td>{row.max_players}</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
			<section className="card">
				<h2>Alterar canal</h2>
				<ApiForm
					endpoint="/api/admin/canais"
					submit="Gravar revisão"
					success="Revisão e auditoria gravadas."
					fields={[
						{
							name: "groupId",
							label: "Grupo",
							type: "number",
							required: true,
							defaultValue: String(rows[0]?.group_id ?? 1),
						},
						{
							name: "channel",
							label: "Canal",
							type: "number",
							required: true,
							defaultValue: String(rows[0]?.channel ?? 1),
						},
						{
							name: "enabled",
							label: "Ativo",
							defaultValue: String(rows[0]?.enabled ?? true),
							options: [
								{ value: "true", label: "Sim" },
								{ value: "false", label: "Não" },
							],
						},
						{
							name: "maintenance",
							label: "Manutenção",
							defaultValue: String(rows[0]?.maintenance ?? false),
							options: [
								{ value: "true", label: "Sim" },
								{ value: "false", label: "Não" },
							],
						},
						{ name: "note", label: "Nota da revisão", required: true },
						{ name: "mfa", label: "Código TOTP", required: true },
					]}
				/>
			</section>
		</Shell>
	);
}
