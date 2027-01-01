# Plano do `wyd-launcher`: camadas, testes e integridade

> Pergunta: "como o `wyd-launcher` separa manifesto, canonização, assinatura, patch, serverlist e abertura do cliente sem afrouxar a verificação, e como cada regra fica provada por vetor e por integração?"
> Público: desenvolvimento, arquitetura, segurança e QA do `wyd-launcher`
> Dono: equipe do `wyd-launcher`
> Base: [plano de testes](plano-de-testes.md); [métricas](metricas.md); [lista de canais](../specs/lista-de-canais.md); [manifesto e patch](../specs/manifesto-e-patch.md); [reorganização do `wyd-server`](../../../wyd-server/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-21

**Estado:** aceito (2026-12-15). As fases `L0`, `L1`, `L2`, `L3`, `L4`, `L5` e `L6` foram executadas em 2026-12-15: a `L0` publicou a matriz campo → arquivo → teste → fixture em `wyd-docs/docs/sistemas/wyd-launcher/arquitetura/componentes.md`; a `L1` fixou vetores de canonização, assinatura, hash, patch, serverlist e `Config.bin`, cobriu recusa e rollback (incluindo dublê da porta `Fonte`); a `L2` extraiu `modelo/` e `dominio/` puros, manteve os caminhos públicos como fachadas e adicionou `tests/contrato/modelo_dominio.rs` (guarda de pureza e dublês em memória); a `L3` extraiu as portas `Fonte`, `Arquivo`, `Processo` e `Relogio`, os casos de uso em `aplicacao/` e o adaptador `ArquivoLocal`, preservou a API pública pelas fachadas e adicionou `tests/contrato/aplicacao.rs` (pureza de `modelo`/`dominio`/`aplicacao` e dublês em memória das portas); a `L4` moveu HTTP, fonte de diretório, processo, relógio e os formatos `serverlist`/`sn.bin`, `Config.bin` e `WYT` para `adaptador/`, preservou as fachadas e a API pública e adicionou `tests/contrato/adaptadores.rs` (portas implementadas, drivers no adaptador e relógio substituível); a `L5` criou a fronteira fina em `src/api/` (`Api::com_portas` para dublês, `ErroApi` e `Progresso`/`PlanoAtualizacao` tipados), fez a UI importar só `wyd_launcher::api` (sem `TrustStore`, `verify` nem `patch::aplicar`) e adicionou `tests/contrato/interface.rs` (6 testes de contrato e varredura dos fontes da UI). A `L6` dividiu `modelo/configuracao.rs`, `dominio/verificacao.rs` e `dominio/assinatura.rs` em módulos abaixo de 300 linhas (reexports e fachadas preservados), criou `tests/qualidade/importacao.rs` (3 testes: prova da guarda de importação pelo nome em árvore sintética, fronteira da UI e teto de 300 também provado em árvore sintética) e atualizou métricas, plano de testes, specs e fila. `cargo test -p wyd-launcher` está verde com 171 testes (77 lib, 11 unidade, 52 contrato, 31 integração; 0 `#[ignore]`) e `cargo test -p wyd-launcher-ui` com 66 testes em 2026-12-19 (13 estado + 50 comando + 3 guardas em `tests/qualidade/guardas.rs`, sem inline; 3 arquivos de teste com 1832 linhas; eram 58 em 2026-12-16). Em 2026-12-19 a revisão de supervisão de processo (`lacunas.md` §6) fez `ProcessoLocal` recolher o filho e desanexar os descritores padrão ( `main.rs` com 65 linhas, 13 `.rs` em `src/` com 883 linhas e página em `web/` com 3 arquivos e 478 linhas). A fila do launcher fecha com `L0`–`L6`; as `U1`–`U4` e `U6` da UI foram executadas em 2026-12-16 (`U6` fechou importação/borda Tauri/teto 300 por nome); `U5` (smoke Windows/WebView) está bloqueado por Windows/MSVC/WebView2 e foi pulado, com limitação de CI Linux sem WebView registrada; não há item pendente não bloqueado no launcher; em 2026-12-18 a revisão de endurecimento limitou `FonteHttp` ao `size` declarado no manifesto (`lacunas.md` §5); a `N3`, a `N4` e a `N5` do `wyd-net` foram fechadas em 2026-12-17 (perfil medido de `LNET-01` no listener CPSock, recusa tipada, adaptador Tokio consumido pelo CPSock e guarda de importação/300 linhas em `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs`; 68 testes verdes, cobertura 89,03% linhas/89,77% regiões e verificação na §4.6.3/§4.6.4 de `medicoes-lnet-01-lbot-03.md`); o plano `N0`–`N5` está concluído e não há próximo item executável desbloqueado na fila, e
`Q-LC-1/2/4`, `G-19`, `U5` e `LLCH-04` seguem com os bloqueios da fila de 2026-12-17. Em 2026-12-21 a guarda de adaptadores foi corrigida, a classificação de build/hash ficou em `dominio/build_wyd.rs` (68 linhas) e `adaptador/processo/` foi dividido em `mod.rs` (228), `apoio.rs` (216) e `testes.rs` (183), todos ≤300; `src/` tem 71 `.rs` e 5636 linhas, `api/` tem 7 arquivos e 771 linhas.

**Início do planejamento (2026-12-14).** As 17 perguntas de aceite foram respondidas
([`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.2). O plano foi aceito em
2026-12-15; a fase `L0` foi executada no mesmo dia.

A marcação foi por sistema (opção A da §9.1 do checklist): a linha deste sistema está marcada como aceita desde 2026-12-15.

| Decisão | Como fica neste plano |
|---|---|
| `Q2` camadas | confirmadas como escritas na §3 e na §4 |
| `Q3` fases | `L0`–`L6` e o critério de saída da §5 valem |
| `Q4` matriz | matriz reduzida: a prova é esta página, com a revisão §2 |
| `Q9` ramo | piso de 85% lido do `lcov.info`, em passo novo |
| `Q11` teto | 300 linhas com guarda; os arquivos acima hoje viram dívida em `L2`–`L6` |
| `Q13` GAP | citação por seção e item, lida em 2026-12-14 |
| `Q16` UI | a UI segue neste sistema, com plano próprio (§4 da árvore) |
| `Q17` verificação | aceite documental; a validação de documento é `make doc-build` (Zensical `--strict`) na fase `L0` e no primeiro PR |
| `LLCH-06` termo e atalho | decidido em 2026-12-14: o termo do portal é reusado, com a versão aceita gravada; o atalho usa o nome do produto |

**Estado do planejamento (`V`, 2026-12-14)**

| Estado | O que |
|---|---|
| Decidido | as 17 perguntas de aceite, as fases `L0`–`L6`, `LLCH-06` e o caminho do termo do portal (G-19, §2 "Onde o texto mora") |
| Em aberto | nenhuma decisão de dono nesta página |
| Depende de | o portal publicar o texto e `/termos/atual.json` (arquivos ainda ausentes) e um servidor de patch para o download real (§2.2) |

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | árvore-alvo, fases, critérios de saída | esta página |
| `H` | comportamento de cliente e servidor de patch ainda não medido | §8, com o ID da lacuna |
| `V` | módulos, tamanhos, testes e fixtures existentes | comando, caminho e data na §2 |
| sem marca | contrato de manifesto, assinatura e patch | páginas citadas em `Base:` |

## 1. Escopo e limites

O `wyd-launcher` é o núcleo portátil do iniciador: valida manifesto, canoniza JSON, verifica
assinatura Ed25519, aplica patch por SHA-256, lê e grava `serverlist.bin`/`sn.bin`, configura
`Config.bin` e abre o `WYD.exe`. A janela Tauri fica em `wyd-launcher-ui` e chama este crate.

Fronteiras preservadas:

- A UI não verifica assinatura nem aplica patch; chama o núcleo.
- O servidor de patch é fonte HTTP; o launcher não confia no conteúdo sem assinatura.
- O launcher não autentica jogador nem fala CPSock.
- `Config.bin` e `serverlist.bin` são formatos de cliente; a regra fica aqui.

## 2. O que existe (`V`, 2026-12-15)

Comandos na raiz:

```bash
find crates/wyd-launcher/src -name '*.rs' -exec wc -l {} +
find crates/wyd-launcher/tests -type f
```

| Fato | Medição |
|---|---|
| arquivos em `src/` | 68 arquivos `.rs`, incluindo o assinador, os 7 de `api/` e os 14 módulos resultantes da divisão da `L6` |
| maior arquivo | `dominio/canonizacao.rs`, com 262 linhas; nenhum arquivo acima de 300 |
| guarda de teto | `tests/qualidade/importacao.rs` reprova pelo nome o módulo de `src/` acima de 300 linhas |
| dependências | `ed25519-dalek`, `reqwest` (blocking), `serde`, `serde_json`, `sha2`, `thiserror` |
| testes | 3 alvos descobertos automaticamente (`unidade`, `contrato`, `integracao`); 161 testes verdes em 2026-12-19 (67 lib, 11 unidade, 52 contrato, 31 integração) + 66 da UI (13 estado + 50 comando + 3 guardas, sem inline, `U1`–`U4`/`U6` em 2026-12-16 e 8 novos em 2026-12-19), 0 `#[ignore]`; 23 `.rs` de teste no launcher; fixtures de assinatura, serverlist, patch e schema (medido em 2026-12-15; UI em 2026-12-16) |
| fixtures | manifesto válido, assinatura, chave pública/errada, tabela binária e serverlist golden |

**Atualização 2026-12-21 (`V`):** 71 `.rs` em `src/` (5636 linhas; `api/` com 7 arquivos e 771 linhas), 23 `.rs` de teste (3760 linhas), 171 testes verdes no launcher (77 lib/`src/`, 11 unidade, 52 contrato, 31 integração; 0 `#[ignore]`) + 66 da UI; `adaptador/processo/` dividido em `mod.rs` (228), `apoio.rs` (216) e `testes.rs` (183), e classificação de build/hash em `dominio/build_wyd.rs` (68); todos ≤300.

### 2.1 O que cada área cobre

| Área | Módulo / arquivos | Estado após `L6` |
|---|---|---|
| manifesto e schema | `modelo/manifesto.rs` (55) + `dominio/verificacao/{mod,erro,manifesto,medicao,tests}.rs` (5 arquivos, 421 linhas) | modelo e regra separados; `manifest.rs` é fachada; módulos ≤300 desde a `L6` |
| canonização RFC 8785 | `dominio/canonizacao.rs` (262) | domínio puro; `canon.rs` é fachada |
| assinatura Ed25519 | `dominio/assinatura/{mod,chaves,verificacao,tests}.rs` (4 arquivos, 324 linhas) | domínio puro; `signature.rs` é fachada; módulos ≤300 desde a `L6` |
| verificação e integridade | `dominio/integridade.rs` (88) + `dominio/verificacao/`; `verify.rs` (19) + `aplicacao/verificar_manifesto.rs` (25) | regra pura; caso de uso e fachada leem pela porta `Arquivo` |
| patch por arquivo | `modelo/patch.rs` (15) + `dominio/integridade.rs`; `aplicacao/aplicar_atualizacao.rs` (210) + `patch.rs` (42) | caso de uso sobre `Fonte`/`Arquivo`; fachada injeta `ArquivoLocal` e reexporta `FonteDeDiretorio` |
| fonte HTTP | `porta/fonte_http.rs` (15) + `adaptador/http/fonte.rs` (184) + `http.rs` (6) | porta e adaptador `reqwest` separados; `http.rs` é fachada |
| serverlist/sn.bin | `modelo/canal.rs` (45) + `dominio/lista_servidores.rs` (88) + `adaptador/formato/serverlist/{mod,bin,erro,sn}.rs` (307) + `serverlist.rs` (14) | modelo, regra e codec separados; `serverlist.rs` é fachada |
| Config.bin | `modelo/configuracao/{mod,erro,jogo,modos,tests}.rs` (5 arquivos, 696 linhas) + `adaptador/formato/configuracao/{mod,cabecalho,posicoes,trailer}.rs` (92) + `aplicacao/preparar_configuracao.rs` (103) + `config_jogo.rs` (143) | modelo/validação puros; codec por seção no adaptador; caso de uso pela porta `Arquivo`; fachada preservada; módulos ≤300 desde a `L6` |
| abrir cliente | `aplicacao/abrir_jogo.rs` (153) + `porta/processo.rs` (13) + `adaptador/processo/mod.rs` (60) + `jogo.rs` (137) | caso de uso sobre `Arquivo`/`Processo`; adaptador local no adaptador |
| API da janela | `api/{mod,erro,estado,tela,configuracao,jogo,atualizacao}.rs` (7 arquivos, 736 linhas) | fronteira fina sobre aplicação/portas/adaptadores; `Api::com_portas` para dublês, `ErroApi`, `Progresso` e `PlanoAtualizacao` tipados; UI importa só `wyd_launcher::api` |
| WYT | `adaptador/formato/wyt.rs` (193) + `wyt.rs` (9) | codec no adaptador; `wyt.rs` é fachada |
| CLI do assinador | `bin/wyd-manifest-sign.rs` (179) | CLI fina |
| portas | `porta/{fonte_http,arquivo,processo,relogio}.rs` | contratos de saída sem driver; `relogio` pronto para medir sem `sleep` |
| adaptadores de arquivo/relógio | `adaptador/arquivo/{mod,fonte_diretorio}.rs` (92) + `adaptador/relogio/mod.rs` (15) | `ArquivoLocal` e `FonteDeDiretorio` sobre `std::fs`; `RelogioLocal` sobre `std::time` |

A `L1` (2026-12-15) fixou os testes primeiro: vetor RFC 8785, fixture de assinatura e recusas, SHA-256 fixo, patch com dublê de `Fonte` (falha da fonte, tamanho divergente, rollback de arquivo novo e anterior), encoder do `serverlist` igual ao golden e recusas de grupo/canal/slot/nome/limite, e vetor de 30/32 bytes do `Config.bin` com recusas de tamanho e faixa. A `L2` (2026-12-15) criou `modelo/` e `dominio/` puros, manteve os módulos de topo como fachadas para preservar a API pública e acrescentou `tests/contrato/modelo_dominio.rs` (3 testes: varredura de pureza e regras de verificação/integridade/canais com dublês em memória). A `L3` (2026-12-15) criou `porta/` (`Fonte`, `Arquivo`, `Processo`, `Relogio`), `aplicacao/` (`verificar_manifesto`, `aplicar_atualizacao`, `preparar_configuracao`, `abrir_jogo`) e `adaptador/arquivo/` (`ArquivoLocal`); as fachadas de topo injetam os adaptadores locais e preservam a API pública. `tests/contrato/aplicacao.rs` (9 testes) varre `modelo/`, `dominio/` e `aplicacao/` contra I/O, rede, processo e ambiente e prova os quatro casos de uso com dublês em memória; na revisão da `L3` (2026-12-16), `ArquivoMemoria` e `ProcessoFalso` passaram a ser compartilhados com `interface.rs`, `salvar` propaga erro de leitura e os testes cobrem falha de leitura, `ler_ou_padrao`, nome aparado/`a..b` e `iniciar`. A `L4` (2026-12-15) moveu `FonteHttp` para `adaptador/http/fonte.rs`, `FonteDeDiretorio` para `adaptador/arquivo/fonte_diretorio.rs`, `ProcessoLocal` para `adaptador/processo/mod.rs`, criou `RelogioLocal` em `adaptador/relogio/mod.rs` e dividiu os codecs em `adaptador/formato/{serverlist,configuracao,wyt}`; `http.rs`, `patch.rs`, `jogo.rs`, `serverlist.rs`, `config_jogo.rs` e `wyt.rs` seguem como fachadas. `tests/contrato/adaptadores.rs` (3 testes) prova que os adaptadores implementam as portas, que os drivers ficam em `src/adaptador/` e que o relógio é substituível por dublê, sem transporte de confiança nem ambiente; na revisão da `L4` (2026-12-16), `adaptador::formato` ficou privado ao crate, os codecs reutilizam constantes e a decodificação de célula, `ArquivoLocal` e `FonteDeDiretorio` ganharam prova de comportamento e `build_sn` cobre `previous`. O hash continua no domínio puro, sem porta de hash; não há adaptador de ambiente (só o bin do assinador lê suas variáveis, §7); a divisão dos arquivos acima do teto ficou para a `L6` (concluída).

A `L5` (2026-12-15) criou `src/api/` como camada de entrada fina: `Api` compõe os casos de uso das portas com adaptadores locais (`Api::local_com_chaves_publicas` recebe o texto de `WYD_MANIFEST_PUBLIC_KEY`, então parsing e `TrustStore` ficam no núcleo) e aceita dublês por `Api::com_portas(Arquivo, Processo, FabricaFonte, chaves)`. Os métodos `estado`, `manifesto`, `integridade`, `salvar`, `jogar`, `jogar_com_observador`, `preparar_atualizacao` e `aplicar_atualizacao` devolvem `ErroApi` tipado; `Progresso` e `PlanoAtualizacao` são tipados e o progresso da fonte falsa é entregue ao chamador. A UI passou a importar apenas `wyd_launcher::api`, mantendo DTOs, serialização, log e formatação das mensagens; `EntradaConfig` e `ManifestoLocal` passaram a vir da API. `tests/contrato/interface.rs` (6 testes) usa `ArquivoMemoria`, `ProcessoFalso` e `FabricaFonte`/`Fonte` falsas para provar assinatura válida/inválida, estado/configuração, abertura com erros tipados (plano, integridade divergente, elevação 740 e abertura), atualização com progresso tipado e recusa de patch, e varre os fontes da UI proibindo `TrustStore`, `verify`, `patch::aplicar`, `FonteHttp` e módulos antigos. As guardas de pureza foram estendidas para proibir `crate::adaptador`/`adaptador::` e `crate::api`/`api::` em `modelo`/`dominio`/`aplicacao`. A árvore fechou com 57 `.rs` em `src/` (4820 linhas), 21 `.rs` de teste, 155 testes verdes no launcher e 21 na UI; `api/estado.rs` (240) e `api/tela.rs` (103) ficaram abaixo de 300 linhas, sem criar novo arquivo acima do teto. Na revisão da `L5` (2026-12-16), a UI passou a observar a conferência de integridade uma única vez por `Api::jogar_com_observador` e a usar `PlanoAtualizacao::assinatura_ausente` no aviso de `.sig` ausente, sem repetir leitura de manifesto; `JogoAberto` foi reexportado e os testes cobrem observador único, `.sig` ausente e UTF-8 inválido; `api/` soma 736 linhas e a árvore 4905 linhas.

A `L6` (2026-12-15) fechou a guarda e a documentação: a varredura de `modelo/`, `dominio/` e `aplicacao/` contra `crate::adaptador`/`crate::api` e variantes fica nas guardas de pureza de `modelo_dominio.rs`/`aplicacao.rs`; `tests/qualidade/importacao.rs` (3 testes) prova em árvore sintética que a guarda de importação reprova pelo nome, varre `wyd-launcher-ui/src/` garantindo que só `wyd_launcher::api` é importado e reprova pelo nome qualquer arquivo de `src/` acima de 300 linhas (com árvore sintética de 300/301 linhas). Os três arquivos acima do teto foram divididos em módulos com reexports preservados: `modelo/configuracao/{mod,erro,jogo,modos,tests}.rs` (696 linhas), `dominio/verificacao/{mod,erro,manifesto,medicao,tests}.rs` (421) e `dominio/assinatura/{mod,chaves,verificacao,tests}.rs` (324); nenhum arquivo de `src/` passa de 300 (maior `dominio/canonizacao.rs`, 262). A árvore fechou com 68 `.rs` em `src/` (4905 linhas), 22 `.rs` de teste e 158 testes verdes no launcher (67 lib, 11 unidade, 52 contrato, 28 integração) + 21 na UI naquele marco; `cargo doc --no-deps`, `make doc-build` e `git diff --check` verdes. A `U1` da UI (2026-12-16) acrescentou `lib.rs`, `estado.rs`, `erro.rs`, `comandos/{mod,configurar}.rs` e `tests/{estado,comando}.rs`: 33 testes verdes na UI no Linux e guarda de importação ajustada para aceitar o crate irmão `wyd_launcher_ui`. A `U2` da UI (2026-12-16) extraiu o `EstadoDaTela` explícito (`Carregando`/`Pronta`, `concluir`, `recarregar`, `trocar_pasta` e `TransicaoInvalida`), integrou-o ao estado gerenciado do `main.rs` e centralizou em `erro.rs` códigos, textos e registros de `ErroApi` (sem `match` de erro no `main.rs`): 43 testes verdes na UI no Linux (21 inline + 13 estado + 9 comando). A `U3` da UI (2026-12-16) dividiu os cinco comandos em `src/comandos/{verificar,atualizar,configurar,escolher_pasta,abrir_jogo}.rs`, extraiu a borda Tauri (`adaptador/tauri.rs`) e caminhos/log (`adaptador/caminho.rs`), moveu os 21 testes inline para `tests/comando.rs` e deixou `main.rs` com 65 linhas; `tests/contrato/interface.rs` passou a varrer todos os fontes da UI e a guarda de IO direto nos comandos foi adicionada: 51 testes verdes na UI no Linux (13 estado + 38 comando, sem inline), 13 `.rs` em `src/` com 873 linhas e nenhum arquivo acima de 300 (maior `estado.rs`, 253). A `U4` da UI (2026-12-16) separou a página em `web/index.html` (111 linhas), `web/estilo.css` (136) e `web/tela.js` (231), 478 linhas no total, sem estilo/script/evento inline; o HTML ganhou rótulos `for`, link para pular, `:focus-visible`, regiões `status`/`aria-live`, `aria-busy`, `aria-valuetext`, `prefers-reduced-motion` e nenhuma credencial, com 4 testes novos de página (55 testes verdes na UI no Linux: 13 estado + 42 comando).

### 2.2 Pontos de integração (`V`, 2026-12-14)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `ui` → `launcher` | `crates/wyd-launcher-ui/src/lib.rs`, `src/comandos/*.rs` e `src/adaptador/*.rs` importam só `wyd_launcher::api` | ligado; a API fina encapsula confiança, integridade, configuração, download/aplicação e abertura; `tests/contrato/interface.rs` varre todos os fontes da UI e `tests/qualidade/importacao.rs` varre toda a UI contra módulos internos |
| `launcher` → HTTP | `src/adaptador/http/fonte.rs` usa `reqwest::blocking`; `url_permitida` aceita `https` e `http` só em loopback | download do patch |
| `launcher` → servidor | nenhum socket CPSock em `src/`; `serverlist` grava binário e `jogo` abre o `WYD.exe` | fora do fio |
| `launcher` → portal (termo) | nenhum `TERMS_VERSION`, `/termos` ou código de aceite em `src/` | **não ligado**; o contrato é a spec G-19 |

**O que a doc dizia e o código não mostra.** A G-19 fixa que o aceite lê o texto e a versão do
portal. O crate não tem nenhuma linha de aceite, e o portal ainda não publica os arquivos da §2 da
G-19. Por isso o aceite é `P`: a entrega depende de o portal publicar o texto antes de a UI mostrar.

## 3. Regras de organização (`P`)

| Regra | Forma no `wyd-launcher` |
|---|---|
| segurança não é adaptador | canonização, assinatura e verificação ficam no domínio |
| uma responsabilidade por arquivo | manifesto não baixa HTTP; patch não abre processo |
| porta antes do driver | HTTP, filesystem, processo e relógio são traits |
| nenhum atalho de confiança | falha de assinatura encerra; não existe modo “ignorar” em produção |
| patch atômico | baixar, verificar hash e trocar arquivo; nunca executar parcial |
| teto de 300 linhas | `config_jogo`, `serverlist`, `manifest` e `signature` são os primeiros alvos |
| nomes em português | `Manifesto`, `Assinatura`, `Patch`, `ListaDeServidores`, `ConfiguracaoJogo` |
| erro seguro | erro de assinatura, hash e schema tem variante própria e log sem segredo |
| determinismo | mesma entrada canônica gera a mesma assinatura/verificação |

### 3.1 Teto de arquivo e exceção declarada

Não há exceção ao teto de 300 linhas nesta proposta. A `L6` (2026-12-15) eliminou as três
dívidas — `modelo/configuracao/` (maior arquivo 255), `dominio/verificacao/` (maior 143) e
`dominio/assinatura/` (maior 123) — e a API ficou dividida em arquivos de até 240 linhas
(`api/estado.rs`). Nenhum arquivo de `src/` passa de 300; a guarda `tests/qualidade/importacao.rs`
reprova pelo nome o módulo que passar. O alvo de leitura é **150 linhas** (`Q18` = A): passar de
150 não reprova arquivo; reprova só o teto de 300, pela guarda da `L6`.

## 4. Árvore-alvo (`P`)

```text
crates/wyd-launcher/src/
├── lib.rs                     reexports
├── erro.rs                    erro de manifesto, assinatura, patch e IO
├── modelo/                    dados sem IO
│   ├── manifesto.rs
│   ├── canal.rs
│   ├── patch.rs
│   └── configuracao/         (+erro, jogo, modos, tests)
├── dominio/                   regra pura
│   ├── canonizacao.rs
│   ├── assinatura/           (+chaves, verificacao, tests)
│   ├── verificacao/          (+erro, manifesto, medicao, tests)
│   ├── integridade.rs
│   └── lista_servidores.rs
├── aplicacao/                 casos de uso
│   ├── verificar_manifesto.rs
│   ├── aplicar_atualizacao.rs
│   ├── preparar_configuracao.rs
│   └── abrir_jogo.rs
├── porta/                     contratos
│   ├── fonte_http.rs
│   ├── arquivo.rs
│   ├── processo.rs
│   └── relogio.rs
├── api/                       fronteira fina da janela
│   ├── mod.rs
│   ├── erro.rs
│   ├── estado.rs
│   ├── tela.rs
│   ├── configuracao.rs
│   ├── jogo.rs
│   └── atualizacao.rs
├── adaptador/
│   ├── http/                  reqwest bloqueante
│   ├── arquivo/               filesystem local e atômico
│   ├── processo/              Windows e caminho do cliente
│   ├── relogio/               relógio local
│   └── formato/               binário `serverlist`, `sn.bin`, `Config.bin`, `WYT`
└── bin/
    └── wyd-manifest-sign.rs   CLI fina do assinador
```

`config_jogo` vira uma pasta `adaptador/formato/configuracao/` com um arquivo por seção do
`Config.bin`; não é um único `match` de 913 linhas. O mesmo vale para `serverlist`.

| Camada | Responsabilidade | Limite |
|---|---|---|
| `modelo` | manifesto, canal, patch e configuração | não lê rede nem arquivo |
| `dominio` | canonização, assinatura, verificação e integridade | não usa `reqwest`, fs ou processo |
| `aplicacao` | verificar, atualizar, configurar e abrir | não abre socket nem executa processo |
| `porta` | fonte HTTP, arquivo, processo e relógio | não expõe driver ou chave privada |
| `api` | fronteira fina da UI: compõe casos de uso e portas, com erro e progresso tipados | não reimplementa regra; a UI não vê `TrustStore`, `verify` nem `patch::aplicar` |
| `adaptador` | HTTP, filesystem, processo e formato binário | não decide confiança |
| `bin` | CLI do assinador | não reimplementa regra |

### 4.1 Mapa de migração (`P`)

Uma linha por módulo de hoje. “Origem” é o que existe (`V`, §2); “destino” é arquivo da árvore de §4.

| Origem (hoje) | Destino | O que muda |
|---|---|---|
| `lib.rs` | `lib.rs` | reexports |
| `manifest.rs` | `modelo/manifesto.rs` + `dominio/verificacao/` | **feito na `L2`/`L6`**; `manifest.rs` vira fachada |
| `canon.rs` | `dominio/canonizacao.rs` | **feito na `L2`**; `canon.rs` vira fachada |
| `signature.rs` | `dominio/assinatura/` | **feito na `L2`/`L6`**; `signature.rs` vira fachada |
| `verify.rs` | `dominio/verificacao/` + `dominio/integridade.rs` + `aplicacao/verificar_manifesto.rs` | **feito na `L2`/`L3`/`L6`**: regra no domínio, caso de uso na aplicação; fachada injeta `ArquivoLocal` |
| `patch.rs` | `modelo/patch.rs` + `dominio/integridade.rs` + `aplicacao/aplicar_atualizacao.rs` + `adaptador/arquivo/` | **feito na `L3`/`L4`**: caso de uso sobre `Fonte`/`Arquivo`; `FonteDeDiretorio` em `adaptador/arquivo/fonte_diretorio.rs`; fachada e reexports preservados |
| `http.rs` | `porta/fonte_http.rs` + `adaptador/http/fonte.rs` | **feito na `L3`/`L4`**: `Fonte` na porta, `FonteHttp` no adaptador; `http.rs` é fachada |
| `serverlist.rs` | `modelo/canal.rs` + `dominio/lista_servidores.rs` + `adaptador/formato/serverlist/` | **feito na `L2`/`L4`**: modelo/regra no núcleo, codec em `adaptador/formato/serverlist/{mod,bin,erro,sn}.rs`; `serverlist.rs` é fachada |
| `config_jogo.rs` | `modelo/configuracao/` + `aplicacao/preparar_configuracao.rs` + `adaptador/formato/configuracao/` | **feito na `L2`/`L3`/`L4`/`L6`**: modelo puro, I/O pela porta `Arquivo`, codec em `adaptador/formato/configuracao/{mod,cabecalho,posicoes,trailer}.rs`; `config_jogo.rs` é fachada |
| `jogo.rs` | `aplicacao/abrir_jogo.rs` + `porta/processo.rs` + `adaptador/processo/mod.rs` | **feito na `L3`/`L4`**: caso de uso e porta; `ProcessoLocal` em `adaptador/processo/mod.rs`; `jogo.rs` é fachada |
| `wyt.rs` | `adaptador/formato/wyt.rs` | **feito na `L4`**: formato no adaptador; `wyt.rs` é fachada |
| `bin/wyd-manifest-sign.rs` | `bin/wyd-manifest-sign.rs` | CLI fina do assinador |
| UI (`crates/wyd-launcher-ui/src/main.rs`) | `api/{mod,erro,estado,tela,configuracao,jogo,atualizacao}.rs` | **feito na `L5`**: a UI importa só `wyd_launcher::api`; `Api::com_portas` aceita dublês e `Api::local_com_chaves_publicas` mantém a chave embutida |

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `L0` verdade — **feito (2026-12-15)** | mapear manifesto, schema, campos de `Config.bin`, `serverlist` e patch; listar fixtures e origem | matriz campo → arquivo → teste → fixture em `componentes.md`; 12 `.rs` em `src/`, fixture binária de `Config.bin` marcada `H`; a suíte evoluiu de 123 para 134 testes na `L1` |
| `L1` testes primeiro — **feito (2026-12-15)** | fixar vetores de canonização, assinatura, hash, patch, serverlist e config; testar recusa e rollback | `cargo test -p wyd-launcher` verde (134 testes: 67 lib, 11 unidade, 28 contrato, 28 integração; 12 `.rs` em `src/`, 17 arquivos de teste, 0 `#[ignore]`); encoder do `serverlist` igual ao golden byte a byte; `Config.bin` 30/32 B e recusas; SHA-256 vazio/`abc`; patch com dublê de `Fonte` (fonte, tamanho e rollback de arquivo novo + anterior); recusa de grupo/canal/slot/nome e limite de 63 B no `serverlist` |
| `L2` modelo e domínio — **feito (2026-12-15)** | extrair modelo e regras puras; mover canonização e verificação para domínio; sem `reqwest`/fs | `modelo/{manifesto,canal,patch,configuracao}.rs` e `dominio/{canonizacao,assinatura,verificacao,integridade,lista_servidores}.rs` criados; módulos de topo viram fachadas (API pública preservada); 22 `.rs` em `src/` (3716 linhas), 18 `.rs` de teste, 137 testes verdes (67 lib, 11 unidade, 31 contrato, 28 integração), 0 `#[ignore]`; `tests/contrato/modelo_dominio.rs` (3) varre `src/modelo`/`src/dominio` sem fs/rede/processo/ambiente e prova regras puras com bytes e grade em memória |
| `L3` portas e aplicação — **feito (2026-12-15)** | criar fonte HTTP, arquivo, processo e relógio; mover casos de uso | `porta/{fonte_http,arquivo,processo,relogio}.rs`, `aplicacao/{verificar_manifesto,aplicar_atualizacao,preparar_configuracao,abrir_jogo}.rs` e `adaptador/arquivo/mod.rs` criados; fachadas mantêm a API pública; 35 `.rs` em `src/` (3952 linhas), 19 `.rs` de teste, 146 testes verdes (67 lib, 11 unidade, 40 contrato, 28 integração), 0 `#[ignore]`; `tests/contrato/aplicacao.rs` (9) varre `modelo`/`dominio`/`aplicacao` sem fs/rede/processo/ambiente e prova os casos de uso com dublês de `Arquivo`, `Fonte` e `Processo` |
| `L4` adaptadores — **feito (2026-12-15)** | mover HTTP, filesystem, processo, relógio e formatos; aplicar troca atômica e rollback | `adaptador/{http,arquivo,processo,relogio,formato}` completos (`FonteHttp`, `ArquivoLocal`, `FonteDeDiretorio`, `ProcessoLocal`, `RelogioLocal`, codecs `serverlist`/`sn.bin`/`Config.bin`/`WYT`); fachadas e API pública preservadas; 50 `.rs` em `src/` (4104 linhas), 20 `.rs` de teste, 149 testes verdes (67 lib, 11 unidade, 43 contrato, 28 integração), 0 `#[ignore]`; `tests/contrato/adaptadores.rs` (3) prova portas, substituição do relógio por dublê e ausência de confiança/ambiente nos adaptadores; integração local verde e rollback sem arquivo parcial |
| `L5` UI boundary — **feito (2026-12-15)** | expor API fina para `wyd-launcher-ui`; erro e progresso tipados | `src/api/{mod,erro,estado,tela,configuracao,jogo,atualizacao}.rs` (7 arquivos, 736 linhas) com `Api::{local_com_chaves_publicas,com_portas,estado,manifesto,integridade,salvar,jogar,jogar_com_observador,preparar_atualizacao,aplicar_atualizacao}`, `ErroApi`, `Progresso` e `PlanoAtualizacao`; a UI importa só `wyd_launcher::api` e não usa `TrustStore`, `verify` nem `patch::aplicar`; 57 `.rs` em `src/` (4820 linhas), 21 `.rs` de teste, 155 testes verdes (67 lib, 11 unidade, 49 contrato, 28 integração) + 21 da UI, 0 `#[ignore]`; `tests/contrato/interface.rs` (6) prova assinatura, dublês, erros/progresso tipados e varredura dos fontes da UI (na L5, `main.rs`); guardas de pureza proíbem `adaptador`/`api` em `modelo`/`dominio`/`aplicacao`; nenhum arquivo da API acima de 300 (maior `api/estado.rs`, 240) |
| `L6` guarda e documentação — **feito (2026-12-15)** | teste de importação; guarda de 300 linhas que reprova por nome o módulo acima do teto; atualizar métricas, plano de testes e specs de manifesto/patch | `tests/qualidade/importacao.rs` (3 testes: prova da guarda de importação em árvore sintética, UI só `wyd_launcher::api` e teto de 300 por nome provado em árvore sintética); `modelo/configuracao/`, `dominio/verificacao/` e `dominio/assinatura/` divididos em 14 módulos ≤300 (maior `dominio/canonizacao.rs`, 262); 68 `.rs` em `src/` (4905 linhas), 22 `.rs` de teste, 158 testes verdes (67 lib, 11 unidade, 52 contrato, 28 integração) + 21 da UI naquele marco, 0 `#[ignore]`; `cargo doc --no-deps` e `cargo test -p wyd-launcher` verdes; nenhum módulo acima de 300 |

Nenhuma fase enfraquece a verificação. Um modo de desenvolvimento, se existir, precisa de feature
explícita, log e teste que prove que não entra no build de release.

### 5.1 Documentação que acompanha o código

A mudança de código e a página dona saem no mesmo PR. Documento desatualizado reprova a entrega; a
fase só fecha com o dono do número refletindo o crate.

| Documento | O que registra | Quando atualizar |
|---|---|---|
| [`métricas`](metricas.md) | módulos, linhas e testes medidos | toda fase que mover ou dividir arquivo |
| [`plano de testes`](plano-de-testes.md) | níveis, alvos e piso de cobertura | toda fase que criar alvo, teste ou meta |
| [`componentes`](../../../../wyd-docs/docs/sistemas/wyd-launcher/arquitetura/componentes.md) | fronteira e mapa de módulos | toda fase que mudar camada ou nome público |
| [`manifesto e patch`](../specs/manifesto-e-patch.md) | schema, assinatura e patch | toda mudança de campo ou verificação |
| [`lista de canais`](../specs/lista-de-canais.md) | formato de `serverlist.bin`/`sn.bin` | toda mudança de formato ou canal |
| [`lacunas`](../../lacunas.md) | `LLCH-*` e decisões abertas | toda decisão fechada |

## 6. Testes e cobertura

| Nível | Onde | O que prova |
|---|---|---|
| unidade | domínio | canonização, assinatura, hash e regra de seleção |
| contrato | `tests/contrato/` | schema, manifesto, assinatura, `Config.bin`, serverlist golden (encoder e decoder), guarda de pureza `modelo`/`dominio`/`aplicacao` (sem `adaptador`/`api`), guarda de importação entre camadas e teto de 300 linhas reprovando por nome, casos de uso com dublês de porta, adaptadores implementando as portas e fronteira da API fina da UI com dublês, erro/progresso tipados e varredura dos fontes da UI |
| integração | `tests/integracao/` | patch (inclui dublê de `Fonte`), atualização, assinador e serverlist |
| recusa | contrato e integração | chave errada, hash errado, schema inválido, arquivo truncado, fonte/tamanho e grupo/canal/slot/nome inválidos |
| rollback | integração | falha no meio do patch restaura o arquivo anterior e remove o arquivo novo (`tests/integracao/patch_duble.rs`) |
| UI | `wyd-launcher-ui` | comando fino chama `wyd_launcher::api`; não verifica assinatura nem aplica patch; guarda em `tests/contrato/interface.rs` |
| e2e (não se aplica) | — | não há servidor no caminho; a prova é integração local com fixture assinada e o smoke Windows da UI |

Metas de cobertura: **85% de linha** e **85% de ramo** no `wyd-launcher`, com `cargo llvm-cov -p
wyd-launcher`; **100% dos caminhos de assinatura, hash e patch** com teste de recusa; **100% dos
formatos binários** com vetor dourado. Nenhum teste depende de internet real. O piso aplicado no CI,
o recorte e o que fica fora da conta estão em
[`medicao-de-cobertura-dos-oito.md`](../../../medicao-de-cobertura-dos-oito.md) §2 e §3.

## 7. Variáveis de ambiente e contratos

**Variáveis de ambiente:** nenhuma no crate. URL do manifesto, diretório do cliente, canal e
política de atualização entram por configuração/CLI; o launcher não lê `.env` nem `std::env`. Se um
ambiente de desenvolvimento precisar de override, a chave pertence ao processo que a lê e a linha no
`.env.example` é do `wyd-ops`, com `Uso`, `Formato` e `Onde`.

- Nenhum token ou chave privada é versionado; fixtures usam chave de teste pública.
- A assinatura usa chave pública embutida conforme spec; troca de chave é decisão de release.
- O launcher não grava senha de jogador; `Config.bin` recebe só o necessário para abrir o cliente.
- `reqwest` bloqueante fica no adaptador; domínio não conhece HTTP.
- A `L4` não cria adaptador nem porta de ambiente; só o bin CLI do assinador lê suas variáveis, como acima.
- A `L5` não cria adaptador nem porta de ambiente: a UI continua passando `option_env!("WYD_MANIFEST_PUBLIC_KEY")` para `Api::local_com_chaves_publicas`, e o parsing/`TrustStore` ficam no núcleo.

## 8. Riscos e decisões abertas (`H`/`P`)

| Risco/decisão | Efeito | Mitigação |
|---|---|---|
| mover verificação para adaptador | bypass de segurança | domínio puro com teste de recusa |
| patch não atômico | cliente corrompido após queda | arquivo temporário + troca + rollback |
| `Config.bin` sem mapa de campo | bytes errados no cliente | fixture e teste por seção |
| confiar em HTTP sem assinatura | atualização maliciosa | assinatura obrigatória; hash por arquivo |
| UI reimplementar regra | duas verdades | API fina e teste de fronteira |

Decisões do dono: as 17 perguntas foram respondidas em 2026-12-14 — o registro está em
[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1; nenhuma decisão segue aberta
nesta página. O que trava é dependência: o texto do termo depende do portal (G-19) e o download real
depende de um servidor de patch.

## 9. Alinhamento com o jogo

- Lista de canais e `serverlist.bin`: `lista-de-canais.md`.
- Manifesto, patch e hash: `manifesto-e-patch.md`.
- Configuração do cliente: campos de `Config.bin` provados por fixture.
- O launcher não decide classe, item, mapa ou quest; só prepara o cliente para entrar no canal.
- O canal escolhido precisa corresponder ao servidor real e à lista publicada.
- O launcher não modela classes, raças (não há raça jogável), skills, quests, itens, economia,
  progressão, mapas, NPCs nem mobs. Ele só configura canal e cliente; essas regras são do servidor.

**Herança dos três pilotos:** camadas e fronteira (§3/§4), mapa de migração (§4.1) e citação de GAP
por seção e item (`Q13` = A) são exigência deste plano. A auditoria de organização de `wyd-db`,
`wyd-admin` e `wyd-portal` é referência de leitura, não cópia.

**GAPs do inventário aplicáveis (`GAP_INVENTORY`, lido em 2026-12-14):** o `GAP_INVENTORY` cobre DB/admin/portal, não este crate. Valem
como dívida transversal: `wyd-portal`, “Próximos passos medidos” item 3 (cobertura de 85% e testes
de integração pendentes); `wyd-admin`, “Gaps / pendências” 5; `wyd-portal`, “Gaps / pendências” 5;
e `wyd-db`, “Gaps / pendências” 10 (teto de 300 linhas). O launcher já tem cobertura no CI; o plano
preserva essa prova e exige vetor de segurança para cada caminho novo.

## 10. Definição de pronto e o que não entra

Pronto quando: manifesto e assinatura são domínio, patch é atômico, formatos binários têm vetor,
UI chama API fina e nenhum arquivo de segurança passa de 300 linhas sem divisão.

Não entra: login CPSock, regra de jogo, servidor de patch novo, painel web ou alteração de
protocolo.
