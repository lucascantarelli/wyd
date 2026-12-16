> Pergunta: "em que estado está o `wyd-server` hoje e o que falta para fechar a fila de camadas até a `0.1.0`?"
> Público: desenvolvimento, arquitetura e QA do `wyd-server`
> Dono: equipe do `wyd-server`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`esqueleto-de-ponta-a-ponta.md`](docs/planos/esqueleto-de-ponta-a-ponta.md); [`metricas.md`](docs/planos/metricas.md); [`lacunas.md`](lacunas.md); `crates/wyd-server/`
> Revisado em: 2026-12-16

**Estado:** execução (2026-12-16). As fatias `F1`–`F3` foram entregues em **2026-12-04**: `/health`, `/ready`,
`/serv00.htm`, sonda UDP, `POST /internal/v1/control` (kick/broadcast com token, ack e auditoria), o
ECAP e o peer de A1. O plano de reorganização em camadas foi aceito em 2026-12-15; `R0`, `R1`, `R2`,
`R3`, `R4`, `R5`, `R6` e `R7` estão aplicados (domínio puro, aplicação/portas, adaptadores em `adaptador/`, `infra/` e
`bootstrap/`, login nos dois canais, `wyd-core` ligado em `bootstrap/composicao`, contas no bootstrap,
healthcheck `--ready`, Compose com cinco serviços healthy e prova de ponta a ponta dos dois canais e do
portal). A `R7` fechou as guardas de importação e de teto por nome, revisou o `.env.example` e atualizou
as páginas do servidor. Em 2026-12-16, o checkpoint do release foi ligado em `bootstrap/composicao` e no release do CPSock
(`CheckpointDeSessao`/`CheckpointPostgres` sobre o adaptador C4 real, com dublês nos testes), a
persistência real de sessão/personagem entrou no login CPSock (`RepositorioSessao`, `SessoesDoCanal`,
`SessaoPostgres`), e o fluxo de **seleção de personagem e entrada em cena pelo fio CPSock** foi fechado
(`CNFAccountLogin` com lista da conta, `CharacterLogin` → `CNFCharacterLogin` + `CreateMob`, CP1252,
`log` em `resposta_selecao.rs`/`selecao.rs`, `listar_personagens` no `wyd-db`), com e2e real em Compose
descartável (`WYD_SERVER_TEST_URL`/DSN PostgreSQL 17): login, seleção de `Caçadora` slot 3, entrada em
cena e sessão persistida (`game.session.character_id` e release `disconnect`), sem `sleep`. O crate tem
89 `.rs` em `src/`, 22 arquivos de teste, 196 testes verdes com `pg` desligado (150 lib, 19 contrato, 9
e2e, 18 integração) e 205 com `--features pg` (9 sistema). O vínculo de produção foi ligado sem depender do
fio: `porta::mundo::PresencaNoMundo` é implementado por `bootstrap::presenca::PresencaDoCanal` (sobre o mesmo
`MotorDoCanal`/`CheckpointPostgres`) e injetado em `SessoesDoCanal::com_mundo` por `bootstrap::servicos`; a
seleção cria a entidade em `PersonagemResumo::posicao_inicial()` e chama `CheckpointPostgres::vincular`, e o
release faz despawn e `limpar_sessao`. `CheckpointPostgres::limpar_sessao` remove vínculos/gravações da sessão
liberada e registra os ids em `liberadas`; `salvar` ignora entidade de sessão já liberada, então duas sessões
liberadas em sequência não falham por entidade órfã (`tests/sistema/sessao_pg.rs`). Em PostgreSQL real, 100
avanços de tick com entidade vinculada não alteram `game.character` antes do release e o checkpoint grava a
posição no release. O CPSock trata `Action`: `MotorDoCanal::mover_para` aplica o destino, avança um tick (o
core limita à cena 0×0), drena eventos e responde com posição resultante, `HEADER.ID=30000` e `ClientTick`
ecoado; erro vira `ErroSessaoPersistida::Mundo` e log `result=movimento_recusado`. O release com personagem
selecionado sem checkpoint/posição continua devolvendo `CheckpointAusente`/`CheckpointSemPosicao` com recorte
por sessão (`RelatorioDePosicoes`). `LCLI-03`, `LPRT-03` e `LPRT-06` estão fechadas como decisão de
escopo/registro; a captura real do `WYD.exe` segue evidência operacional pendente; a fórmula do deslocamento
(`LSIM-09`) segue bloqueada por fonte (`H`).

## 1. Escopo

Composição do processo e dos canais: login, controle, entrega e adaptadores HTTP/CPSock/Postgres. O
`wyd-server` compõe `wyd-net`, `wyd-core` e `wyd-db`; não decide regra de jogo, não calcula fórmula e
não fala com o navegador.

## 2. O que existe

As medições de módulo, teste e canal estão na §2 do
[`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) e na
[`metricas.md`](docs/planos/metricas.md) (`V`, 2026-12-15). Esta página não repete número.

## 3. O que falta

- **Plano de camadas**: aceito em 2026-12-15; `R0`–`R7` aplicados, com a guarda final fechada. A `R4`
  deixou os adaptadores e o bootstrap separados, todos os `.rs` com até 300 linhas e o core ligado na
  composição (`MotorDoCanal`, cena 0×0 até o catálogo de mapas); a `R5` fez o bootstrap preparar
  `contas.dev`, o healthcheck real usar `--ready` e o Compose ligar os dois canais a `db-init`,
  `WYD_DB_URL_GAME` (`wyd_game`), contas e feature flags; a `R6` provou na stack o login real nos dois
  canais, health/ready/métricas/controle 200 de dentro da rede e o monitoramento do portal sem
  “Não medido”; a `R7` adicionou o teste de importação entre camadas, provou a reprovação da guarda de
  300 linhas pelo nome do módulo e revisou o `.env.example` e as páginas.
- **Passo 0 / `EPROD`**: o login CPSock real está implementado e provado nos dois canais, com recusas de
  credencial e estado inválidos (`tests/e2e/login_dois_canais.rs`); com `WYD_DB_URL_GAME`, o login abre a
  sessão persistida antes do CNF e libera com motivo no fim da conexão, e o caso de uso `SessoesDoCanal`
  seleciona personagem via `SessaoPostgres`; a porta expõe `listar_personagens`, `carregar_sessao` e
  `carregar_personagem`; o release real com personagem selecionado
  e entidade via `MotorDoCanal::spawn` grava `game.character.pos_x/pos_y/version` pelo `CheckpointPostgres`
  sobre o `AdaptadorCore` real (testes reais em `tests/sistema/sessao_pg.rs` e
  `tests/sistema/sessao_processo_pg.rs`, feature `pg`), e o release com personagem selecionado sem
  checkpoint/posição devolve `CheckpointAusente`/`CheckpointSemPosicao` (diagnóstico explícito também no
  log do CPSock), com `bootstrap::servicos::testes` provando o checkpoint real no mesmo
  `SessaoPostgres`. O fluxo de seleção/entrada em cena pelo fio CPSock está implementado: depois do login,
  o servidor envia a lista de personagens no `CNFAccountLogin`, aceita `CharacterLogin` (20/36 B), grava
  `character_id` na mesma sessão, devolve `CNFCharacterLogin` (1832 B) e `CreateMob` (232 B), e o e2e
  `tests/e2e/login_com_dsn.rs` prova login, seleção de `Caçadora` slot 3, entrada em cena e release
  `disconnect` nos dois canais contra Compose com PostgreSQL 17 real (sem `sleep`). O vínculo de produção entre entidade e
  sessão/personagem está ligado no `CheckpointPostgres` sem depender do fio (`PresencaDoCanal` via
  `SessoesDoCanal::com_mundo`): a seleção cria a entidade na posição inicial e vincula, o release faz
  despawn e limpa a sessão, e `limpar_sessao` registra ids liberados que `salvar` ignora, cobrindo duas
  sessões liberadas em sequência (`tests/sistema/sessao_pg.rs`). O CPSock trata `Action`: o passo usa o
  destino com validação/limite do core (`Simulacao::avancar`), avança um tick e responde `Action` com
  `HEADER.ID=30000`, posição resultante e `ClientTick` ecoado; o e2e `login_com_dsn` valida o passo e confirma
  que o release grava posição/versão no checkpoint real (sem `CheckpointSemPosicao`). Ainda continuam fora o
  catálogo de mapas/cena jogável, a fórmula do deslocamento (`LSIM-09`, `H`) e o consumo de controle pelo
  loop de sessão.
- **Handshake de fio** (`LPRT-03`/`LPRT-06`): fechadas em 2026-12-16 como decisão de escopo/registro; a
  captura real do `WYD.exe` (`LCLI-03`) segue evidência operacional pendente para golden.

## 4. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | fonte: camadas, fases `R0`–`R7` e critério de saída |
| [`esqueleto-de-ponta-a-ponta.md`](docs/planos/esqueleto-de-ponta-a-ponta.md) | qual fatia prova qual canal |
| [`metricas.md`](docs/planos/metricas.md) | medição do planejamento e do crate |
| [`plano-de-testes.md`](docs/planos/plano-de-testes.md) | alvos e o que cada teste prova |
| [`endpoint-de-captura.md`](docs/specs/endpoint-de-captura.md) | contrato do ECAP |
| [`requisitos.md`](docs/specs/requisitos.md) | requisitos `RF-SRV` e `RNF-SRV` |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão |
| [`proposta-decisoes-server.md`](docs/proposta-decisoes-server.md) | registro das decisões `Q-SRV-*` |

## 5. Como verificar

```bash
cargo nextest run -p wyd-server --tests
curl -s localhost:8080/health          # processo no Compose
make doc-build                          # link e âncora do site
```

O registro do que saiu desta árvore em 2026-12-14 está em
o corte documental §8.15.
