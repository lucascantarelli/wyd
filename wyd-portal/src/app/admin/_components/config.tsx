import { configRevisions } from "@/aplicacao/caso_de_uso/admin";

import { Shell } from "./shell";

export async function Config() {
	const rows = await configRevisions();
	return (
		<Shell title="Configuração e revisões">
			{rows.map((row) => (
				<article className="card" key={row.id}>
					<h2>Revisão #{row.id}</h2>
					<p className="hint">
						{row.created_at.toLocaleString("pt-BR")} · {row.note}
					</p>
					<ul>
						{row.changes.map((change) => (
							<li key={`${change.schema}.${change.table}:${change.key}`}>
								{change.schema}.{change.table}:{change.key} —{" "}
								{change.old ?? "∅"} → {change.new ?? "∅"}
							</li>
						))}
					</ul>
				</article>
			))}
		</Shell>
	);
}
