import { VerifyForm } from "@/app/_components/verify-form";

export const metadata = { title: "Confirmar e-mail" };

export default async function VerifyPage({
  searchParams,
}: {
  searchParams: Promise<{ token?: string | string[] }>;
}) {
  const params = await searchParams;
  const token = Array.isArray(params.token) ? params.token[0] : params.token;

  return (
    <main className="page auth-page">
      <section className="card auth-card">
        <p className="eyebrow">Ativação</p>
        <h1>Confirmar e-mail</h1>
        <p className="lead">
          Cole o token recebido no cadastro. Ele é de uso único e expira em 24 horas.
        </p>
        <VerifyForm initialToken={token ?? ""} />
      </section>
    </main>
  );
}
