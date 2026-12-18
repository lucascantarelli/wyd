> Pergunta: "em que estado está o `wyd-admin` hoje e o que falta para ele entrar em execução contínua?"
> Público: Produto, arquitetura, desenvolvimento e QA do `wyd-admin`
> Dono: equipe do `wyd-admin`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`lacunas.md`](lacunas.md); [`plano-de-testes.md`](docs/planos/plano-de-testes.md); `crates/wyd-admin/`
> Revisado em: 2026-12-17

**Estado:** execução. A fase 1 foi entregue (fatias `ADM-01`–`ADM-10`, issues #208–#217, 2026-12-01) e a
reorganização em camadas está **aceita** (2026-12-12), com `P0`–`P6` concluídos na mesma data.

## 1. Escopo

API HTTP/JSON interna, server-to-server, que o BFF do portal chama para **escrever em `game`**: moderação
de conta, carteira, canal, imposto, preço e custódia de item do mercado global. Kick e broadcast usam
`POST /internal/v1/control` no `wyd-server`, de forma síncrona, com ack. O admin não tem tela, não atende
navegador e não escreve em `portal`.

## 2. O que existe (`V`, 2026-12-17)

| Fato | Medição |
|---|---|
| `src/` | 125 arquivos `.rs`, 12.967 linhas |
| Chamadas `sqlx::query*` | 0 — o SQL, o pool e a transação pertencem ao `wyd-db` |
| Módulos acima de 300 linhas | 0; os maiores são `adaptadores/entrada/http/conteudo/dto/detalhe.rs` (281) e `adaptadores/entrada/http/despacho.rs` (278) |
| `tests/` | 29 arquivos `.rs`, 6.555 linhas |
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
grep -rn 'sqlx::query' crates/wyd-admin/src | wc -l   # 0 em 2026-12-17 (D1 aplicada)
grep -n 'wyd-db' crates/wyd-admin/Cargo.toml          # 1 dependência de caminho (linha 27)
cargo nextest run -p wyd-admin --tests
```

O registro do que saiu desta árvore em 2026-12-14 está em
o corte documental.
