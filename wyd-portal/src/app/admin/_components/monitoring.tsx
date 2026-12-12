import { externalMetrics } from "@/aplicacao/caso_de_uso/admin";

import { Shell } from "./shell";

const SCREENS: Record<string, string> = {
	jogadores: "Jogadores online",
	economia: "Economia",
	logs: "Logs",
	eventos: "Eventos",
	launcher: "Launcher",
	alertas: "Alertas",
};

export async function Monitoring({ screen }: { screen: string }) {
	const data = await externalMetrics();
	if (!SCREENS[screen])
		return (
			<Shell title="Tela desconhecida">
				<p>Tela de monitoramento inválida.</p>
			</Shell>
		);
	return (
		<Shell title={`Monitoramento · ${SCREENS[screen]}`}>
			{data.error ? (
				<p className="notice">
					Não medido: {data.error}. Nenhum número é inventado.
				</p>
			) : (
				<>
					<p className="hint">
						Amostra de {data.measuredAt?.toLocaleString("pt-BR")} · fonte{" "}
						{data.source}
					</p>
					<div className="table-wrap">
						<table className="table">
							<thead>
								<tr>
									<th>Métrica</th>
									<th>Valor</th>
								</tr>
							</thead>
							<tbody>
								{Object.entries(data.data ?? {})
									.slice(0, 100)
									.map(([key, value]) => (
										<tr key={key}>
											<td>{key}</td>
											<td>{value}</td>
										</tr>
									))}
							</tbody>
						</table>
					</div>
				</>
			)}
		</Shell>
	);
}
