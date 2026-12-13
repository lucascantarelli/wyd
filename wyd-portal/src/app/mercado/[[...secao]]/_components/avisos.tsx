import { accountForPerson } from "@/aplicacao/caso_de_uso/conta";
import {
	dataHora,
	notifications,
	textoNotificacao,
} from "@/aplicacao/caso_de_uso/mercado";
import { ActionButton } from "@/componentes/api-form";
import { Entrar } from "./entrar";

/** Central de avisos do mercado. */
export async function Avisos({ personId }: { personId?: string }) {
	if (!personId) return <Entrar />;
	const accountId = await accountForPerson(personId);
	const data = await notifications(accountId);
	return (
		<main className="page">
			<p className="eyebrow">Central de avisos</p>
			<h1>
				Avisos <span className="chip">{data.unread} não lidos</span>
			</h1>
			<ActionButton
				endpoint="/api/mercado/notificacoes"
				label="Marcar todos como lidos"
				payload={{}}
			/>
			{data.items.length === 0 ? (
				<p>Nenhum aviso.</p>
			) : (
				<ul>
					{data.items.map((item) => (
						<li key={item.id}>
							{item.read_at ? "•" : "●"} {textoNotificacao(item)} —{" "}
							{dataHora(item.created_at)}
						</li>
					))}
				</ul>
			)}
		</main>
	);
}
