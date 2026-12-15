> Pergunta: "quanto do planejamento do `wyd-server` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-server` e quem acompanha o fechamento
> Dono: equipe do `wyd-server`
> Base: `docs/planos/plano-de-testes.md`; `docs/planos/esqueleto-de-ponta-a-ponta.md`; `lacunas.md`
> Revisado em: 2026-11-29; números remedidos em 2026-12-15

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

# `wyd-server` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos, rotas de saúde e testes. Não mede login, seleção, movimento nem carga.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | fluxo de fio implementado |
| módulos `.rs`, rotas de saúde e alvos de teste | cobertura de linha |
| estado das lacunas do sistema | latência, jogadores e carga |

## 2. Painel medido em 2026-12-15 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **15** | `find wyd-docs/docs/sistemas/wyd-server -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **16** | `find wyd-docs/docs/sistemas/wyd-server -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **3** | `find planejamento-0.1.0/wyd-server/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **0** — as 6 saíram em 2026-12-14 (`o corte documental` §8.15) | — |
| arquivos `.rs` em `crates/wyd-server/src` | **68** | `find crates/wyd-server/src -name '*.rs' \| wc -l` |
| funções públicas | **91** | `grep -rho 'pub fn ' crates/wyd-server/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-server/Cargo.toml` |
| arquivos em `crates/wyd-server/tests/` | **19** | `find crates/wyd-server/tests -type f \| wc -l` |
| blocos `#[test]`/`#[tokio::test]` em `src/` | **113** | `grep -rn '#\[test\]\|#\[tokio::test\]' crates/wyd-server/src \| wc -l` |
| testes verdes no crate | **158** | `cargo test -p wyd-server` (113 lib, 0 main, 19 contrato, 8 e2e, 18 integração; `pg` desligado) |

Existem o binário de composição, `/health` + `/ready` em `src/adaptador/entrada/http/saude.rs`,
`POST /internal/v1/control` em `src/adaptador/entrada/http/controle.rs`, `wyd-capture-endpoint`,
`wyd-peer-a1`, a sonda UDP, o harness de composição em `src/bootstrap/composicao.rs` e o domínio puro
`src/dominio/{canal,sessao,login,controle,entrega}.rs` (20 testes unitários, `R2`), os casos de uso
`src/aplicacao/{autenticar_conta,executar_controle,drenar_entrega,publicar_status}.rs` (14 testes
unitários com dublês, `R3`) e as `src/porta/{contas,repositorio_entrega,controle,relogio,metricas}.rs`
(contratos sem borda, `R3`). A `R4` moveu CPSock, HTTP, arquivo, memória, PostgreSQL, ECAP e peer para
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
são 19 arquivos de teste e 158 testes verdes. O login CPSock real (`_MSG_AccountLogin` → `0x011C`/`0x010A`,
`adaptador/entrada/cpsock`, `V` 2026-12-15) é provado nos dois canais com recusa de credencial e estado
inválidos em `tests/e2e/login_dois_canais.rs` (`V` 2026-12-15). O listener de jogo ainda não tem conversa
de jogo e o core roda com cena vazia até o catálogo de mapas; o processo sobe com `modo=eprod-passo0`.

## 3. O que a métrica não mede

- **Seleção, personagem, movimento e conversa de jogo:** sem implementação; o login CPSock já atende
  `_MSG_AccountLogin`, e a porta de jogo aceita TCP e fecha sem resposta (`V`, 2026-12-15). O roteiro
  continua em [`esqueleto-de-ponta-a-ponta.md`](esqueleto-de-ponta-a-ponta.md) §7.
- **`ECAP` e peer A1:** existem como harness de captura; a CLI `wyd-captura` foi restaurada em
  `wyd-client/tools/` (2026-12-15); a captura real não foi executada e `LPRT-03`/`LPRT-06` seguem
  bloqueadas como prova.
- **Cobertura:** medida no lote do PR #335 (2026-12-04, 87,52 % com `bin`/`main` ignorados); não há piso
  bloqueante próprio deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
