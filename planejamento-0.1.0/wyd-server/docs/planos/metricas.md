> Pergunta: "quanto do planejamento do `wyd-server` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-server` e quem acompanha o fechamento
> Dono: equipe do `wyd-server`
> Base: `docs/planos/plano-de-testes.md`; `docs/planos/esqueleto-de-ponta-a-ponta.md`; `lacunas.md`
> Revisado em: 2026-11-29; números remedidos em 2026-12-16 (seleção/entrada em cena incluída)

**Estado:** vigente (2026-12-16) — números remedidos após seleção/entrada em cena e e2e real; o aceite é do dono.

# `wyd-server` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos, rotas de saúde e testes. Não mede login, seleção, movimento nem carga.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | fluxo de fio implementado |
| módulos `.rs`, rotas de saúde e alvos de teste | cobertura de linha |
| estado das lacunas do sistema | latência, jogadores e carga |

## 2. Painel medido em 2026-12-16 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **15** | `find wyd-docs/docs/sistemas/wyd-server -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **16** | `find wyd-docs/docs/sistemas/wyd-server -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **3** | `find planejamento-0.1.0/wyd-server/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **0** — as 6 saíram em 2026-12-14 (`o corte documental` §8.15) | — |
| arquivos `.rs` em `crates/wyd-server/src` | **82** | `find crates/wyd-server/src -name '*.rs' \| wc -l` |
| linhas em `crates/wyd-server/src` | **10339** | `find crates/wyd-server/src -name '*.rs' -print0 \| xargs -0 wc -l \| tail -1` |
| funções públicas | **110** | `grep -rho 'pub fn ' crates/wyd-server/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-server/Cargo.toml` |
| arquivos em `crates/wyd-server/tests/` | **22** | `find crates/wyd-server/tests -type f \| wc -l` |
| blocos `#[test]`/`#[tokio::test]` em `src/` | **146** | `grep -rn '#\[test\]\|#\[tokio::test\]' crates/wyd-server/src \| wc -l` |
| testes verdes no crate | **192** | `cargo test -p wyd-server` (146 lib, 0 main, 19 contrato, 9 e2e, 18 integração; `pg` desligado); com `--features pg`, +8 de sistema = 200 |

Existem o binário de composição, `/health` + `/ready` em `src/adaptador/entrada/http/saude.rs`,
`POST /internal/v1/control` em `src/adaptador/entrada/http/controle.rs`, `wyd-capture-endpoint`,
`wyd-peer-a1`, a sonda UDP, o harness de composição em `src/bootstrap/composicao.rs` e o domínio puro
`src/dominio/{canal,sessao,login,controle,entrega}.rs` (20 testes unitários, `R2`), os casos de uso
`src/aplicacao/{autenticar_conta,executar_controle,drenar_entrega,publicar_status}.rs` (14 testes
unitários com dublês, `R3`) mais `src/aplicacao/sessao_persistida.rs` (`testes.rs`, 8 testes com dublês)
e as `src/porta/{contas,repositorio_entrega,controle,relogio,metricas,repositorio_sessao,checkpoint}.rs`
(contratos sem borda, `R3`/sessão). O adaptador `adaptador/saida/postgres/sessao.rs` implementa
`RepositorioSessao` sobre o contrato C4 do `wyd-db` e tem 3 testes sem banco; o CPSock tem 6 testes de
sessão em `cpsock/testes_sessao.rs` (inclui diagnóstico explícito de `CheckpointAusente`/`CheckpointSemPosicao`); `MotorDoCanal`
implementa `CheckpointDeSessao` e `CheckpointPostgres` implementa `PortaDePersistencia` sobre
`SessaoPostgres` + `AdaptadorCore` (3 testes sem banco), com `RelatorioCheckpoint` no contrato e
`RelatorioDePosicoes` para contar gravações por sessão; no release, `SessoesDoCanal` chama
`limpar_sessao` e `CheckpointPostgres` descarta os vínculos e a contagem da sessão liberada,
preservando as demais (inclusive quando o repositório falha). A `R4` moveu CPSock, HTTP, arquivo, memória, PostgreSQL, ECAP e peer para
`src/adaptador/`, separou `src/infra/{log,metricas}.rs` e `src/bootstrap/{configuracao,composicao,processo,servicos}.rs`,
e ligou o `wyd-core` em `bootstrap/composicao` (`MotorDoCanal` cria `Simulacao` e avança tick no boot e por
conexão). A guarda `tests/contrato/dominio.rs` cobre `dominio/`/`aplicacao/`/`porta/`; `tests/contrato/adaptadores.rs`
cobre os módulos da árvore, a ligação do core e o teto de 300 linhas (maior módulo: `peer/mod.rs`, 297).
A `R5` adicionou `bootstrap/contas.rs` (6 testes unitários, 277 linhas), o `--ready` no healthcheck do
container (2 testes de parsing em `bootstrap/configuracao`, 1 em `saude`) e o contrato de Compose/Dockerfile
em `tests/contrato/monitoramento.rs`; o stack foi observado com os cinco serviços healthy. A `R6` ampliou
o e2e `tests/e2e/login_dois_canais.rs` para provar health/ready/métricas e controle kick/broadcast 200
(mais 401 com token errado) nos dois canais e adicionou 1 teste de contrato para a URL de métricas do
portal e as URLs de controle no Compose; a prova real de stack observou login correto/errado nos dois
canais, respostas 200 de health/ready/métricas/controle de dentro da rede e a página de monitoramento
do portal sem “Não medido”. A `R7` adicionou `tests/contrato/importacao.rs` (2 testes do grafo de
imports entre camadas) e ampliou `tests/contrato/adaptadores.rs` (4 testes; a guarda de teto reprova
pelo nome do módulo em árvore sintética), além de revisar o `.env.example` e as páginas do servidor;
são 22 arquivos de teste e 183 testes verdes (190 com `--features pg`). Em 2026-12-16, `bootstrap/composicao` ligou
`Simulacao::checkpoint` ao release de cada conexão concluída e ao shutdown (mundo vazio é no-op no core,
sem chamar a porta), com 3 testes unitários de dublê de `PortaDePersistencia` em `bootstrap/composicao/testes.rs`
(checkpoint grava, mundo vazio não grava, falha vira `Erro::Persistencia`; `tick_nao_grava_e_release_grava_checkpoint_com_duble`
prova zero gravações no boot e em 100 ticks e uma só no release) e
`motor_do_canal_consome_eventos_do_tick_sem_acumular` (boot e 100 avanços sem eventos pendentes); `SessoesDoCanal` recebeu o
checkpoint opcional (`com_checkpoint` e `com_checkpoint_e_relatorio`) e aciona o release no caminho do
CPSock, com testes de dublê (sucesso, falha e diagnóstico), e `CheckpointDeSessao` (em `MotorDoCanal`) +
`CheckpointPostgres` (`PortaDePersistencia`) levam o release ao `AdaptadorCore` real; na mesma data o login CPSock passou a abrir/liberar sessão real
via `RepositorioSessao`/`SessoesDoCanal`/`SessaoPostgres` quando há DSN, com `tests/sistema/sessao_pg.rs`
(feature `pg`, 4 verdes) exercitando o adaptador e o caso de uso contra PostgreSQL 17 descartável e
provando o release real de `SessoesDoCanal` com personagem selecionado (`selecionar_personagem`, entidade
via `MotorDoCanal::spawn`, `CheckpointPostgres::vincular`), lendo `game.character.pos_x/pos_y/version`, e
o diagnóstico explícito `CheckpointSemPosicao` sem posição da própria sessão, inclusive com outra
sessão real no mundo; o teste `ticks_com_entidade_vinculada_nao_gravam_antes_do_release_e_checkpoint_grava_no_release`
prova que 100 avanços de tick com entidade vinculada não alteram `game.character` antes do release e que o
checkpoint explícito grava posição/versão no release; `bootstrap::servicos::testes` (1 teste) prova que a montagem de produção usa o
checkpoint real sobre o mesmo `Arc<SessaoPostgres>` do CPSock e injeta `RelatorioDePosicoes`. O processo real do binário, cliente CPSock via TCP e PostgreSQL 17 são
provados por `tests/sistema/sessao_processo_pg.rs` (3 verdes: login/sessão viva/release `disconnect`,
gravação recusada sem CNF e banco indisponível sem CNF; sincronização por log e socket, sem `sleep`, com
limpeza das fixtures); o pool de `SessaoPostgres::abrir` é preguiçoso, então banco fora não derruba o
bind do login. Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, os 8 testes `pg` retornam sem rodar. O crate
tem **82 `.rs` em `src/` (10339 linhas; maior `aplicacao/sessao_persistida/testes.rs`, 300), 22 arquivos
de teste, 192 testes verdes com `pg` desligado e 200 com `--features pg` (8 de sistema)**. O fluxo
pós-login de seleção/entrada em cena está implementado em `dominio/encodacao.rs`, `adaptador/entrada/cpsock/resposta_selecao.rs`,
`selecao.rs` e `resposta.rs`: `CNFAccountLogin` leva a lista de personagens (2008 B), `CharacterLogin`
(20/36 B) grava `character_id` na sessão e devolve `CNFCharacterLogin` (1832 B) + `CreateMob` (232 B),
com `CP1252` estrito e `listar_personagens` no adaptador PostgreSQL; `tests/e2e/login_com_dsn.rs` foi
estendido e provou seleção de `Caçadora` slot 3, entrada em cena, sessão persistida e release `disconnect`
no Compose com PostgreSQL real, sem `sleep`. O login CPSock real (`_MSG_AccountLogin` → `0x011C`/`0x010A`,
`adaptador/entrada/cpsock`, `V` 2026-12-15) é provado nos dois canais com recusa de credencial e estado
inválidos em `tests/e2e/login_dois_canais.rs` (`V` 2026-12-15). O listener de jogo ainda não tem conversa
de movimento e o core roda com cena vazia até o catálogo de mapas; o processo sobe com `modo=eprod-passo0`.

## 3. O que a métrica não mede

- **Seleção de fio, entrada em cena, movimento e conversa de jogo:** seleção e entrada em cena estão
  implementadas e provadas no e2e com PostgreSQL real (`CNFAccountLogin`, `CNFCharacterLogin`, `CreateMob`,
  `game.session.character_id`; `V`, 2026-12-16); movimento/mundo e o loop de conversa de jogo continuam
  fora. O roteiro continua em [`esqueleto-de-ponta-a-ponta.md`](esqueleto-de-ponta-a-ponta.md) §7.
- **`ECAP` e peer A1:** existem como harness de captura; a CLI `wyd-captura` foi restaurada em
  `wyd-client/tools/` (2026-12-15); `LCLI-03`/`LPRT-03`/`LPRT-06` fecharam como decisão de
  escopo/registro em 2026-12-16 e a captura real do `WYD.exe` segue evidência operacional pendente.
- **Cobertura:** medida no lote do PR #335 (2026-12-04, 87,52 % com `bin`/`main` ignorados); não há piso
  bloqueante próprio deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
