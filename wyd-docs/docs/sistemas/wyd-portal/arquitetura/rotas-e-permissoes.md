> Pergunta: "quais telas o portal tem, em que rota cada uma vive e quem pode abrir o quê?"
> Público: Desenvolvedor novo, produto e staff
> Dono: produto + arquitetura
> Base: `M21`; `0003`/`0004` (papéis e sessão); `wyd-portal-prompt.md` §5/§6; `consumo-do-banco.md`
> Revisado em: 2026-12-04

**Estado:** aceito (2026-11-20); rotas 44–50 de armaria e mercado em 2026-11-22; implementação
medida em 2026-12-04 (`V`, PR #336)

Lista de telas da `0.1.0` com rota, dono do dado e nível de acesso. Rota que não está aqui não entra
sem passar por esta página; tela sem permissão escrita é tela sem contrato.

## 1. Níveis de acesso

O papel vem de `portal.person.role` (`0003`): `member`, `moderator`, `admin`. Papel de jogo
(`game.account.role`) **não** abre tela administrativa; serve ao servidor.

| Nível | Quem | Como o BFF decide |
|---|---|---|
| `público` | qualquer visitante | sem sessão |
| `titular` | pessoa autenticada | sessão válida **e** `person_id` = dono do recurso |
| `member` | pessoa autenticada | sessão válida |
| `staff` | `moderator` ou `admin` | `role IN ('moderator','admin')` |
| `admin` | `admin` apenas | `role = 'admin'`, após segundo fator (`LAC-POR-05`) |
| `staff` (MFA) | `moderator`/`admin` com TOTP confirmado | `role IN ('moderator','admin')` **e** autenticador confirmado (`RF-POR-013`) |

## 2. Portal público e conta (27 rotas)

| # | Rota | Tela | Acesso | Dado |
|---:|---|---|---|---|
| 1 | `/` | Home (destaques, status, rankings resumidos) | `público` | `content`, agregados |
| 2 | `/noticias` | Lista de notícias | `público` | `portal.news` (lote `0030`, aprovado em 2026-11-20) |
| 3 | `/noticias/[slug]` | Notícia | `público` | `portal.news` |
| 4 | `/rankings` | Rankings (nível, PvP, guilda) | `público` | `game.character`, `game.guild` |
| 5 | `/wydpedia` | Entrada da enciclopédia e busca | `público` | `content` |
| 6 | `/wydpedia/itens` | Catálogo de itens com filtros | `público` | `content.item_catalog` |
| 7 | `/wydpedia/itens/[index]` | Item, tooltip e drops | `público` | `content`, `game` agregado |
| 8 | `/wydpedia/skills` | Skills e linhagens | `público` | `content.skill_catalog` |
| 9 | `/wydpedia/mobs` | Bestiário | `público` | `content.npc_*`, `mob_template_stat` |
| 10 | `/wydpedia/guias/[slug]` | Guia/manual editorial | `público` | `portal.guide` (lote `0030`, aprovado em 2026-11-20) |
| 11 | `/atlas` | Atlas de mapas | `público` | `content.map_definition` |
| 12 | `/atlas/[mapa]` | Mapa com pins | `público` | `content`, `0019` |
| 13 | `/download` | Download e requisitos | `público` | `portal.launcher_release` (lote `0030`, aprovado em 2026-11-20) |
| 14 | `/login` | Login | `público` | `portal.person` |
| 15 | `/cadastro` | Cadastro (nasce `pending`) | `público` | `portal.person` |
| 16 | `/recuperar-senha` | Pedido de recuperação | `público` | `person_token` |
| 17 | `/redefinir-senha/[token]` | Consumo do token | `público` | `person_token` |
| 18 | `/verificar-email/[token]` | Verificação de e-mail | `público` | `person_token` |
| 19 | `/conta` | Resumo da conta | `titular` | `portal.*` |
| 20 | `/conta/personagens` | Personagens e vaga | `titular` | `game.character` (view) |
| 21 | `/conta/seguranca` | Senha, sessões e PIN | `titular` | `person_session`, `0005` |
| 22 | `/conta/consentimentos` | Consentimentos e revogação | `titular` | `person_consent` |
| 44 | `/personagem/[id]` | Perfil público do personagem (armaria): equipamento, habilidades e ficha; aceita `?ordem=`, `?categoria=` e `?texto=` | `público` | `portal.v_character_*` e `content.v_item_sheet` (F7) |
| 45 | `/mercado` | Vitrine: busca, categoria, faixa de preço e popularidade | `member` | `portal.market_listing` (proposta, F8) |
| 46 | `/mercado/[id]` | Anúncio, lance e compra imediata | `member` | `market_listing`, `market_bid`, `market_transaction` (F8/F9) |
| 47 | `/mercado/minhas` | Meus anúncios, lances e compras | `titular` | `market_listing`, `market_bid`, `market_transaction` (F8) |
| 48 | `/mercado/carteira` | Saldo e extrato em crédito do portal | `titular` | `market_wallet`, `market_ledger` (F8) |

## 3. Área administrativa (23 rotas)

| # | Rota | Tela | Acesso | Dado |
|---:|---|---|---|---|
| 23 | `/admin` | NOC: KPIs, online, pico, economia, CPU/RAM/latência | `staff` | `v_live_session`, `account`, `character`; API de métricas do `wyd-ops` |
| 24 | `/admin/jogadores` | Busca de personagens | `staff` | `character`, `session` |
| 25 | `/admin/jogadores/[id]` | Ficha: inventário, baú, skills, guilda, punições | `staff` | `0008`, `0009`, `0010`, `audit_log` |
| 26 | `/admin/contas` | Contas e vínculo com pessoa | `staff` | `account`, `person` |
| 27 | `/admin/contas/[id]` | Conta: carteira, ledger, moderação, login | `staff` | `account_wallet`, `account_ledger`, `account_moderation`, `login_attempt` |
| 28 | `/admin/economia` | Visão econômica e inflação | `staff` | `account_wallet`, `city_tax_ledger`, `0009` |
| 29 | `/admin/economia/cidades` | Cidades, imposto e lojas | `admin` | `city`, `personal_shop`, `city_tax_ledger`, `item_price` |
| 30 | `/admin/conteudo` | Painel de conteúdo | `staff` | `content.*` |
| 31 | `/admin/conteudo/noticias` | CMS de notícias e banners | `admin` | `portal.news`, `portal.banner` (lote `0030`, aprovado em 2026-11-20) |
| 32 | `/admin/conteudo/wydpedia` | Revisão do catálogo | `admin` | `content.item_catalog`, `skill_catalog` |
| 33 | `/admin/launcher` | Versões, manifesto e notas | `admin` | `portal.launcher_release` (lote `0030`, aprovado em 2026-11-20) |
| 34 | `/admin/logs` | Auditoria e tentativas de login | `staff` | `ops.audit_log`, `ops.login_attempt` |
| 35 | `/admin/seguranca` | Staff, papéis, bloqueios e recuperação de segundo fator | `admin` | `person`, `person_session`, `account_moderation`, `person_authenticator` |
| 36 | `/admin/config` | Configuração do servidor por revisão | `admin` | `ops.config_revision`, `ops.config_change` |
| 37 | `/admin/canais` | Canais, manutenção e capacidade | `admin` | `server_channel`, `session` |
| 38 | `/admin/monitoramento` | Resumo das fontes, motor por canal e alertas | `staff` | Prometheus, Loki, Grafana, `game.v_live_session` |
| 39 | `/admin/monitoramento/servidor` | Motor e host por canal, presença viva | `staff` | `wyd_*` no Prometheus, `game.v_live_session` |
| 40 | `/admin/monitoramento/prometheus` | Alvos, coletor e alertas avaliados | `staff` | Prometheus `/api/v1/query`, `/api/v1/alerts` |
| 41 | `/admin/monitoramento/grafana` | Catálogo de dashboards e painel embutido | `staff` | Grafana `/api/health`, `/api/search` |
| 42 | `/admin/monitoramento/logs` | Volume, erros e avisos por serviço; export NDJSON | `staff` | Loki `query`, `query_range` |
| 43 | `/admin/monitoramento/launcher` | Telemetria anônima por versão e operação | `staff` | `POST /api/launcher/telemetria` + log no Loki |
| 49 | `/admin/mercado` | Taxa vigente, anúncios e sinais de fraude | `staff` (MFA) | `market_fee_rule`, `market_listing`, `market_reputation` (propostas, F11) |
| 50 | `/admin/mercado/disputas` | Fila de disputas com desfecho auditado | `staff` (MFA) | `market_dispute`, `audit_log` (F11) |

**Total: 50 rotas** — 27 públicas/de conta e 23 administrativas. Rota nova entra aqui antes de virar
código. As rotas 44–50 são de armaria e mercado (2026-11-22): a tela é desta fatia, a forma de banco
está em `wyd-db/armaria-e-mercado.md` §2–§3 e a aprovação do lote em `LAC-ADM-07`. As seis de monitoramento (38–43) preservam, uma por uma, as telas do portal legado: a paridade
e a fonte de cada número estão em `monitoramento.md` §1/§7.

## 4. Matriz de permissão por domínio

| Domínio | `público` | `member` | `staff` (`moderator`) | `admin` |
|---|---|---|---|---|
| Portal público | lê | lê | lê | lê |
| Conta e personagens | — | lê/escreve o próprio | — | — |
| NOC e canais | — | — | lê | lê/escreve |
| Monitoramento (38–43) | — | — | lê | lê |
| Jogadores e contas | — | — | lê | lê/escreve |
| Economia | — | — | lê | lê/escreve |
| Conteúdo/CMS | lê publicado | lê publicado | lê | lê/escreve |
| Launcher | lê versão | lê versão | lê | lê/escreve |
| Logs e auditoria | — | — | lê | lê |
| Configuração do servidor | — | — | — | lê/escreve |

**Regra de segundo fator:** `moderator`/`admin` só recebem sessão depois de senha + TOTP; `member`
continua só com senha na `0.1.0` (`LAC-POR-05`, `A20`). A tabela do autenticador é de `portal` e o
DDL está no lote `0031` do `wyd-db`.

**Regra de escrita administrativa:** toda mutação passa pelo BFF, grava o autor
(`actor_kind='person'`, `actor_id`) em `ops.audit_log` e, quando for configuração, abre revisão em
`ops.config_revision` com as mudanças em `ops.config_change` (`0002` §5.9). Sem trilha, a rota não
entra. Mutação de estado de jogo **não** é SQL do portal: ela chama o `wyd-admin` (`LAC-POR-01`,
decidida em 2026-11-20).

## 5. Rotas e o que elas **não** prometem

| Rota | Não faz | Por quê |
|---|---|---|
| `/admin/jogadores/[id]` | kick/ban por SQL | ação vai pelo `wyd-admin`; o portal não tem `USAGE` em `game` |
| `/admin/canais` | reiniciar processo | o portal altera configuração; reinício é ação do `wyd-admin` |
| `/admin/launcher` | publicar patch ou binário | o portal publica versão, notas e URL do manifesto; arquivo é `wyd-ops` |
| `/admin/conteudo/*` | publicar antes do lote | `news`/`banner`/`guide` estão no lote `0030`, aprovado em 2026-11-20 (série 35/109) |
| `/rankings` | ranking em tempo real garantido | cache/`ISR`; o número é “última medição”, não promessa de instante |
| `/admin` | guardar série ou substituir o Grafana | telemetria histórica, retenção e alerta são do `wyd-ops`; o portal consulta a API e mostra “não medido” quando ela falha (`LAC-POR-06`) |
| `/admin/monitoramento/grafana` | redesenhar os gráficos no portal | os dashboards são provisionados por arquivo no `wyd-ops`; o portal embute o painel |
| `/admin/monitoramento/logs` | guardar log ou aceitar LogQL do usuário | o log é do Loki (14 dias); filtros são allowlist e texto livre vira match literal |
| `/admin/monitoramento/launcher` | identificar jogador | o evento é anônimo e o contrato é fechado; nada de login, IP ou texto livre |

## 6. O que esta página não decide

| Assunto | Onde fecha |
|---|---|
| Forma do contrato HTTP do `wyd-admin` | planejamento do `wyd-admin` |
| DDL de `portal.person_authenticator` | fechado no lote `0031` (`ddl-confirmado.md` §5.20); mecanismo e dono em `LAC-POR-05` |
| Contrato de métricas, logs e painéis (URL, credencial, intervalo, retenção) | `monitoramento.md` §4/§6 fixa as fontes e os nomes de variável; o valor e a retenção definitiva são do `wyd-ops` |
| Rotas do launcher e do cliente | planejamento do `wyd-launcher` |

## 7. Rotas implementadas (2026-12-04, `V`)

O contrato acima continua sendo o alvo de 50 rotas. A implementação usa rotas catch-all para reduzir
arquivos; o que existe de fato em `wyd-portal/src/app/` é:

| Área | Rotas de página | Cobertura do contrato |
|---|---|---|
| Público | `/`, `/noticias`, `/noticias/[slug]`, `/rankings`, `/wydpedia`, `/wydpedia/[slug]`, `/wydpedia/item/[id]`, `/atlas`, `/busca`, `/download` | home, notícias, rankings, WYDpedia, atlas e download |
| Conta | `/login`, `/cadastro`, `/recuperar`, `/redefinir`, `/verificar`, `/conta`, `/conta/[secao]` | `/conta/personagens`, `/conta/seguranca` e `/conta/consentimentos` são resolvidos por `[secao]` |
| Personagem | `/personagem/[id]` | armaria pública (F7) |
| Mercado | `/mercado`, `/mercado/[[...secao]]` | índice, `/[id]`, `/minhas`, `/carteira` e `/notificacoes` são resolvidos por `[[...secao]]` |
| Admin | `/admin`, `/admin/[[...secao]]` | painel, canais, logs, config, jogadores, contas, economia, segurança, conteúdo (notícias/WYDpedia), launcher, mercado/disputas e monitoramento |

Rotas de API implementadas (22):

| Grupo | Rotas |
|---|---|
| Auth | `/api/auth/{login,logout,recover,register,reset,verify}` |
| Conta | `/api/conta/{consentimentos,personagens,seguranca}` |
| Admin | `/api/admin/{acoes,canais,conteudo}` |
| Mercado | `/api/mercado/anuncios`, `/api/mercado/anuncios/[id]/{comprar,lance}`, `/api/mercado/avaliacoes`, `/api/mercado/avaliacoes/[id]/ocultar`, `/api/mercado/disputas`, `/api/mercado/disputas/[id]/decidir`, `/api/mercado/fechar`, `/api/mercado/notificacoes` |
| Saúde | `/api/health` |

**Divergências medidas, não escondidas:**

- As seis telas de monitoramento do §1 não têm rotas próprias. `/admin/[[...secao]]` atende
  `monitoramento/{jogadores,economia,logs,eventos,launcher,alertas}` com a consulta externa
  `externalMetrics`; `/admin/monitoramento` sem sufixo e as rotas `servidor`, `prometheus` e `grafana`
  não existem. A página `monitoramento.md` descreve o alvo, não o implementado.
- O plano numera 50 rotas; a implementação tem 19 páginas e 22 rotas de API, com catch-all no lugar das
  rotas 23–43 e 44–50. Rota nova continua entrando neste contrato antes de virar código.

*Página de planejamento e contrato. A implementação existe em `wyd-portal/src/app/`; as divergências
acima são o estado medido em 2026-12-04.*
