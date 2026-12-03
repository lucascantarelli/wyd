import Link from "next/link";

export default function NotFound() {
  return (
    <main className="page auth-page">
      <section className="card auth-card">
        <p className="eyebrow">404</p>
        <h1>Página não encontrada</h1>
        <p className="lead">O endereço não existe ou saiu do portal.</p>
        <Link className="button" href="/">
          Voltar ao início
        </Link>
      </section>
    </main>
  );
}
