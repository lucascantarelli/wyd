> Pergunta: "em que estado está o `wyd-admin` hoje e o que falta para ele entrar em execução contínua?"
> Público: Produto, arquitetura, desenvolvimento e QA do `wyd-admin`
> Dono: equipe do `wyd-admin`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`lacunas.md`](lacunas.md); [`plano-de-testes.md`](docs/planos/plano-de-testes.md); `crates/wyd-admin/`
> Revisado em: 2026-12-14

**Estado:** execução. A fase 1 foi entregue (fatias `ADM-01`–`ADM-10`, issues #208–#217, 2026-12-01) e a
reorganização em camadas está **aceita** (2026-12-12), com `P0`–`P6` concluídos na mesma data.

## 1. Escopo

API HTTP/JSON interna, server-to-server, que o BFF do portal chama para **escrever em `game`**: moderação
de conta, carteira, canal, imposto, preço e custódia de item do mercado global. Kick e broadcast usam
`POST /internal/v1/control` no `wyd-server`, de forma síncrona, com ack. O admin não tem tela, não atende
navegador e não escreve em `portal`.

## 2. O que existe (`V`, 2026-12-11)

| Fato | Medição |
|---|---|
| `src/` | 55 módulos `.rs`, 12.276 linhas |
| Chamadas `sqlx::query*` | 87, em 16 módulos |
| Módulos acima de 300 linhas | 17; o maior é `src/http/mod.rs` (824) |
| `tests/` | 5.075 linhas; `tests/sistema/integracao_pg.rs` sozinho tem 1.206 |
| Dependência de `wyd-db` | nenhuma no `Cargo.toml` — a árvore em camadas ainda não foi aplicada ao código |

## 3. Decisões do dono (2026-12-11)

| ID | Decisão |
|---|---|
| `D1` | O SQL é do `wyd-db`: portas, modelos e unidade de trabalho moram lá; o `wyd-admin` só consome |
| `D2` | Identificadores em português; camadas `dominio`, `aplicacao`, `adaptadores`, `infra`, `bootstrap` |
| `D3` | Rota RESTful: recurso no plural, caminho plano, sem prefixo de finalidade |
| `D4` | Alvos de teste mantidos: `contrato` e `sistema` |

## 4. O que falta

- **ADR da `D1`.** Mudar a fronteira `wyd-admin` × `wyd-db` exige ADR aceito, e ele não existe
  (`reorganizacao-em-camadas.md` §10, item 1).
- **Aplicar as camadas ao código.** A árvore de `src/` ainda é a das fatias, não a das camadas.
- **Custódia real do binário admin e carga de 10 mil anúncios** — lacunas do `wyd-portal`
  (`LAC-POR-09`/`LAC-POR-10`), que dependem deste crate.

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
grep -rn 'sqlx::query' crates/wyd-admin/src | wc -l   # 87 em 2026-12-11; o alvo da D1 é zero
grep -n 'wyd-db' crates/wyd-admin/Cargo.toml          # vazio hoje; a D1 adiciona
cargo nextest run -p wyd-admin --tests
```

O registro do que saiu desta árvore em 2026-12-14 está em
[`LIMPEZA-2026-12-14.md`](../LIMPEZA-2026-12-14.md).
