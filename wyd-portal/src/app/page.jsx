import Link from "next/link";

import { homeStats, listPublicNews } from "@/bff/dominio/conteudo";

export const dynamic = "force-dynamic";

export default async function Home() {
  const [stats, news] = await Promise.all([homeStats(), listPublicNews(3)]);
  const measured = new Intl.DateTimeFormat("pt-BR", { dateStyle: "short", timeStyle: "medium" }).format(
    stats.measuredAt,
  );

  return (
    <main className="page">
      <section className="hero">
        <div className="hero-copy">
          <p className="eyebrow">Servidor privado · build 7662</p>
          <h1>Sua conta, seu personagem, uma sessão revogável.</h1>
          <p className="lead">
            O portal concentra o acesso à conta do WYD 1.0.0: notícias, rankings, WYDpedia, armaria e
            mercado entre jogadores.
          </p>
          <div className="actions">
            <Link className="button" href="/cadastro">Criar conta</Link>
            <Link className="button button-ghost" href="/download">Baixar o jogo</Link>
          </div>
        </div>
        <aside className="hero-panel" aria-label="Estado do servidor">
          <p className="panel-title">Medido agora</p>
          <ul className="checklist">
            <li>{stats.characters} personagens</li>
            <li>{stats.accounts} contas de jogo</li>
            <li>{stats.online} sessões online</li>
          </ul>
          <p className="panel-note">Leitura em {measured}. O número é a consulta desta página, não estimativa.</p>
        </aside>
      </section>

      <section className="feature-grid" aria-label="Atalhos do portal">
        <article className="feature">
          <p className="feature-index">01</p>
          <h2>Notícias</h2>
          {news.length === 0 ? <p>Nenhuma notícia publicada.</p> : (
            <ul>
              {news.map((item) => (
                <li key={item.slug}><Link href={`/noticias/${item.slug}`}>{item.title}</Link></li>
              ))}
            </ul>
          )}
          <Link href="/noticias">Todas as notícias</Link>
        </article>
        <article className="feature">
          <p className="feature-index">02</p>
          <h2>Rankings</h2>
          <p>Os maiores personagens vivos, sem contar personagens apagados.</p>
          <Link href="/rankings">Ver ranking</Link>
        </article>
        <article className="feature">
          <p className="feature-index">03</p>
          <h2>WYDpedia e atlas</h2>
          <p>Itens, guias e mapas com a mesma fonte do jogo.</p>
          <Link href="/wydpedia">Abrir a WYDpedia</Link>
        </article>
      </section>
    </main>
  );
}
