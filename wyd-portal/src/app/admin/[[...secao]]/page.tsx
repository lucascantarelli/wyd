import Link from "next/link";
import { forbidden, redirect } from "next/navigation";

import { ApiForm } from "@/app/_components/api-form";
import { getSession } from "@/auth/session";
import { requireStaff } from "@/auth/staff";
import {
  accountDetail, accounts, channels, characters, configRevisions, dashboard, economy,
  externalMetrics, logs,
} from "@/bff/dominio/admin";
import { listAllGuides, listAllNews, listReleases } from "@/bff/dominio/cms";
import { disputes } from "@/bff/dominio/mercado";

export const dynamic = "force-dynamic";

function money(value: string | number) {
  return new Intl.NumberFormat("pt-BR").format(Number(value));
}

export default async function AdminPage({ params }: { params: Promise<{ secao?: string[] }> }) {
  const session = await getSession();
  if (!session) redirect("/login?next=/admin");
  try {
    await requireStaff(session.role);
  } catch {
    forbidden();
  }
  const { secao = [] } = await params;
  const path = secao.join("/");

  if (path === "") return <Overview />;
  if (path === "canais") return <Channels />;
  if (path === "logs") return <Logs />;
  if (path === "config") return <Config />;
  if (path.startsWith("monitoramento/")) return <Monitoring screen={path.split("/")[1]} />;
  if (path === "jogadores") return <Players />;
  if (path === "contas") return <Accounts />;
  if (path.startsWith("contas/")) return <AccountDetail id={secao[1]} />;
  if (path === "economia") return <Economy />;
  if (path === "seguranca") return <Security personId={session.personId} />;
  if (path === "conteudo/noticias") return <NewsAdmin />;
  if (path === "conteudo/wydpedia") return <GuideAdmin />;
  if (path === "launcher") return <LauncherAdmin />;
  if (path === "mercado" || path === "mercado/disputas") return <MarketAdmin />;
  return <main className="page"><h1>Seção administrativa não encontrada</h1><Link href="/admin">← Admin</Link></main>;
}

function Shell({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <main className="page">
      <p className="eyebrow">Staff · sessão com segundo fator nas ações</p>
      <h1>{title}</h1>
      <nav className="site-nav" aria-label="Admin">
        <Link href="/admin">Painel</Link>
        <Link href="/admin/canais">Canais</Link>
        <Link href="/admin/logs">Logs</Link>
        <Link href="/admin/config">Config</Link>
        <Link href="/admin/jogadores">Jogadores</Link>
        <Link href="/admin/contas">Contas</Link>
        <Link href="/admin/economia">Economia</Link>
        <Link href="/admin/conteudo/noticias">CMS</Link>
        <Link href="/admin/launcher">Launcher</Link>
        <Link href="/admin/mercado">Mercado</Link>
      </nav>
      {children}
    </main>
  );
}

async function Overview() {
  const data = await dashboard();
  return <Shell title="Painel administrativo">
    <div className="grid-two">
      <section className="card"><h2>Pessoas</h2><p>{data.persons}</p></section>
      <section className="card"><h2>Contas de jogo</h2><p>{data.accounts}</p></section>
      <section className="card"><h2>Personagens vivos</h2><p>{data.characters}</p></section>
      <section className="card"><h2>Online</h2><p>{data.online}</p></section>
      <section className="card"><h2>Anúncios ativos</h2><p>{data.listings}</p></section>
      <section className="card"><h2>Disputas abertas</h2><p>{data.open_disputes}</p></section>
    </div>
  </Shell>;
}

async function Channels() {
  const rows = await channels();
  return <Shell title="Canais">
    <div className="table-wrap"><table className="table">
      <thead><tr><th>Grupo</th><th>Canal</th><th>Host</th><th>Ativo</th><th>Manutenção</th><th>Máx.</th></tr></thead>
      <tbody>{rows.map((row) => <tr key={`${row.group_id}-${row.channel}`}><td>{row.group_id}</td><td>{row.channel}</td><td>{row.host}</td><td>{String(row.enabled)}</td><td>{String(row.maintenance)}</td><td>{row.max_players}</td></tr>)}</tbody>
    </table></div>
    <section className="card"><h2>Alterar canal</h2>
      <ApiForm endpoint="/api/admin/canais" submit="Gravar revisão" success="Revisão e auditoria gravadas."
        fields={[
          { name: "groupId", label: "Grupo", type: "number", required: true, defaultValue: String(rows[0]?.group_id ?? 1) },
          { name: "channel", label: "Canal", type: "number", required: true, defaultValue: String(rows[0]?.channel ?? 1) },
          { name: "enabled", label: "Ativo", defaultValue: String(rows[0]?.enabled ?? true), options: [{ value: "true", label: "Sim" }, { value: "false", label: "Não" }] },
          { name: "maintenance", label: "Manutenção", defaultValue: String(rows[0]?.maintenance ?? false), options: [{ value: "true", label: "Sim" }, { value: "false", label: "Não" }] },
          { name: "note", label: "Nota da revisão", required: true },
          { name: "mfa", label: "Código TOTP", required: true },
        ]} />
    </section>
  </Shell>;
}

async function Logs() {
  const rows = await logs();
  return <Shell title="Logs de auditoria">
    <div className="table-wrap"><table className="table">
      <thead><tr><th>Quando</th><th>Ator</th><th>Ação</th><th>Alvo</th><th>Detalhe</th></tr></thead>
      <tbody>{rows.map((row) => <tr key={row.id}><td>{row.occurred_at.toLocaleString("pt-BR")}</td><td>{row.actor_kind}:{row.actor_id ?? "—"}</td><td>{row.action}</td><td>{row.target}</td><td>{row.detail ?? "—"}</td></tr>)}</tbody>
    </table></div>
  </Shell>;
}

async function Config() {
  const rows = await configRevisions();
  return <Shell title="Configuração e revisões">
    {rows.map((row) => <article className="card" key={row.id}>
      <h2>Revisão #{row.id}</h2>
      <p className="hint">{row.created_at.toLocaleString("pt-BR")} · {row.note}</p>
      <ul>{row.changes.map((change, index) => <li key={index}>{change.schema}.{change.table}:{change.key} — {change.old ?? "∅"} → {change.new ?? "∅"}</li>)}</ul>
    </article>)}
  </Shell>;
}

async function Monitoring({ screen }: { screen: string }) {
  const data = await externalMetrics();
  const screens: Record<string, string> = {
    jogadores: "Jogadores online", economia: "Economia", logs: "Logs", eventos: "Eventos",
    launcher: "Launcher", alertas: "Alertas",
  };
  if (!screens[screen]) return <Shell title="Tela desconhecida"><p>Tela de monitoramento inválida.</p></Shell>;
  return <Shell title={`Monitoramento · ${screens[screen]}`}>
    {data.error ? <p className="notice">Não medido: {data.error}. Nenhum número é inventado.</p> : (
      <>
        <p className="hint">Amostra de {data.measuredAt?.toLocaleString("pt-BR")} · fonte {data.source}</p>
        <div className="table-wrap"><table className="table"><thead><tr><th>Métrica</th><th>Valor</th></tr></thead>
          <tbody>{Object.entries(data.data ?? {}).slice(0, 100).map(([key, value]) => <tr key={key}><td>{key}</td><td>{value}</td></tr>)}</tbody>
        </table></div>
      </>
    )}
  </Shell>;
}

async function Players() {
  const rows = await characters();
  return <Shell title="Jogadores">
    <div className="table-wrap"><table className="table">
      <thead><tr><th>ID</th><th>Nome</th><th>Classe</th><th>Nível</th><th>Conta</th><th>Apagado</th></tr></thead>
      <tbody>{rows.map((row) => <tr key={row.id}><td>{row.id}</td><td><Link href={`/personagem/${row.id}`}>{row.name}</Link></td><td>{row.class}</td><td>{row.level}</td><td>{row.login}</td><td>{row.deleted_at ? row.deleted_at.toLocaleString("pt-BR") : "—"}</td></tr>)}</tbody>
    </table></div>
    <ApiForm endpoint="/api/admin/acoes" submit="Executar no wyd-admin" success="Ação enviada ao wyd-admin."
      extra={{ action: "moderacao" }} fields={[
        { name: "accountId", label: "Conta", required: true },
        { name: "blocked", label: "Bloquear", defaultValue: "true", options: [{ value: "true", label: "Sim" }, { value: "false", label: "Não" }] },
        { name: "reason", label: "Motivo (obrigatório para bloquear)", required: true },
        { name: "mfa", label: "Código TOTP", required: true },
      ]} />
  </Shell>;
}

async function Accounts() {
  const rows = await accounts();
  return <Shell title="Contas">
    <div className="table-wrap"><table className="table">
      <thead><tr><th>ID</th><th>Login</th><th>Pessoa</th><th>E-mail</th><th>Status</th><th>Vagas</th></tr></thead>
      <tbody>{rows.map((row) => <tr key={row.id}><td><Link href={`/admin/contas/${row.id}`}>{row.id}</Link></td><td>{row.login}</td><td>{row.person_id}</td><td>{row.email}</td><td>{row.status}</td><td>{row.slot}</td></tr>)}</tbody>
    </table></div>
  </Shell>;
}

async function AccountDetail({ id }: { id?: string }) {
  const row = id ? await accountDetail(id) : null;
  return <Shell title={`Conta ${id ?? ""}`}>
    {!row ? <p>Conta não encontrada.</p> : <dl className="details">
      <div><dt>Login</dt><dd>{row.login}</dd></div><div><dt>Slot</dt><dd>{row.slot}</dd></div>
      <div><dt>Status</dt><dd>{row.status}</dd></div><div><dt>Último login</dt><dd>{row.last_login_at?.toLocaleString("pt-BR") ?? "—"}</dd></div>
    </dl>}
    <p className="hint">A ficha administrativa não seleciona hash de senha, PIN, token nem sessão.</p>
  </Shell>;
}

async function Economy() {
  const rows = await economy();
  return <Shell title="Economia">
    <div className="table-wrap"><table className="table">
      <thead><tr><th>Conta</th><th>Login</th><th>Moeda</th><th>Linhas no ledger</th></tr></thead>
      <tbody>{rows.map((row) => <tr key={row.id}><td>{row.id}</td><td>{row.login}</td><td>{money(row.coin)}</td><td>{row.ledger_rows}</td></tr>)}</tbody>
    </table></div>
    <ApiForm endpoint="/api/admin/acoes" submit="Ajustar no wyd-admin" success="Ajuste enviado; o admin grava o ledger."
      extra={{ action: "economia" }} fields={[
        { name: "accountId", label: "Conta", required: true },
        { name: "delta", label: "Delta (inteiro)", type: "number", required: true },
        { name: "reason", label: "Motivo", required: true },
        { name: "mfa", label: "Código TOTP", required: true },
      ]} />
  </Shell>;
}

async function Security({ personId }: { personId: string }) {
  const rows = await logs(50);
  return <Shell title="Segurança">
    <p>Segundo fator obrigatório nas ações; o passo TOTP aceito é gravado e o mesmo código não vale duas vezes.</p>
    <p className="hint">Sessão administrativa: pessoa #{personId}.</p>
    <div className="table-wrap"><table className="table">
      <thead><tr><th>Ação</th><th>Alvo</th><th>Quando</th></tr></thead>
      <tbody>{rows.map((row) => <tr key={row.id}><td>{row.action}</td><td>{row.target}</td><td>{row.occurred_at.toLocaleString("pt-BR")}</td></tr>)}</tbody>
    </table></div>
  </Shell>;
}

async function NewsAdmin() {
  const rows = await listAllNews();
  return <Shell title="CMS · notícias">
    {rows.map((row) => <article className="card" key={row.id}>
      <h2>{row.title}</h2><p className="hint">{row.slug} · {row.status}</p>
      <ApiForm endpoint="/api/admin/conteudo" submit={row.status === "published" ? "Despublicar" : "Publicar"}
        extra={{ action: "noticia", id: row.id, publish: row.status !== "published" }} fields={[{ name: "mfa", label: "Código TOTP", required: true }]} />
    </article>)}
    {rows.length === 0 ? <p>Nenhuma notícia cadastrada.</p> : null}
  </Shell>;
}

async function GuideAdmin() {
  const rows = await listAllGuides();
  return <Shell title="CMS · WYDpedia">
    {rows.map((row) => <article className="card" key={row.id}>
      <h2>{row.title}</h2><p className="hint">{row.category} · {row.slug} · {row.status}</p>
      <ApiForm endpoint="/api/admin/conteudo" submit={row.status === "published" ? "Despublicar" : "Publicar"}
        extra={{ action: "guia", id: row.id, publish: row.status !== "published" }} fields={[{ name: "mfa", label: "Código TOTP", required: true }]} />
    </article>)}
    {rows.length === 0 ? <p>Nenhum guia cadastrado.</p> : null}
  </Shell>;
}

async function LauncherAdmin() {
  const rows = await listReleases();
  return <Shell title="CMS · launcher">
    <div className="table-wrap"><table className="table">
      <thead><tr><th>Versão</th><th>Canal</th><th>Status</th><th>SHA-256</th></tr></thead>
      <tbody>{rows.map((row) => <tr key={row.id}><td>{row.version}</td><td>{row.channel}</td><td>{row.status}</td><td><code>{String(row.manifest_sha256).slice(0, 16)}…</code></td></tr>)}</tbody>
    </table></div>
    <ApiForm endpoint="/api/admin/conteudo" submit="Publicar versão" success="Versão publicada."
      extra={{ action: "launcher" }} fields={[
        { name: "channel", label: "Canal", defaultValue: "stable", options: [{ value: "stable", label: "stable" }, { value: "beta", label: "beta" }] },
        { name: "version", label: "Versão semver", required: true },
        { name: "manifestUrl", label: "URL HTTPS do manifesto", required: true },
        { name: "manifestSha256", label: "SHA-256 (64 hex)", required: true },
        { name: "notesMd", label: "Notas" },
        { name: "mfa", label: "Código TOTP", required: true },
      ]} />
  </Shell>;
}

async function MarketAdmin() {
  const rows = await disputes();
  return <Shell title="Mercado · disputas">
    {rows.length === 0 ? <p>Nenhuma disputa.</p> : null}
    {rows.map((row) => <article className="card" key={row.id}>
      <h2>Disputa #{row.id} · {row.state}</h2>
      <p>{row.reason_code} · transação {row.transaction_id} · {money(row.price_gross)} créditos</p>
      {["aberta", "em_analise"].includes(row.state) ? (
        <ApiForm endpoint={`/api/mercado/disputas/${row.id}/decidir`} submit="Decidir" success="Decisão auditada."
          fields={[
            { name: "resolution", label: "Desfecho", defaultValue: "resolvida_comprador", options: [{ value: "resolvida_comprador", label: "Favor comprador (estorno)" }, { value: "resolvida_vendedor", label: "Favor vendedor (liberação)" }] },
            { name: "mfa", label: "Código TOTP", required: true },
          ]} />
      ) : null}
    </article>)}
  </Shell>;
}
