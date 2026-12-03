import Link from "next/link";

export default function Home() {
  return (
    <main className="page">
      <section className="hero">
        <div className="hero-copy">
          <p className="eyebrow">Servidor privado · build 7662</p>
          <h1>Sua conta, seu personagem, uma sessão revogável.</h1>
          <p className="lead">
            O portal concentra o acesso à conta do WYD 1.0.0. Cadastre-se, confirme o e-mail e
            entre com uma sessão que o servidor pode revogar a qualquer momento.
          </p>
          <div className="actions">
            <Link className="button" href="/cadastro">
              Criar conta
            </Link>
            <Link className="button button-ghost" href="/login">
              Já tenho conta
            </Link>
          </div>
        </div>
        <aside className="hero-panel" aria-label="Estado da fundação do portal">
          <p className="panel-title">Fundação F0</p>
          <ul className="checklist">
            <li>Cadastro com Argon2id</li>
            <li>Confirmação de e-mail</li>
            <li>Sessão httpOnly revogável</li>
            <li>Recuperação de senha</li>
            <li>Temas claro e escuro</li>
          </ul>
          <p className="panel-note">
            A área administrativa, a armaria e o mercado entram nas fatias seguintes.
          </p>
        </aside>
      </section>

      <section className="feature-grid" aria-label="Como o acesso funciona">
        <article className="feature">
          <p className="feature-index">01</p>
          <h2>Cadastro verificável</h2>
          <p>
            A conta nasce pendente, com consentimentos registrados e um token de confirmação que
            expira em 24 horas.
          </p>
        </article>
        <article className="feature">
          <p className="feature-index">02</p>
          <h2>Senha fora do alcance</h2>
          <p>
            A senha é guardada como hash Argon2id. O cookie de sessão é httpOnly e não carrega
            senha, hash nem token de jogo.
          </p>
        </article>
        <article className="feature">
          <p className="feature-index">03</p>
          <h2>Revogação real</h2>
          <p>
            Sair ou redefinir a senha marca a sessão no banco. Um cookie antigo deixa de abrir a
            área da conta.
          </p>
        </article>
      </section>
    </main>
  );
}
