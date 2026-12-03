import Link from "next/link";

import { LoginForm } from "@/app/_components/login-form";

export const metadata = { title: "Entrar" };

export default async function LoginPage({
  searchParams,
}: {
  searchParams: Promise<{ next?: string | string[] }>;
}) {
  const params = await searchParams;
  const next = Array.isArray(params.next) ? params.next[0] : params.next;

  return (
    <main className="page auth-page">
      <section className="card auth-card">
        <p className="eyebrow">Acesso</p>
        <h1>Entrar</h1>
        <p className="lead">Use o e-mail confirmado no cadastro.</p>
        <LoginForm next={next} />
        <p className="hint">
          Esqueceu a senha? <Link href="/recuperar">Recuperar acesso</Link>
        </p>
        <p className="hint">
          Ainda não tem conta? <Link href="/cadastro">Criar conta</Link>
        </p>
      </section>
    </main>
  );
}
