# wyd-launcher — visão geral

> Pergunta: "o que o launcher faz antes do jogo abrir e de quem ele depende?"
> Público: Desenvolvedor novo, produto e operação
> Dono: equipe do wyd-launcher

**Estado:** vigente (2026-12-21); `L0`, `L1`, `L2`, `L3`, `L4`, `L5` e `L6` executados no plano de camadas e `U1`–`U4`/`U6` executadas na UI (171 testes verdes no launcher, 77 em `src/`, e 66 na UI; em 2026-12-19 a revisão de supervisão de processo fez `ProcessoLocal` recolher o filho sem zumbi e desanexar `stdin`/`stdout`/`stderr`, `lacunas.md` §6; em 2026-12-21 a guarda de adaptadores foi corrigida, a classificação de build ficou em `dominio/build_wyd.rs` e `adaptador/processo/` foi dividido em `mod.rs`, `apoio.rs` e `testes.rs`; 13 `.rs` em `src/` da UI com 883 linhas, maior 253, `main.rs` com 65 linhas; página em `web/{index.html,estilo.css,tela.js}` com 478 linhas; `tests/qualidade/guardas.rs` fecha importação/borda/teto 300; `U5` smoke Windows/WebView bloqueado por Windows/MSVC/WebView2 e pulado; não há item não bloqueado no launcher; seguem bloqueados `Q-LC-1/2/4`, `G-19`, `U5` e `LLCH-04`; em 2026-12-18 `FonteHttp` limita o corpo ao `size` declarado no manifesto, `lacunas.md` §5).

O `wyd-launcher` é a aplicação desktop (Tauri) que coloca o cliente no estado certo antes de abrir:
confere integridade dos arquivos, aplica patch publicado, mostra notícias e a lista de canais, e
inicia o jogo. É o dono do manifesto, do patch e da integridade do lado do jogador.

## O que ele não faz

| Fora | Dono |
|---|---|
| conteúdo do patch e versão do cliente | `wyd-client` |
| hospedagem do artefato | `wyd-ops` |
| topologia de canais | `wyd-server` |
| login de pessoa e notícias | `wyd-portal` |
| handshake e login do jogo | `wyd-net` / `wyd-protocol` |

## O que falta

**Nenhuma pergunta aberta.** As quatro lacunas fecharam: o formato do manifesto
(`LLCH-01`, `Q-LCH-1` = A: JSON versionado e canônico com `sha256` por arquivo), a lista de canais
(`LLCH-02`, `Q-LCH-2` = A: portal/publicação com cache local, lendo `game.server_channel`), a assinatura
(`LLCH-03`, `Q-LCH-3` = A: Ed25519 destacado, verificado antes de aplicar) e a distribuição (`LLCH-04`,
`Q-LCH-4` = A: instalador Tauri NSIS + updater Ed25519 pelo `wyd-ops`). Esta página não afirma URL
publicada nem artefato implementado.

## Limite desta documentação

- Não afirma versão publicada nem tamanho de patch: nada foi publicado.
- Não promete atualização automática implementada: `LLCH-04` decidiu o desenho, mas o updater não existe.
## Decisões registradas

As quatro decisões — `LLCH-01`–`LLCH-04` — estão em `Decisões do `wyd-launcher (`planejamento-0.1.0/wyd-launcher/docs/proposta-decisoes-launcher.md`); todas fecharam por resposta do dono (`Q-LCH-1`–`Q-LCH-4` = A) e o estado de cada lacuna continua em `lacunas.md`.

## Mapa de páginas

Este mapa garante que toda página de `docs/` seja alcançável a partir deste índice; a pasta dona continua sendo a fonte do conteúdo.

### arquitetura

- [componentes](arquitetura/componentes.md)
- [adr/index](arquitetura/adr/index.md)

### planos

- `reorganizacao-em-camadas` (`planejamento-0.1.0/wyd-launcher/docs/planos/reorganizacao-em-camadas.md`)
- `reorganizacao-da-ui-em-camadas` (`planejamento-0.1.0/wyd-launcher/docs/planos/reorganizacao-da-ui-em-camadas.md`)
- `metricas` (`planejamento-0.1.0/wyd-launcher/docs/planos/metricas.md`)
- `plano-de-testes` (`planejamento-0.1.0/wyd-launcher/docs/planos/plano-de-testes.md`)

### specs

- `manifesto-e-patch` (`planejamento-0.1.0/wyd-launcher/docs/specs/manifesto-e-patch.md`)
- `requisitos` (`planejamento-0.1.0/wyd-launcher/docs/specs/requisitos.md`)
