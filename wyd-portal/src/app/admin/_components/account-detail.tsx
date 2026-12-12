import { accountDetail } from "@/aplicacao/caso_de_uso/admin";

import { Shell } from "./shell";

export async function AccountDetail({ id }: { id?: string }) {
	const row = id ? await accountDetail(id) : null;
	return (
		<Shell title={`Conta ${id ?? ""}`}>
			{!row ? (
				<p>Conta não encontrada.</p>
			) : (
				<dl className="details">
					<div>
						<dt>Login</dt>
						<dd>{row.login}</dd>
					</div>
					<div>
						<dt>Slot</dt>
						<dd>{row.slot}</dd>
					</div>
					<div>
						<dt>Status</dt>
						<dd>{row.status}</dd>
					</div>
					<div>
						<dt>Último login</dt>
						<dd>{row.last_login_at?.toLocaleString("pt-BR") ?? "—"}</dd>
					</div>
				</dl>
			)}
			<p className="hint">
				A ficha administrativa não seleciona hash de senha, PIN, token nem
				sessão.
			</p>
		</Shell>
	);
}
