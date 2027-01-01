> Pergunta: "em que estado está o `wyd-launcher` hoje e o que falta para ele abrir a primeira fase do plano de camadas?"
> Público: desenvolvimento, arquitetura e QA do `wyd-launcher`
> Dono: equipe do `wyd-launcher`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`reorganizacao-da-ui-em-camadas.md`](docs/planos/reorganizacao-da-ui-em-camadas.md); [`metricas.md`](docs/planos/metricas.md); [`lacunas.md`](lacunas.md); `crates/wyd-launcher/`
> Revisado em: 2026-12-21

**Estado:** execução. As fatias `F1`–`F3` foram entregues em **2026-12-04**: launcher funcional com
atualização por manifesto e patch, verificação de integridade e UI. Os dois planos de reorganização em
camadas foram aceitos em **2026-12-15**; no mesmo dia as fases `L0`, `L1`, `L2`, `L3`, `L4`, `L5` e `L6`
foram executadas (158 testes verdes no launcher e 21 na UI naquele marco). As fases `U1`, `U2`, `U3`, `U4` e `U6`
da UI foram executadas em **2026-12-16** (58 testes verdes na UI no Linux: 13 de estado + 42 de
comando + 3 guardas; `main.rs` com 65 linhas; página em `web/{index.html,estilo.css,tela.js}` com
478 linhas; `tests/qualidade/guardas.rs` fecha importação/borda Tauri/teto 300 por nome); o smoke Windows/WebView
(`U5`) está bloqueado por Windows/MSVC/WebView2 e foi pulado; não há item pendente não bloqueado no launcher; a `N3`, a `N4` e a `N5` do `wyd-net` foram fechadas em 2026-12-17 (perfil medido de `LNET-01` no listener
CPSock, recusa tipada, adaptador Tokio consumido pelo CPSock e guarda de importação/300 linhas em
`tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs`; 68 testes verdes, cobertura 89,03% linhas/89,77% regiões e
verificação na §4.6.3/§4.6.4); o plano `N0`–`N5` está concluído e não há próximo item executável
desbloqueado na fila. `Q-LC-1/2/4`,
`G-19`, `U5` e `LLCH-04` seguem com os bloqueios registrados na fila de 2026-12-17. Em
**2026-12-18** a revisão de endurecimento limitou o corpo de `FonteHttp` ao `size` declarado no
manifesto (`lacunas.md` §5), com 159 testes verdes naquele marco (67 lib, 11 unidade, 52 contrato, 29
integração) e 58 na UI. Em **2026-12-19** a revisão de supervisão de processo (`lacunas.md` §6) fez
`ProcessoLocal` desanexar `stdin`/`stdout`/`stderr` e recolher o filho em thread de fundo, com 2
testes Linux em `tests/integracao/processo.rs`, totalizando 161 testes verdes no launcher (67 lib,
11 unidade, 52 contrato, 31 integração) e 66 na UI (13 estado + 50 comando + 3 guardas; 8 novos em 2026-12-19). Em **2026-12-21** a guarda de adaptadores foi corrigida, a classificação de build/hash foi para `dominio/build_wyd.rs` e a suíte foi remedida em **171 testes verdes** no launcher (**77 lib/`src/`**, 11 unidade, 52 contrato, 31 integração) e 66 na UI; `adaptador/processo/` tem `mod.rs`, `apoio.rs` e `testes.rs`.

## 1. Escopo

Launcher do jogo: download, verificação e aplicação de patch, termos de aceite e atalho, e a UI que o
acompanha. Não decide regra de jogo, não fala com o servidor de jogo e não escreve SQL.

## 2. O que existe

As medições de módulo, teste e cobertura estão na §2 do
[`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) e na
[`metricas.md`](docs/planos/metricas.md) (`V`, 2026-12-15). Esta página não repete número.

## 3. Decisões do dono (2026-12-14)

| Decisão | Como fica |
|---|---|
| Camadas | `modelo`, `dominio`, `aplicacao`, `porta`, `adaptador` e `bin` (plano §4) |
| UI | plano próprio, [`reorganizacao-da-ui-em-camadas.md`](docs/planos/reorganizacao-da-ui-em-camadas.md) |
| `G-19` | aceite de termos e atalho aceito em 2026-12-07 |

## 4. O que falta

- **Aceite dos planos**: concluído em 2026-12-15 (`checklist-aceite-donos.md` §2).
- **`L0` e `L1`**: feitas em 2026-12-15; matriz publicada e 134 testes na `L1` (vetores, recusas e
  rollback, com dublê da porta `Fonte` no patch).
- **`L2`**: feita em 2026-12-15; `modelo/` e `dominio/` puros extraídos, fachadas de topo mantêm a API
  pública e `tests/contrato/modelo_dominio.rs` guarda a pureza; 137 testes verdes naquele marco.
- **`L3`**: feita em 2026-12-15; portas `Fonte`, `Arquivo`, `Processo` e `Relogio`, casos de uso em
  `aplicacao/` e `ArquivoLocal` extraídos, fachadas mantêm a API pública e
  `tests/contrato/aplicacao.rs` prova pureza e casos de uso com dublês; total de 146 testes verdes.
- **`L4`**: feita em 2026-12-15; adaptadores HTTP, arquivo/fonte de diretório, processo e relógio e
  codecs `serverlist`/`sn.bin`, `Config.bin` e `WYT` movidos para `adaptador/`, com fachadas e API
  pública preservadas; `tests/contrato/adaptadores.rs` prova portas e substituição; 149 testes verdes.
- **`L5`**: feita em 2026-12-15; API fina em `src/api/` (`Api::com_portas` para dublês, `ErroApi` e
  `Progresso`/`PlanoAtualizacao` tipados) e UI importando só `wyd_launcher::api`, sem verificar
  assinatura nem aplicar patch; `tests/contrato/interface.rs` prova a fronteira; 155 testes no
  launcher e 21 na UI naquele marco.
- **`L6`**: feita em 2026-12-15; `tests/qualidade/importacao.rs` guarda importações entre camadas, a
  fronteira da UI e o teto de 300 linhas reprovando pelo nome, e os três arquivos acima do teto
  (`modelo/configuracao.rs`, `dominio/verificacao.rs`, `dominio/assinatura.rs`) foram divididos em
  14 módulos ≤300 sem mudar fachadas nem comportamento; 71 `.rs` em `src/` (5636 linhas hoje;
  4905 na `L6`), 23 `.rs` de teste e 171 testes verdes no launcher (77 lib, 11 unidade, 52 contrato,
  31 integração) + 66 na UI (21 na L6; 8 novos em 2026-12-19). A fila do launcher fecha em `L0`–`L6`.
- **`U1` da UI**: feita em 2026-12-16; `tests/estado.rs` (5 testes) e `tests/comando.rs` (7 testes)
  exercitam estado, parsing, campo obrigatório/extra, mensagem de erro e o corpo do Salvar sem
  WebView; `src/lib.rs`, `src/estado.rs`, `src/erro.rs` e `src/comandos/configurar.rs` formam a
  superfície testável inicial (33 testes naquele marco).
- **`U2` da UI**: feita em 2026-12-16; `EstadoDaTela` explícito (`Carregando`/`Pronta` com
  `concluir`, `recarregar`, `trocar_pasta` e `TransicaoInvalida`) integrado ao estado gerenciado do
  `main.rs`, e códigos, textos e registros de `ErroApi` centralizados em `erro.rs` (sem `match` de
  erro no `main.rs`). `tests/estado.rs` (13 testes) e `tests/comando.rs` (9 testes) cobrem todas as
  transições válidas/recusadas e os logs/códigos de erro. `cargo test -p wyd-launcher-ui` está verde
  no Linux com 43 testes naquele marco.
- **`U3` da UI**: feita em 2026-12-16; os cinco comandos foram divididos em
  `src/comandos/{verificar,atualizar,configurar,escolher_pasta,abrir_jogo}.rs`, a borda Tauri em
  `src/adaptador/tauri.rs` e os caminhos/log em `src/adaptador/caminho.rs`; `main.rs` ficou com 65
  linhas (só composição) e os 21 testes inline foram movidos para `tests/comando.rs`, que ganhou
  casos reais de `estado`, `escolher_pasta`, `salvar`, `jogar`, `--check` e guarda de IO direto.
  `cargo test -p wyd-launcher-ui` estava verde naquele marco no Linux com 58 testes (13 estado + 42 comando + 3 guardas, sem
  inline; 64 no estado atual).
- **`U4` da UI**: feita em 2026-12-16; a página foi separada em `web/index.html` (111 linhas),
  `web/estilo.css` (136) e `web/tela.js` (231), 478 linhas no total, sem estilo/script/evento inline.
  O HTML ganhou rótulos `for`, link para pular, `:focus-visible`, regiões `status` com `aria-live`,
  `aria-busy`, `aria-valuetext`, movimento reduzido e nenhuma credencial; 4 testes novos de página
  em `tests/comando.rs` cobrem o vínculo HTML/CSS/JS, os ids/rótulos, a acessibilidade e os cinco
  comandos IPC. A página foi revisada em Chromium local (servidor estático) com árvore de
  acessibilidade, sem substituir o smoke Windows (`U5`).
- **Canais** (`Q-LC-1`/`Q-LC-2`): a lista de canais espera captura de tráfego do cliente; não bloqueia
  `L1`–`L6`.
- **Manifesto e patch**: o formato está escrito; a origem das versões segue em `lacunas.md`.
- **UI** (`U5`–`U6`) e empacotamento/updater (`LLCH-04`): `U1`–`U4` e `U6` foram feitas (66 testes
  verdes na UI no estado atual: 13 estado + 50 comando + 3 guardas; `tests/qualidade/guardas.rs` fechou importação/borda/teto 300; 8 novos em 2026-12-19); `U5` (smoke Windows/WebView)
  está bloqueado por Windows/MSVC/WebView2 e foi pulado, com limitação de CI Linux registrada; NSIS e
  updater não existem.

## 5. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | fonte: camadas, fases e critério de saída |
| [`reorganizacao-da-ui-em-camadas.md`](docs/planos/reorganizacao-da-ui-em-camadas.md) | fonte da UI |
| [`metricas.md`](docs/planos/metricas.md) | medição do planejamento e do crate |
| [`plano-de-testes.md`](docs/planos/plano-de-testes.md) | alvos e o que cada teste prova |
| [`g-19-aceite-de-termos-e-atalho.md`](docs/specs/g-19-aceite-de-termos-e-atalho.md) | aceite de termos e atalho |
| [`lista-de-canais.md`](docs/specs/lista-de-canais.md) | canais do launcher |
| [`manifesto-e-patch.md`](docs/specs/manifesto-e-patch.md) | formato do manifesto e do patch |
| [`requisitos.md`](docs/specs/requisitos.md) | requisitos `RF-LCH` e `RNF-LCH` |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão |
| [`proposta-decisoes-launcher.md`](docs/proposta-decisoes-launcher.md) | registro das decisões `Q-LC-*` |

## 6. Como verificar

```bash
cargo test -p wyd-launcher --all-targets
make doc-build                               # link e âncora do site
```

O registro do que saiu desta árvore em 2026-12-14 está em
o corte documental §8.17.
