import Link from "next/link";
import { notFound } from "next/navigation";

import { ApiForm, ActionButton } from "@/app/_components/api-form";
import { requireSession } from "@/auth/session";
import { termsVersion } from "@/bff/env";
import { listConsents, listGameAccounts, listSessions } from "@/bff/dominio/conta";

export const dynamic = "force-dynamic";

const TITLES: Record<string, string> = {
  personagens: "Personagens",
  seguranca: "Segurança",
  consentimentos: "Consentimentos",
};

export async function generateMetadata({ params }: { params: Promise<{ secao: string }> }) {
  const { secao } = await params;
  return { title: TITLES[secao] ?? "Minha conta" };
}

export default async function AccountSection({ params }: { params: Promise<{ secao: string }> }) {
  const { secao } = await params;
  const session = await requireSession(`/conta/${secao}`);
  if (!TITLES[secao]) notFound();

  return (
    <main className="page">
      <p className="eyebrow">Área da conta</p>
      <h1>{TITLES[secao]}</h1>
      <p className="hint">
        <Link href="/conta">← Voltar para a conta</Link>
      </p>
      {secao === "personagens" ? <Characters personId={session.personId} /> : null}
      {secao === "seguranca" ? <Security personId={session.personId} /> : null}
      {secao === "consentimentos" ? <Consents personId={session.personId} /> : null}
    </main>
  );
}

async function Characters({ personId }: { personId: string }) {
  const accounts = await listGameAccounts(personId);
  const slots = accounts.length;
  return (
    <>
      <section className="card">
        <h2>Contas de jogo</h2>
        <p className="hint">{slots} de 5 vagas ocupadas. A sexta conta é recusada com a mensagem de vaga.</p>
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
                    <Link href={`/personagem/${character.id}`}>{character.name}</Link> — nível {character.level}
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
            { name: "login", label: "Login", required: true, placeholder: "4 a 16 caracteres" },
            { name: "password", label: "Senha do jogo", type: "password", required: true },
            { name: "pin", label: "PIN de 4 dígitos", type: "password", required: true },
          ]}
        />
      </section>
    </>
  );
}

async function Security({ personId }: { personId: string }) {
  const sessions = await listSessions(personId);
  return (
    <section className="card">
      <h2>Sessões vivas</h2>
      <p className="hint">Revogar derruba o cookie na próxima requisição, mesmo que a assinatura ainda valha.</p>
      {sessions.length === 0 ? <p>Nenhuma sessão viva.</p> : null}
      <div className="table-wrap">
        <table className="table">
          <thead>
            <tr><th>Início</th><th>Último sinal</th><th>Navegador</th><th /></tr>
          </thead>
          <tbody>
            {sessions.map((item) => (
              <tr key={item.id}>
                <td>{item.created_at.toLocaleString("pt-BR")}</td>
                <td>{item.last_seen_at.toLocaleString("pt-BR")}</td>
                <td>{item.user_agent?.slice(0, 60) ?? "—"}</td>
                <td>
                  <ActionButton endpoint="/api/conta/seguranca" label="Revogar" payload={{ sessionId: item.id }} />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <ActionButton endpoint="/api/conta/seguranca" label="Revogar todas" payload={{ action: "revogar-todas" }} />
    </section>
  );
}

async function Consents({ personId }: { personId: string }) {
  const consents = await listConsents(personId);
  return (
    <section className="card">
      <h2>Histórico de consentimentos</h2>
      <p className="hint">Aceitar uma versão nova acrescenta uma linha; o histórico não é sobrescrito.</p>
      <div className="table-wrap">
        <table className="table">
          <thead><tr><th>Tipo</th><th>Versão</th><th>Concedido</th><th>Revogado</th></tr></thead>
          <tbody>
            {consents.map((item, index) => (
              <tr key={`${item.kind}-${item.version}-${index}`}>
                <td>{item.kind}</td><td>{item.version}</td>
                <td>{item.granted_at.toLocaleString("pt-BR")}</td>
                <td>{item.revoked_at?.toLocaleString("pt-BR") ?? "—"}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <div className="grid-two">
        {["terms", "privacy"].map((kind) => (
          <ApiForm
            key={kind}
            endpoint="/api/conta/consentimentos"
            submit={`Aceitar ${kind === "terms" ? "termos" : "privacidade"} ${termsVersion()}`}
            extra={{ kind, version: termsVersion() }}
            fields={[]}
          />
        ))}
      </div>
    </section>
  );
}
