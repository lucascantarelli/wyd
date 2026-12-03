import { ResetForm } from "@/app/_components/reset-form";

export const metadata = { title: "Redefinir senha" };

export default async function ResetPage({
  searchParams,
}: {
  searchParams: Promise<{ token?: string | string[] }>;
}) {
  const params = await searchParams;
  const token = Array.isArray(params.token) ? params.token[0] : params.token;

  return (
    <main className="page auth-page">
      <section className="card auth-card">
        <p className="eyebrow">Nova credencial</p>
        <h1>Redefinir senha</h1>
        <p className="lead">
          O token é de uso único. Ao concluir, todas as sessões antigas da conta são revogadas.
        </p>
        <ResetForm initialToken={token ?? ""} />
      </section>
    </main>
  );
}
