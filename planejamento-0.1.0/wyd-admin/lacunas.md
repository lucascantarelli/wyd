> Pergunta: "o que ainda não está decidido no `wyd-admin`, quem decide e o que fica bloqueado?"
> Público: Arquiteto, produto e operação
> Dono: equipe do wyd-admin
> Base: [contrato C4](../../wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md); `wyd-portal/docs/arquitetura/fronteira.md`; `AGENTS.md` §5, item 8
> Revisado em: 2026-12-19

**Estado:** proposto (2026-11-21); `LAC-ADM-07` abriu em 2026-11-22 com a custódia de item e fechou na
mesma data, junto de `LAC-ADM-02` e `LAC-ADM-06`. **Zero lacunas bloqueadas:** as duas
últimas (`LAC-ADM-03` e `LAC-ADM-04`) fecharam em **2026-11-22**, com o "sim" do dono às opções
recomendadas de `docs/arquitetura/autenticacao-e-controle.md`. Nenhuma foi fechada por suposição, e
nenhuma decisão de transporte virou schema.

Status possíveis: **fechada** (com data e evidência no documento dono) e **bloqueada** (com o
desbloqueio nomeado — dono e documento). Hoje não há linha bloqueada.

## Fechadas

| ID | Assunto | Decisão | Data |
|---|---|---|---|
| — | Executor único de escrita em `game` | `LAC-POR-01`: portal chama o `wyd-admin` por HTTP/JSON; nunca SQL direto | 2026-11-20 |
| — | Transporte do C4 | HTTP/JSON interno com timeout, chave de idempotência e erro tipado | 2026-11-20 |
| `LAC-ADM-05` | Escrita de `game.account_moderation` | É do `wyd-admin`, por `POST /accounts/{account_id}/moderation` (C4 §4.1); o portal só lê, pela via autorizada de `P-17`. O documento do portal foi corrigido e o C4 não mudou | 2026-11-21 Refletida em `wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md`. |
| `LAC-ADM-01` | Papel de banco do `wyd-admin` | `M27` fechada no `wyd-db` em A + S1 + C1 + D1: `wyd_admin` com `LOGIN` em `ROLES`/golden, `USAGE` em `game`/`ops` e os `GRANT`s no `crates/wyd-db/migrations/0026_admin_grants.sql` (`planejamento-0.1.0/wyd-db/ddl-confirmado.md` §5.32). O `0026` foi **emendado** em 2026-11-22 com os `GRANT` da custódia (`character_item`, `character`), que a decisão original não cobria | 2026-11-21 |
| `LAC-ADM-02` | Tabela do registro de idempotência | `M30` fechada no `wyd-db`: **tabela nova** `ops.idempotency_record` no lote `0033` (`ddl-confirmado.md` §5.33), com PK composta `(caller, method, route, key)`, `body_sha256` e a linha escrita **e fechada na mesma transação da ação** — `in_progress` nunca é commitado, então o `409 IN_PROGRESS` vem do bloqueio da PK e não há chave presa. A contagem da série vai de 97 para 109 tabelas com os dois lotes de 2026-11-22 | 2026-11-22 |
| `LAC-ADM-06` | Retenção do registro de idempotência | `M30`, mesma decisão: **7 dias após `created_at`**, qualquer estado, por expurgo diário de operação. O piso é a janela de replay de 24 h de `M17` — apagar antes permitiria executar duas vezes — e o teto é o custo de guardar corpo de resposta de ação de staff. Depois do expurgo, `GET /actions/{key}` responde `404`; `in_progress` não é um estado observável de outra sessão. O número é **decisão**, não medição | 2026-11-22 Refletida em `wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md`. |
| `LAC-ADM-03` | Contrato de controle com o `wyd-server` (kick, broadcast, manutenção) | **decidida em 2026-11-22 (opção A):** HTTP interno **síncrono** — o admin chama `POST /internal/v1/control` no processo do canal e recebe `200` com `{delivered_to}`; o mapa canal → URL é configuração do `wyd-ops` (`WYD_SERVER_CONTROL_URLS`) e o elo tem segredo próprio (`WYD_SERVER_CONTROL_TOKEN`). Sem ack não há escrita, então `released_at` só é gravado depois do `200`. **Sem tabela:** a série continua em 34 arquivos / 109 tabelas. Recusadas a B (fila `ops.server_command`, ack assíncrono e +1 tabela → 110/35) e a C (broker externo, dependência nova) | 2026-11-22 Refletida em `wyd-docs/docs/sistemas/wyd-admin/arquitetura/adr/adr-adm-0001-canal-controle.md`. |
| `LAC-ADM-04` | Autenticação portal → admin | **decidida em 2026-11-22 (opção A):** token de serviço **por ambiente** em `Authorization: Bearer` sobre TLS, com `WYD_ADMIN_SERVICE_TOKEN` e `WYD_ADMIN_SERVICE_TOKEN_NEXT` aceitos durante a rotação e comparação em tempo constante. O admin não autentica pessoa: confia em `X-Staff-Person-Id` porque só o BFF detém o token, e o papel continua vindo de `RN-ADM-001`. **Sem tabela e sem `GRANT`.** Recusadas a B (mTLS, exige PKI interna para um único chamador), a C (HMAC por requisição, com cache de nonce) e a D (OIDC client credentials, provedor novo) | 2026-11-22 Refletida em `wyd-docs/docs/sistemas/wyd-admin/arquitetura/autenticacao-e-controle.md`. |
| `LAC-ADM-07` | DDL de `game.market_escrow` e de `portal.market_*` | `M31` fechada no `wyd-db`: lote `crates/wyd-db/migrations/0028_portal_market.sql`, **onze tabelas** — dez em `portal` (carteira, extrato, taxa, anúncio, lance, transação, avaliação, reputação, notificação, disputa) e `game.market_escrow` para a custódia — no texto de `ddl-confirmado.md` §5.34 e na página `planejamento-0.1.0/wyd-db/migrations/0028_portal_market.md`; a série passa a **34 arquivos e 109 tabelas** e o `0026` é emendado com os dois `GRANT` da custódia | 2026-11-22 |

## Como uma lacuna fecha

1. O dono decide e a decisão entra no documento dono (aqui ou no `wyd-db`/`wyd-server`).
2. A linha muda de seção com **data** e o ID citado no requisito afetado.
3. Se a decisão mudar schema, contagem ou fronteira, ela passa pelo dono da série antes de virar DDL.
4. `bloqueada` só vira `fechada` com o "sim" registrado no documento dono; sem ele, a linha continua
   aqui — não existe fechamento por silêncio nem por escolha do agente.

## Revisão de 2026-12-18 — transporte HTTP

O servidor HTTP interno (`adaptadores/entrada/http/servidor.rs`) lia a requisição até o cliente
fechar ou enviar o corpo declarado, sem prazo e sem teto de cabeçalho ou corpo. Uma conexão lenta ou
um `Content-Length` enorme prendia a tarefa e crescia a memória do processo, contrariando o prazo de
5 s portal → admin (`RNF-ADM-001`). A revisão fechou o transporte com:

- teto de 16 KiB para o cabeçalho e de 2 MiB para o corpo; excesso responde `413
  ADM_PAYLOAD_TOO_LARGE` sem ler o corpo;
- prazo total de 5 s para leitura, atendimento e escrita da resposta (a escrita passou a usar o
  restante do mesmo prazo em 2026-12-19); leitura vencida responde `408 ADM_REQUEST_TIMEOUT`
  e ação vencida responde `504 ADM_UPSTREAM_TIMEOUT`;
- `Banco::pronto` e `Banco::consultar_acao` passam a obedecer ao prazo de 2 s da transação;
- 7 testes unitários em `adaptadores/entrada/http/servidor/testes.rs` cobrem o limite exato de
  cabeçalho, o excesso de cabeçalho e de corpo declarado, a entrega ao despacho e as respostas 408,
  413 e 504 (8 na etapa de escrita; 14 em `servidor/testes.rs` na etapa de bordas; 16 no total com os dois de `servidor/testes/conexoes.rs`).

## Revisão de 2026-12-19 — escrita dentro do prazo total

A revisão de 2026-12-18 limitou leitura e ação ao prazo total de 5 s, mas `escrever_resposta`
recebia novamente o prazo cheio em vez do restante. Uma ação lenta seguida de cliente que não lia
podia prender o atendimento por até 10 s, contrariando `RNF-ADM-001` e o contrato C4 §6.

- `atender_conexao` calcula o restante do prazo total (`inicio.elapsed()`) depois de montar a
  resposta e usa esse mesmo orçamento na escrita; não há novo prazo de 5 s para a resposta.
- Quando o prazo já venceu, a escrita só ocorre se couber imediatamente no buffer (tentativa única
  do `timeout`); se bloquear, devolve `TimedOut` e fecha a conexão. As respostas pequenas `408`/`504`
  continuam saindo sem esperar um prazo extra.
- 8 testes unitários em `adaptadores/entrada/http/servidor/testes.rs` naquela etapa cobrem o limite exato de
  cabeçalho, o excesso de cabeçalho e de corpo declarado, a entrega ao despacho, as respostas 408,
  413 e 504 e `prazo_total_inclui_a_escrita_da_resposta`: ação de 600 ms com prazo de 1 s e escrita
  bloqueada deve terminar em menos de 1,25 s; antes levava 1,60 s.

## Revisão de 2026-12-19 — bordas de leitura HTTP

A revisão de olhos frescos encontrou três tratamentos permissivos na leitura: `Content-Length`
não numérico ou acima de `usize` virava `0` pelo `unwrap_or(0)`, cabeçalhos `Content-Length`
conflitantes usavam o primeiro valor, e EOF antes do terminador do cabeçalho ou antes do corpo
declarado despachava a requisição truncada como válida. A correção fechou as bordas com:

- `requisicao::content_length` devolve `Result<Option<usize>, ContentLengthInvalido>`, ignora a
  linha de pedido, rejeita valor vazio/não numérico ou repetido com valores diferentes (`400
  ADM_INVALID_HEADER`) e converte overflow numérico em `usize::MAX`, que cai no teto de 2 MiB
  (`413 ADM_PAYLOAD_TOO_LARGE`) sem ler o corpo;
- `ler_requisicao` distingue EOF no cabeçalho (`400 ADM_INVALID_HEADER`) de EOF no corpo declarado
  (`400 ADM_INVALID_BODY`) e não despacha requisição truncada;
- 14 testes unitários em `servidor/testes.rs`: aos 8 anteriores somam-se 5 testes de borda que
  falharam antes (`recusa_cabecalho_incompleto_quando_o_cliente_fecha`,
  `recusa_corpo_menor_que_o_content_length_declarado`, `recusa_content_length_nao_numerico`,
  `recusa_content_length_numerico_acima_do_limite_com_overflow` e
  `recusa_content_length_conflitante`) e `atender_responde_408_quando_o_corpo_nao_chega_no_prazo`,
  que fecha a cobertura do prazo total durante a leitura do corpo. A revisão seguinte adicionou
  `servidor/testes/conexoes.rs` com 2 testes (16 no total).

## Revisão de 2026-12-19 — teto de conexões, prazos e simplificação

A revisão de fechamento conferiu os prazos documentados contra o código e o listener sem teto de
conexões. O fechamento aplicou:

- `servidor.rs`: `MAX_CONEXOES_SIMULTANEAS = 32`; `aceitar_conexoes` adquire a vaga do semáforo
  antes de aceitar a conexão e a devolve quando a tarefa termina. Com as 32 vagas ocupadas, a
  conexão excedente espera na fila do sistema operacional, sem nova tarefa e sem resposta, e é
  atendida quando uma vaga fica livre; se a fila do sistema encher, o sistema recusa a conexão.
  `servidor/testes/conexoes.rs` prova que 32 conexões ocupam o teto, que a excedente não recebe
  resposta nem cria tarefa extra nesse estado e que passa a ser atendida (`200`) depois que uma
  vaga é liberada, sem tarefa vazada;
- prazos e limites conferidos por `prazos_e_limites_documentados_batem_com_o_codigo` em
  `servidor/testes/conexoes.rs`: `MAX_CABECALHO` 16 KiB, `MAX_CORPO` 2 MiB, `PRAZO_REQUISICAO`
  5 s, `MAX_CONEXOES_SIMULTANEAS` 32, `PRAZO_TRANSACAO` 2 s, `PRAZO_CONTROLE` 1,5 s,
  `PRAZO_CONTROLE_TOTAL` 3,5 s (`2 s + 1,5 s`), `PRAZO_AQUISICAO` 30 s, pool 10, ociosidade
  600 s e vida máxima 1800 s; `statement_timeout` de 2 s e `lock_timeout` de 1500 ms seguem os
  literais de `wyd-db` e a documentação do contrato;
- `PRAZO_CONTROLE_TOTAL` foi centralizado em `bootstrap/banco/mod.rs` e usado por
  `expulsar_sessao` e `publicar_broadcast`, removendo a soma repetida `PRAZO_TRANSACAO +
  PRAZO_CONTROLE`; o comentário de `PRAZO_CONTROLE` em `configuracao.rs` passou a dizer 1,5 s
  por destino e 3,5 s no total. `ler_requisicao` usa `Cow::into_owned()` em vez de `to_string()`;
  o parser e o mapa de `FalhaLeitura` já estão mínimos e não há módulo de submissão no admin;
- 16 testes unitários no transporte: 14 em `servidor/testes.rs` e 2 em
  `servidor/testes/conexoes.rs`; a documentação de contrato, requisitos, plano de testes, guia,
  componentes, índice, GAP e próximos-passos foi sincronizada.

## Revisão de 2026-12-19 — prazos PostgreSQL comprovados por teste

A correspondência entre documentação, constantes do `wyd-admin` e literais do caminho PostgreSQL
foi fechada com verificação automatizada, sem depender apenas de leitura manual:

- `tests/qualidade/guardas.rs::prazos_sql_do_wyd_db_batem_com_o_documentado` (4º teste de guarda) varre
  `crates/wyd-db/src/adaptador/postgres/{gateway,core_repository}` e confere todos os 18 literais
  `SET LOCAL statement_timeout = '2s'` e `SET LOCAL lock_timeout = '1500ms'` contra
  `PRAZO_TRANSACAO` (2 s), `PRAZO_CONTROLE` (1,5 s) e `wyd_db::porta::conteudo::PRAZO` (2 s). A
  guarda falha por arquivo e linha se o literal mudar, se faltar valor entre aspas ou se algum
  arquivo com `SET LOCAL` deixar de ter os dois timeouts (os arquivos de controle/idempotência
  `gateway/controle/helpers.rs`, `gateway/moderacao/mod.rs` e `core_repository/commit/mod.rs` não
  podem ficar sem literal);
- o alvo `sistema` com `--features pg` foi executado em PostgreSQL 17 descartável (`postgres:17`,
  porta 55432, removido ao fim): 39 migrations aplicadas, seed de conteúdo carregada e
  `cargo test -p wyd-admin --features pg --test sistema -- --test-threads=1` com **97 testes
  verdes, 0 falhas**; o banco de desenvolvimento em `127.0.0.1:5432` não foi tocado. O crate fecha
  com 178 testes em `--all-targets` (151 lib, 23 contrato, 4 guarda) e
  `cargo clippy -p wyd-admin --all-targets --features pg -- -D warnings` verde.
