> Pergunta: "em que estado está o `wyd-launcher` hoje e o que falta para ele abrir a primeira fase do plano de camadas?"
> Público: desenvolvimento, arquitetura e QA do `wyd-launcher`
> Dono: equipe do `wyd-launcher`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`reorganizacao-da-ui-em-camadas.md`](docs/planos/reorganizacao-da-ui-em-camadas.md); [`metricas.md`](docs/planos/metricas.md); [`lacunas.md`](lacunas.md); `crates/wyd-launcher/`
> Revisado em: 2026-12-15

**Estado:** execução. As fatias `F1`–`F3` foram entregues em **2026-12-04**: launcher funcional com
atualização por manifesto e patch, verificação de integridade e UI. Os dois planos de reorganização em
camadas foram aceitos em **2026-12-15**; no mesmo dia as fases `L0`, `L1`, `L2`, `L3`, `L4`, `L5` e `L6`
foram executadas (158 testes verdes no launcher e 21 na UI); o próximo item da fila é `U1` da UI.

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
- **`L6`**: feita em 2026-12-15; `tests/contrato/importacao.rs` guarda importações entre camadas, a
  fronteira da UI e o teto de 300 linhas reprovando pelo nome, e os três arquivos acima do teto
  (`modelo/configuracao.rs`, `dominio/verificacao.rs`, `dominio/assinatura.rs`) foram divididos em
  14 módulos ≤300 sem mudar fachadas nem comportamento; 68 `.rs` em `src/` (4905 linhas), 22 `.rs`
  de teste e 158 testes verdes no launcher (67 lib, 11 unidade, 52 contrato, 28 integração) + 21 na
  UI. A fila do launcher fecha em `L0`–`L6`; o próximo item é `U1` da UI.
- **Canais** (`Q-LC-1`/`Q-LC-2`): a lista de canais espera captura de tráfego do cliente; não bloqueia
  `L1`–`L6`.
- **Manifesto e patch**: o formato está escrito; a origem das versões segue em `lacunas.md`.
- **UI** (`U1`–`U6`) e empacotamento/updater (`LLCH-04`): só a UI tem código de estado inicial; NSIS e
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
