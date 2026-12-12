import { accountForPerson } from "@/aplicacao/caso_de_uso/conta";
import {
	dataHora,
	ledger,
	money,
	wallet,
} from "@/aplicacao/caso_de_uso/mercado";
import { Entrar } from "./entrar";

/** Carteira da conta: saldo e extrato do ledger. */
export async function Carteira({ personId }: { personId?: string }) {
	if (!personId) return <Entrar />;
	const accountId = await accountForPerson(personId);
	const [current, entries] = await Promise.all([
		wallet(accountId),
		ledger(accountId),
	]);
	return (
		<main className="page">
			<p className="eyebrow">Carteira</p>
			<h1>{money(current.balance)} créditos</h1>
			<p>
				Soma do ledger: {money(current.ledgerSum)}. Saldo e extrato precisam
				coincidir.
			</p>
			<div className="table-wrap">
				<table className="table">
					<thead>
						<tr>
							<th>Tipo</th>
							<th>Valor</th>
							<th>Saldo</th>
							<th>Quando</th>
						</tr>
					</thead>
					<tbody>
						{entries.map((entry) => (
							<tr key={entry.id}>
								<td>{entry.kind}</td>
								<td>{money(entry.amount)}</td>
								<td>{money(entry.balance_after)}</td>
								<td>{dataHora(entry.created_at)}</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
		</main>
	);
}
