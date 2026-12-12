import Link from "next/link";

import { ApiForm } from "@/componentes/api-form";
import { listGameAccounts } from "@/aplicacao/caso_de_uso/conta";

/** Contas de jogo da pessoa e o formulário que cria a próxima. */
export async function ContasDeJogo({ personId }: { personId: string }) {
	const accounts = await listGameAccounts(personId);
	const slots = accounts.length;
	return (
		<>
			<section className="card">
				<h2>Contas de jogo</h2>
				<p className="hint">
					{slots} de 5 vagas ocupadas. A sexta conta é recusada com a mensagem
					de vaga.
				</p>
				{accounts.length === 0 ? <p>Nenhuma conta de jogo ainda.</p> : null}
				{accounts.map((account) => (
					<article key={account.id} className="notice">
						<strong>
							#{account.slot} {account.login}
						</strong>{" "}
						<span className="chip">{account.status}</span>
						{account.characters.length === 0 ? (
							<p className="hint">Sem personagem visível.</p>
						) : (
							<ul>
								{account.characters.map((character) => (
									<li key={character.id}>
										<Link href={`/personagem/${character.id}`}>
											{character.name}
										</Link>{" "}
										— nível {character.level}
									</li>
								))}
							</ul>
						)}
					</article>
				))}
			</section>
			<section className="card">
				<h2>Criar conta de jogo</h2>
				<ApiForm
					endpoint="/api/conta/personagens"
					submit="Criar conta"
					success="Conta de jogo criada."
					fields={[
						{
							name: "login",
							label: "Login",
							required: true,
							placeholder: "4 a 16 caracteres",
						},
						{
							name: "password",
							label: "Senha do jogo",
							type: "password",
							required: true,
						},
						{
							name: "pin",
							label: "PIN de 4 dígitos",
							type: "password",
							required: true,
						},
					]}
				/>
			</section>
		</>
	);
}
