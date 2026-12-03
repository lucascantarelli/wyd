import Link from "next/link";

import { RegisterForm } from "@/app/_components/register-form";

export const metadata = { title: "Criar conta" };

export default function RegisterPage() {
  return (
    <main className="page auth-page">
      <section className="card auth-card">
        <p className="eyebrow">Primeiro acesso</p>
        <h1>Criar conta</h1>
        <p className="lead">
          A conta fica pendente até a confirmação do e-mail. Depois disso, o login abre a área da
          conta e o cliente 7662 poderá usá-la.
        </p>
        <RegisterForm />
        <p className="hint">
          Já tem conta? <Link href="/login">Entrar</Link>
        </p>
      </section>
    </main>
  );
}
