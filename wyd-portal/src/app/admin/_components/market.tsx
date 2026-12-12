import { disputes } from "@/aplicacao/caso_de_uso/mercado";
import { ApiForm } from "@/componentes/api-form";

import { money } from "./format";
import { Shell } from "./shell";

export async function MarketAdmin() {
	const rows = await disputes();
	return (
		<Shell title="Mercado · disputas">
			{rows.length === 0 ? <p>Nenhuma disputa.</p> : null}
			{rows.map((row) => (
				<article className="card" key={row.id}>
					<h2>
						Disputa #{row.id} · {row.state}
					</h2>
					<p>
						{row.reason_code} · transação {row.transaction_id} ·{" "}
						{money(row.price_gross)} créditos
					</p>
					{["aberta", "em_analise"].includes(row.state) ? (
						<ApiForm
							endpoint={`/api/mercado/disputas/${row.id}/decidir`}
							submit="Decidir"
							success="Decisão auditada."
							fields={[
								{
									name: "resolution",
									label: "Desfecho",
									defaultValue: "resolvida_comprador",
									options: [
										{
											value: "resolvida_comprador",
											label: "Favor comprador (estorno)",
										},
										{
											value: "resolvida_vendedor",
											label: "Favor vendedor (liberação)",
										},
									],
								},
								{ name: "mfa", label: "Código TOTP", required: true },
							]}
						/>
					) : null}
				</article>
			))}
		</Shell>
	);
}
