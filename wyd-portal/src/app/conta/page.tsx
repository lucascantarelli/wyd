import { LogoutButton } from "@/app/_components/logout-button";
import { requireSession } from "@/auth/session";

export const dynamic = "force-dynamic";
export const metadata = { title: "Minha conta" };

const ROLE_LABEL: Record<string, string> = {
  member: "Jogador",
  moderator: "Moderador",
  admin: "Administrador",
};

export default async function AccountPage() {
  const session = await requireSession("/conta");
  const expires = new Intl.DateTimeFormat("pt-BR", {
    dateStyle: "short",
    timeStyle: "short",
  }).format(session.expiresAt);

  return (
    <main className="page">
      <section className="card account-card">
        <div className="account-head">
          <div>
            <p className="eyebrow">Área da conta</p>
            <h1>Olá, {session.displayName}</h1>
            <p className="lead">
              Esta página só abre com uma sessão viva em <code>portal.person_session</code>.
            </p>
          </div>
          <LogoutButton />
        </div>

        <dl className="details">
          <div>
            <dt>E-mail</dt>
            <dd>{session.email}</dd>
          </div>
          <div>
            <dt>Papel</dt>
            <dd>{ROLE_LABEL[session.role] ?? session.role}</dd>
          </div>
          <div>
            <dt>Sessão expira em</dt>
            <dd>{expires}</dd>
          </div>
          <div>
            <dt>Identificador</dt>
            <dd>#{session.personId}</dd>
          </div>
        </dl>

        <p className="actions">
          <a className="button" href="/conta/personagens">Personagens</a>
          <a className="button button-ghost" href="/conta/seguranca">Segurança</a>
          <a className="button button-ghost" href="/conta/consentimentos">Consentimentos</a>
        </p>
        <p className="hint">
          A sessão é única por navegador. Sair revoga este registro no banco; redefinir a senha
          revoga todos.
        </p>
      </section>
    </main>
  );
}
