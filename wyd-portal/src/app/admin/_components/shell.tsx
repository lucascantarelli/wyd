import Link from "next/link";

/** Chrome comum das seções: cabeçalho de staff e navegação entre seções. */
export function Shell({ title, children }: { title: string; children: React.ReactNode }) {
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
