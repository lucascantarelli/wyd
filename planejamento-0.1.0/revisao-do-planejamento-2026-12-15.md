# Revisão do planejamento — 2026-12-15

> Pergunta: "o planejamento está coerente, completo e pronto para a fase `0`; o que resta de fato?"
> Público: donos de sistema, arquitetura, desenvolvimento, QA, operação e agentes
> Dono: arquitetura (consolidação) — cada fato tem dono citado
> Base: `AGENTS.md`; [`README.md`](../README.md); [`GAP_INVENTORY.md`](GAP_INVENTORY.md); [`checklist-aceite-donos.md`](checklist-aceite-donos.md); os oito planos de camadas e as páginas de `planejamento-0.1.0/wyd/`
> Revisado em: 2026-12-15

**Estado:** revisão documental concluída. Nenhum código foi alterado, nenhum commit foi criado e nenhum push foi feito.

**Atualização de execução (2026-12-15):** a CLI `wyd-captura` foi restaurada em `wyd-client/tools/` e reintegrada ao workspace (33 testes verdes, fmt e clippy limpos); as reservas `config`/`auth` do `wyd-server` foram removidas na R0 e o crate passou com 90 testes; `R1`–`R7` fecharam o servidor com 158 testes verdes. O item 15 da fila aplicou `N1`/`C1`/`S1`/`B1` sem captura: `wyd-net` 34 testes, `wyd-core` 38, `wyd-sim` 41 e `wyd-bots` 29; o item 18 aplicou `N2`/`C2`/`S2`/`B2` também sem captura: `wyd-net` 36 testes (23 lib, 12 integração, 1 carga), `wyd-core` 40 (20 lib, 20 unidade em 6 arquivos), `wyd-sim` 42 (22 lib, 19 contrato, 1 propriedade) e `wyd-bots` 37 (22 lib, 7 contrato, 8 sistema), com modelo/domínio puros, helper HTTP interno comum aos três bots e guardas de pureza sem achados. `fmt`, `clippy -D warnings`, testes dos quatro crates, `cargo test -p wyd-server`, `make doc-build`, `docker compose config --quiet` e `git diff --check` verdes. O item 19 aplicou `P1` do `wyd-protocol`: 82 testes verdes (57 lib, 21 contrato, 4 integração), com contrato de erro dos 23 payloads, roundtrip no fio dos 23 layouts e recusa de `Size`/truncamento no codec. O item 20 aplicou `P2` do `wyd-protocol`: `modelo/{cabecalho,limites,opcode}` e `quadro/{leitura,escrita,validacao,campos}` extraídos, leitura separada de validação, `payload/mod.rs` com 169 linhas e nenhum payload com socket/IO; a revisão fresca da P1/P2 removeu o teste dedicado duplicado de `decode_checked`, estendeu o roundtrip de fio aos 23 payloads e simplificou os helpers; 83 testes verdes (59 lib, 20 contrato, 4 integração) e `cargo test -p wyd-server` verde. O item 21 aplicou `B3` do `wyd-bots`: 37 testes verdes (19 lib, 7 contrato, 11 sistema), `porta/{ambiente,cliente_jogo,relogio,saida_relatorio}`, `adaptador/cliente/http`, `aplicacao/{executar_cenario,executar_carga,executar_convivencia}` e `bootstrap/{configuracao,processo}` criados, `main.rs` fino, leitura de `WYD_BOTS_*` só no bootstrap, módulos antigos removidos, dublês de cliente/relógio provando QA sem socket e falha isolada em carga/convivência sem derrubar o lote; 27 `.rs` em `src/`, todos ≤300 (maior `reporting/mod.rs`, 163). O item 22 aplicou `L1` do `wyd-launcher`: 134 testes verdes (67 lib, 11 unidade, 28 contrato, 28 integração; 12 `.rs` em `src/`, 17 `.rs` de teste, 0 `#[ignore]`), com vetores de canonização/assinatura/hash/config, encoder do `serverlist` igual ao golden, recusas de grupo/canal/slot/nome, dublê da porta `Fonte` no patch (fonte, tamanho e rollback de arquivo novo + anterior) e correção da recusa de grupo/canal/slot no `serverlist`; `L2`–`L6` seguem pendentes. Nenhum commit, push ou mudança de CI/gate foi feito.

## 1. Estado verificado (`V`, 2026-12-15)

| Fato | Estado atual |
|---|---|
| Série de migrations | 38 arquivos `.sql` em `crates/wyd-db/migrations/` (`0001`–`0038`) |
| Seeds | 7 arquivos em `crates/wyd-db/seeds/` |
| ADRs | 28 arquivos `adr-*.md` em `wyd-docs/docs/sistemas/` |
| Skills do projeto | 43 `SKILL.md` em `.agents/skills/` |
| Documentação | `make doc-build` (Zensical `--strict`) sem issues |
| `wyd-ops/` | Dockerfiles e `scripts/`; sem CLI própria e sem perfil de verificação no Compose |
| `wyd-client/tools/` | CLI `wyd-captura` restaurada em 2026-12-15; falta executar a captura A1 e obter a primeira ficha assinada (`LCLI-03`) |
| MCP | `freebuff-memory` com entidades do projeto e dos sistemas; `freebuff-sequential-thinking` disponível |
| Higiene | `git diff --check` exit 0 |

## 2. Pendências abertas

| Lacuna | Sistema | O que falta | Dono |
|---|---|---|---|
| `LPRT-03`, `LPRT-06` | `wyd-protocol` | captura A1 e segunda leitura; `LPRT-06` espera a captura antes do encoding | `wyd-server` + `wyd-client` |
| `LCLI-03` | `wyd-client` | primeira ficha de captura assinada (operador ≠ revisor) | produto + QA |
| `LNET-01` | `wyd-net` | medição de carga em loopback | QA + `wyd-ops` |
| `LSIM-09` | `wyd-sim` | fonte publicada do deslocamento | `wyd-sim` |
| `A11`, `A20`, `M21` | `wyd-db` | evidência externa ou registro | `wyd-db` |

## 3. Decisões e aceite

As decisões e o estado dos oito planos estão em [`checklist-aceite-donos.md`](checklist-aceite-donos.md). O aceite dos oito planos está `aceito` e a fase `0` segue a ordem de [`caminho-critico-das-decisoes.md`](caminho-critico-das-decisoes.md).

## 4. Documentação e ferramentas

- O padrão editorial é Diátaxis na árvore publicada `wyd-docs/docs/`, com cabeçalho de página, marca de evidência (`V`/`H`/`P`), um dono por fato e build estrito via `make doc-build`.
- O site é Zensical (`wyd-docs/zensical.toml`); a publicação é por GitHub Pages (`pages.yml`).
- Valem as regras de `AGENTS.md` §9: hooks de sessão são configuração local do cliente; `.pre-commit-config.yaml` cobre higiene e formatação; `make doc-build` cobre links e âncoras.
- RAG do agente é o próprio `AGENTS.md` e os documentos que ele cita; não há recurso nativo de indexação no cliente.

## 5. Recomendações

1. ~~Restaurar ou reimplementar a ferramenta de captura de `wyd-client` na fase `0` antes de operar a A1.~~ **Feito em 2026-12-15:** CLI restaurada em `wyd-client/tools/`; resta executar a A1 com operador e segunda leitura.
2. Avaliar a publicação de referência OpenAPI do `wyd-admin` e do threat model do portal quando a fase de produção começar.
3. Manter a conferência de skills em leitura e revisão; a prova de carga é o registro no PR.
