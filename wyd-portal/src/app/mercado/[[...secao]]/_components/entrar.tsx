import Link from "next/link";

/** Convite de login das seções do mercado que exigem sessão. */
export function Entrar() {
	return (
		<main className="page">
			<h1>Entre na sua conta</h1>
			<p>
				<Link className="button" href="/login">
					Entrar
				</Link>
			</p>
		</main>
	);
}
