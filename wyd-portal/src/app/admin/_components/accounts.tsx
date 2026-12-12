import Link from "next/link";

import { accounts } from "@/aplicacao/caso_de_uso/admin";

import { Shell } from "./shell";

export async function Accounts() {
	const rows = await accounts();
	return (
		<Shell title="Contas">
			<div className="table-wrap">
				<table className="table">
					<thead>
						<tr>
							<th>ID</th>
							<th>Login</th>
							<th>Pessoa</th>
							<th>E-mail</th>
							<th>Status</th>
							<th>Vagas</th>
						</tr>
					</thead>
					<tbody>
						{rows.map((row) => (
							<tr key={row.id}>
								<td>
									<Link href={`/admin/contas/${row.id}`}>{row.id}</Link>
								</td>
								<td>{row.login}</td>
								<td>{row.person_id}</td>
								<td>{row.email}</td>
								<td>{row.status}</td>
								<td>{row.slot}</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
		</Shell>
	);
}
