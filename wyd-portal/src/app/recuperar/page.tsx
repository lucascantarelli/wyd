import Link from "next/link";

import { RecoverForm } from "@/app/_components/recover-form";

export const metadata = { title: "Recuperar acesso" };

export default function RecoverPage() {
  return (
    <main className="page auth-page">
      <section className="card auth-card">
        <p className="eyebrow">Recuperação</p>
        <h1>Recuperar acesso</h1>
        <p className="lead">
          Informe o e-mail da conta. A resposta é a mesma exista ou não o cadastro, para não
          revelar quem tem conta no servidor.
        </p>
        <RecoverForm />
        <p className="hint">
          Lembrou a senha? <Link href="/login">Voltar ao login</Link>
        </p>
      </section>
    </main>
  );
}
