> Pergunta: "em que estado está o `wyd-admin` hoje e o que falta para ele entrar em execução contínua?"
> Público: Produto, arquitetura, desenvolvimento e QA do `wyd-admin`
> Dono: equipe do `wyd-admin`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`lacunas.md`](lacunas.md); [`plano-de-testes.md`](docs/planos/plano-de-testes.md); `crates/wyd-admin/`
> Revisado em: 2026-12-19

**Estado:** execução. A fase 1 foi entregue (fatias `ADM-01`–`ADM-10`, issues #208–#217, 2026-12-01) e a
reorganização em camadas está **aceita** (2026-12-12), com `P0`–`P6` concluídos na mesma data.

## 1. Escopo

API HTTP/JSON interna, server-to-server, que o BFF do portal chama para **escrever em `game`**: moderação
de conta, carteira, canal, imposto, preço e custódia de item do mercado global. Kick e broadcast usam
`POST /internal/v1/control` no `wyd-server`, de forma síncrona, com ack. O admin não tem tela, não atende
navegador e não escreve em `portal`.

## 2. O que existe (`V`, 2026-12-19)

| Fato | Medição |
|---|---|
| `src/` | 127 arquivos `.rs`, 13.756 linhas |
| Chamadas `sqlx::query*` | 0 — o SQL, o pool e a transação pertencem ao `wyd-db` |
| Módulos acima de 300 linhas | 0; os maiores são `bootstrap/banco/mod.rs` (284) e `adaptadores/entrada/http/conteudo/dto/detalhe.rs` (281) |
| `tests/` | 30 arquivos `.rs`, 6.988 linhas |
| Dependência de `wyd-db` | `wyd-db = { path = "../wyd-db" }` no `Cargo.toml` (linha 27); árvore em camadas aplicada (`P0`–`P6`) |

## 3. Decisões do dono (2026-12-11)

| ID | Decisão |
|---|---|
| `D1` | O SQL é do `wyd-db`: portas, modelos e unidade de trabalho moram lá; o `wyd-admin` só consome |
| `D2` | Identificadores em português; camadas `dominio`, `aplicacao`, `adaptadores`, `infra`, `bootstrap` |
| `D3` | Rota RESTful: recurso no plural, caminho plano, sem prefixo de finalidade |
| `D4` | Alvos de teste mantidos: `contrato` e `sistema` |

## 4. O que falta

- **Nenhuma pendência de camadas ou lacuna no `wyd-admin`.** A `D1` está registrada em `ADR-ADM-0003`
  (aceita em 2026-12-12; a migration `0033` documenta a fronteira) e `P0`–`P6` fecharam os nove
  critérios de §10 do plano.
- **Dependências externas (fora do crate):** custódia real do binário admin e carga de 10 mil anúncios
  (`LAC-POR-09`/`LAC-POR-10` no `wyd-portal`; o agendador de fechamento de leilão é operação do
  `wyd-ops`); `G-18` (cash shop) depende de provedor externo de pagamento escolhido e credenciais
  (`RF-POR-002`) e das tabelas `portal.shop_*`/`portal.premium_balance` no `wyd-db`.
- **Revisão de transporte (2026-12-18, complementada em 2026-12-19):** o servidor HTTP interno
  ganhou teto de 16 KiB de cabeçalho, 2 MiB de corpo, prazo total de 5 s com respostas
  `408`/`413`/`504` e prazo de 2 s em `Banco::pronto`/`Banco::consultar_acao`; em 2026-12-19 a
  escrita da resposta passou a usar o restante do mesmo prazo total, sem novo prazo de 5 s, e a
  revisão de bordas passou a recusar `Content-Length` inválido/conflitante/overflow e cabeçalho ou
  corpo truncados com `400`/`413` (`lacunas.md` §§Revisão de 2026-12-18, Revisão de 2026-12-19 e
  Revisão de 2026-12-19 — bordas de leitura HTTP); o fechamento de 2026-12-19 adicionou teto de
  32 conexões simultâneas (a excedente espera vaga na fila do sistema, sem nova tarefa),
  centralizou `PRAZO_CONTROLE_TOTAL` em 3,5 s (2 s de transação + 1,5 s de ack) e testou a
  correspondência dos prazos/limites documentados; 16 testes unitários no transporte (14 em
  `servidor/testes.rs` e 2 em `servidor/testes/conexoes.rs`; `lacunas.md` §Revisão de 2026-12-19
  — teto de conexões, prazos e simplificação). Em 2026-12-19 a guarda
  `prazos_sql_do_wyd_db_batem_com_o_documentado` passou a conferir os 18 literais
  `statement_timeout = '2s'`/`lock_timeout = '1500ms'` do caminho `pg` contra as constantes do
  admin e o alvo `sistema` passou 97/97 em PostgreSQL 17 descartável (178 testes em
  `--all-targets`). Nenhuma lacuna aberta permanece.

## 5. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | plano aceito: camadas, nomes, fases `P0`–`P6` e critério de saída |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão; **0** abertas |
| [`plano-de-testes.md`](docs/planos/plano-de-testes.md) | pirâmide, alvos por assunto e guarda de arquitetura |
| [`specs/acoes.md`](docs/specs/acoes.md) | contrato de cada rota de ação |
| [`specs/requisitos.md`](docs/specs/requisitos.md) | requisitos funcionais e regras de negócio |

## 6. Como verificar

```bash
grep -rn 'sqlx::query' crates/wyd-admin/src | wc -l   # 0 em 2026-12-18 (D1 aplicada)
grep -n 'wyd-db' crates/wyd-admin/Cargo.toml          # 1 dependência de caminho (linha 27)
cargo test -p wyd-admin --all-targets
cargo test -p wyd-admin --features pg --test sistema -- --test-threads=1
```
