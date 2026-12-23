> Pergunta: "em que estado está o `wyd-protocol` hoje e o que falta para fechar as fases de camadas?"
> Público: desenvolvimento, arquitetura e QA do `wyd-protocol`
> Dono: equipe do `wyd-protocol`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`metricas.md`](docs/planos/metricas.md); [`requisitos.md`](docs/specs/requisitos.md); [`lacunas.md`](lacunas.md); `crates/wyd-protocol/`
> Revisado em: 2026-12-18

**Estado:** execução. O catálogo tem 198 opcodes e 28 layouts de payload portados; o build-alvo é
**7662** (`ADR-PRT-0001`). Nenhuma das 5 famílias de golden de captura foi aceita. O plano de camadas
foi aceito em 2026-12-15 e as fases `P0`, `P1` e `P2` foram executadas; em 2026-12-16 entraram os
payloads de seleção/entrada em cena (`CNFAccountLogin`, `CNFCharacterLogin`, `CharacterLoginFail`) e os
de troca de canal (`MessageWhisper`, `DBCNFServerChange`); a `P3` em 2026-12-17 migrou codec e payloads
para módulos por assunto em português, a `P4` isolou `src/gerado/` e fixou a integridade, e a `P5`
fechou roundtrip dos 28 layouts, propriedade/fuzz de tamanho e guardas de IO e de 300 linhas; o gerador
versionado (`LPRT-16`) foi implementado em 2026-12-17 como comando `wyd-protocol-gerar` em
`src/bin/gerar/`, com entrada em `entrada/7662/` e teste de diff. A suíte ficou com 111 testes verdes
(68 lib, 34 contrato, 6 integração, 3 propriedade; 40 `.rs` em `src/`, 10 `.rs` de teste, 3 alvos de
teste, 49 funções públicas); o plano `P0`–`P5` está concluído e o complemento `LPRT-16` foi entregue
sem nova fase. Em 2026-12-18 o último pendente do mapa de migração foi fechado: `src/error.rs` virou
`src/erro.rs`, `lib.rs` reexporta `erro::{ErrorClass, ProtocolError}` e a guarda de contrato
`modulo_de_erro_usa_nome_em_portugues` reprova a volta de `error.rs`.

## 1. Escopo

Modelo de fio, codec, validação e tabelas geradas. O `wyd-protocol` é a fonte do contrato de bytes que
`wyd-net` transporta e `wyd-core` interpreta; não abre socket e não decide regra de jogo.

## 2. O que existe

As medições de módulo, teste e catálogo estão na §2 do
[`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) e na
[`metricas.md`](docs/planos/metricas.md) (`V`, 2026-12-04). Esta página não repete número.

## 3. Decisões do dono (2026-12-14)

| Decisão | Como fica |
|---|---|
| Camadas | `dominio`, `aplicacao`, `adaptadores`, `infra`, `bootstrap` |
| Fases | `P0`–`P5` |
| Cobertura | 85% na fase `P0`, sem os arquivos `gerado/` |
| Teto de arquivo | 300 linhas com guarda; nenhum arquivo manual acima do teto; tabela gerada é exceção |

## 4. O que falta

- **Aceite do plano**: concluído em 2026-12-15; `P0`–`P5` executadas em 2026-12-15/17 (28 layouts; 110
  testes: 68 lib, 34 contrato, 6 integração, 3 propriedade; 40 `.rs` em `src/`, 10 `.rs` de teste e 3 alvos),
  com o rename `error.rs` → `erro.rs` fechado em 2026-12-18 e guarda de nome em `guardas.rs`,
  sem inventar handshake, preservando os bytes das fixtures sintéticas, isolando `gerado/` e entregando
  guardas de IO/dependências e de 300 linhas; o gerador próprio `LPRT-16` foi entregue em 2026-12-17 com
  comando `wyd-protocol-gerar`, entrada `entrada/7662/` e teste de diff; não há fase `P6` definida no
  planejamento atual do protocolo.
- **Goldens de captura**: 0 de 5 famílias aceitas; há capturas reais de 2026-12-20/21 (34 sessões com
  bruto, 6 completas, 0 aceitas; `wyd-client/registro-do-cliente.md` §7.3); sem golden, o cenário de fio
  continua em `H`.
- **Lacunas de prova**: `LPRT-03` e `LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro
  (`lacunas.md` §1: 20 fechadas, 0 bloqueadas); as capturas reais do `WYD.exe` foram executadas em
  2026-12-20/21, mas a aceitação/golden segue pendente de segunda leitura independente e anonimização.
- **Condicionais externos**: a paridade real em golden depende da aceitação da captura A1 (captura
  completa em `a1-7662-2026-12-21-01`; faltam segunda leitura independente e anonimização; 0 de 5 famílias
  aceitas); o gerador próprio versionado (`LPRT-16`) e o teste de diff já existem no crate, em
  `src/bin/gerar/` e `entrada/7662/`; nenhum dado é inventado.

## 5. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | fonte: camadas, fases `P0`–`P5`, contratos de fio |
| [`metricas.md`](docs/planos/metricas.md) | medição do planejamento e do crate |
| [`plano-de-testes.md`](docs/planos/plano-de-testes.md) | alvos e o que cada teste prova |
| [`requisitos.md`](docs/specs/requisitos.md) | requisitos `RF-PRT` e `RNF-PRT` |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão |
| [`proposta-decisoes-protocol.md`](docs/proposta-decisoes-protocol.md) | registro das decisões `Q-PRT-*` |

## 6. Como verificar

```bash
cargo nextest run -p wyd-protocol --tests
make doc-build                              # link e âncora do site
```

O registro do que saiu desta árvore em 2026-12-14 está em
o corte documental §8.18.
