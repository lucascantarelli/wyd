# Plano do `wyd-launcher-ui`: camadas e testes da janela

> Pergunta: "como a janela Tauri fica fina, separa comando, estado e página sem reimplementar a regra do `wyd-launcher`, e como testar o que não depende de WebView no Linux?"
> Público: desenvolvimento, arquitetura, QA e design do launcher
> Dono: equipe do `wyd-launcher`
> Base: [plano do `wyd-launcher`](reorganizacao-em-camadas.md); [plano de testes do launcher](plano-de-testes.md); [lista de canais](../specs/lista-de-canais.md); [manifesto e patch](../specs/manifesto-e-patch.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md)
> Revisado em: 2026-12-16

**Estado:** aceito (2026-12-15). A fase `U0` foi executada em 2026-12-15 (matriz comando → núcleo → estado → teste em `wyd-docs/docs/sistemas/wyd-launcher/arquitetura/componentes.md`); a fase `L5` do núcleo entregou a API fina em `src/api/` no mesmo dia e a UI já importa só `wyd_launcher::api`; a fase `L6` do núcleo fechou a guarda de importação/teto e a divisão dos módulos em 2026-12-15 (158 testes no launcher). A fase `U1` foi executada em 2026-12-16: alvo sem WebView com `tests/estado.rs` e `tests/comando.rs`, `src/lib.rs`, `src/estado.rs`, `src/erro.rs` e `src/comandos/configurar.rs` como superfície inicial testável. A fase `U2` foi executada em 2026-12-16: `EstadoDaTela` explícito (`Carregando`/`Pronta` com `concluir`, `recarregar` e `trocar_pasta`), `TransicaoInvalida` e centralização dos códigos/textos/registros de `ErroApi` em `erro.rs`. A fase `U3` foi executada em 2026-12-16: os cinco comandos foram divididos em `src/comandos/{verificar,atualizar,configurar,escolher_pasta,abrir_jogo}.rs`, a borda Tauri em `src/adaptador/tauri.rs` e os caminhos/log em `src/adaptador/caminho.rs`; `main.rs` caiu para 65 linhas (só composição) e a UI tem 13 `.rs` em `src/` (873 linhas) e 55 testes verdes no Linux (13 de estado + 42 de comando, sem testes inline nos fontes). A fase `U4` foi executada em 2026-12-16: a página passou a ter `web/index.html` (111 linhas), `web/estilo.css` (136) e `web/tela.js` (231), 3 arquivos e 478 linhas, com rótulos associados, foco visível, link para pular, regiões de status, movimento reduzido e nenhuma credencial; a revisão visual local em Chromium e a árvore de acessibilidade foram verificadas. A fase `U6` foi executada em 2026-12-16: `tests/qualidade/guardas.rs` (3 testes) prova a fronteira de importação da UI (`wyd_launcher::api`, Tauri só em `adaptador/tauri.rs` e borda importada só por `main.rs`), a borda única de `#[tauri::command]` e o teto de 300 linhas reprovando pelo nome em árvore sintética 300/301; a UI tem 13 `.rs` em `src/` (883 linhas, maior `estado.rs` 253), 3 arquivos de teste (1832 linhas) e 66 testes verdes no Linux (13 estado + 50 comando + 3 guardas; 8 novos em 2026-12-19). A `U5` (smoke Windows/WebView) foi pulada por depender de Windows/MSVC/WebView2 indisponível neste ambiente; a limitação de CI Linux está registrada na §6 e a fila segue para o próximo item não bloqueado (`C4` do `wyd-core`).

**Início do planejamento (2026-12-14).** As 17 perguntas de aceite foram respondidas
([`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.2). Este plano foi aceito em
2026-12-15, junto com o plano do `wyd-launcher`; a fase `U0` foi executada no mesmo dia.

A marcação foi por sistema (opção A da §9.1 do checklist): a linha deste sistema está marcada como aceita desde 2026-12-15.

| Decisão | Como fica neste plano |
|---|---|
| `Q2` camadas | confirmadas como escritas na §3 e na §4 |
| `Q3` fases | `U0`–`U6` e o critério de saída da §5 valem |
| `Q4` matriz | matriz reduzida: a prova é esta página, com a revisão §2 |
| `Q8` D4 | entrada nova na matriz, sem WebView, com piso de 70% na fase `U0` |
| `Q11` teto | 300 linhas com guarda; o `main.rs` caiu para 65 linhas na `U3` (era 1.137 na aceitação, 1053 antes da `U1`, 931 antes da `U2` e 938 antes da `U3`) |
| `Q13` GAP | citação por seção e item, lida em 2026-12-14 |
| `Q16` UI | a janela segue no `wyd-launcher`, sem sistema novo |
| `Q17` verificação | aceite documental; a validação de documento é `make doc-build` (Zensical `--strict`) na fase `U0` e no primeiro PR |

**Estado do planejamento (`V`, 2026-12-14)**

| Estado | O que |
|---|---|
| Decidido | as 17 perguntas de aceite, as fases `U0`–`U6`, as telas jogar e configuração e o smoke Windows versionado |
| Em aberto | nenhuma decisão de dono nesta página |
| Depende de | o texto do termo do portal (G-19), ainda não publicado (§2.2); a API fina da fase `L5` do núcleo foi entregue em 2026-12-15 (`src/api/`) |

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | árvore-alvo, fases, critérios de saída | esta página |
| `H` | comportamento visual e de WebView ainda não medido | §8, com o ID da lacuna |
| `V` | arquivo, tamanho e testes existentes | comando, caminho e data na §2 |
| sem marca | contrato de janela e de comando | páginas citadas em `Base:` |

## 1. Escopo e limites

`wyd-launcher-ui` é a janela Tauri v2 do iniciador. **Esta UI pertence ao sistema
`wyd-launcher`; não é um sistema separado.** Ela desenha página estática, recebe escolha de canal e
chama comandos finos do `wyd-launcher` para configurar, verificar, atualizar e abrir o cliente.

Fronteiras preservadas:

- Toda regra de manifesto, assinatura, patch, serverlist e `Config.bin` mora em `wyd-launcher`.
- A UI não baixa patch nem verifica hash.
- A UI não guarda senha, token ou chave privada.
- O crate só builda no Windows com WebView2/MSVC; o resto do workspace não depende dela.

## 2. O que existe (`V`, 2026-12-14)

Comandos na raiz:

```bash
wc -l crates/wyd-launcher-ui/src/main.rs
find crates/wyd-launcher-ui -maxdepth 2 -type f | sort
find crates/wyd-launcher-ui/tests -type f
```

| Fato | Medição |
|---|---|
| arquivos de lógica | 13 arquivos `.rs` em `src/` (883 linhas): `main.rs` (65; era 1.137 na aceitação, 1053 antes da `U1`, 931 antes da `U2` e 938 antes da `U3`), `lib.rs` (22), `estado.rs` (253), `erro.rs` (81), `comandos/{mod,verificar,atualizar,configurar,escolher_pasta,abrir_jogo}.rs` (10 + 95 + 64 + 38 + 29 + 62 = 298) e `adaptador/{mod,caminho,tauri}.rs` (4 + 59 + 101 = 164); a `U3` retirou todos os comandos, caminhos e log do `main.rs` |
| página | 3 arquivos em `web/`: `index.html` (111 linhas), `estilo.css` (136) e `tela.js` (231), 478 linhas no total; HTML liga o CSS e o JS externos, sem `<style>` nem script inline |
| configuração | `tauri.conf.json`, `build.rs`, `capabilities/default.json` |
| ícone | `icons/icon.png` e `icons/icon.ico` |
| testes próprios | 66 `#[test]`: 13 em `tests/estado.rs`, 50 em `tests/comando.rs` e 3 em `tests/qualidade/guardas.rs`; nenhum teste inline em `src/`, 3 arquivos de teste com 1832 linhas (`estado.rs` 319, `comando.rs` 1321, `guardas.rs` 192; `U1`–`U6`, 2026-12-16; 8 novos em 2026-12-19) |
| dependências | `wyd-launcher`, `serde`, `tauri`, `tauri-plugin-dialog` |
| teste de dev | `serde_json` para recusar campo extra |

`main.rs` tem 65 linhas e só monta o estado, registra os cinco comandos e trata `--check`; a `U3`
dividiu os corpos em um arquivo por comando (`comandos/verificar.rs`, `atualizar.rs`, `configurar.rs`,
`escolher_pasta.rs` e `abrir_jogo.rs`), a borda Tauri em `adaptador/tauri.rs` e os caminhos/log em
`adaptador/caminho.rs`. A `L5` retirou do `main.rs` a verificação de assinatura e a aplicação de patch;
a `U1` criou a superfície testável, a `U2` trouxe `EstadoDaTela` e `erro.rs` explícitos e a `U3` fechou
a divisão dos comandos, sem nenhum arquivo de `src/` acima de 300 linhas.

Não existe pasta `planejamento-0.1.0/wyd-launcher-ui/`; esta página é o plano da janela dentro do
sistema `wyd-launcher` (decisão `Q16`), e o caminho citado nas referências não é usado.

### 2.2 Pontos de integração (`V`, 2026-12-14)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `ui` → `launcher` | `src/lib.rs`, `src/comandos/*.rs` e `src/adaptador/{caminho,tauri}.rs` importam só `wyd_launcher::api` | ligado; a API fina (`L5`) encapsula confiança, integridade, configuração, download/aplicação e abertura; contrato em `tests/contrato/interface.rs` (varre todos os fontes da UI) e guarda de importação em `tests/qualidade/importacao.rs` |
| `ui` → testes | `crates/wyd-launcher-ui` tem `tests/estado.rs` e `tests/comando.rs`; `Cargo.toml` usa `serde_json` só em `dev-dependencies` | 66 testes (13 de estado + 50 de comando + 3 guardas, sem inline nos fontes) rodam sem WebView no Linux; `tests/qualidade/guardas.rs` (`U6`) prova a fronteira de importação da UI, a borda Tauri única e o teto de 300 por nome, e a guarda de importação do núcleo (`tests/qualidade/importacao.rs`) aceita `wyd_launcher_ui` (crate irmão) e proíbe `wyd_launcher::*` fora de `api` (`U1`–`U6`) |
| `ui` → termo | nenhum `termo`, `aceite` ou `consent` em `src/` | **não ligado**; o aceite é da spec G-19 |
| build | crate só no Windows (WebView2/MSVC) e fora do `default-members` da raiz | CI Linux não compila a janela |

**O que a doc confirma no código.** As telas acordadas em 2026-12-14 são jogar e configuração; a
página estática vive em `web/{index.html,estilo.css,tela.js}` desde a `U4`, separando estrutura,
estilo e comportamento. Desde a `L5` a UI não verifica assinatura nem aplica patch — a varredura de
`tests/contrato/interface.rs` e a guarda de importação de `tests/qualidade/importacao.rs` proíbem
esses caminhos e módulos antigos. A `U1` (2026-12-16) criou o alvo dedicado sem WebView
(`tests/estado.rs` e `tests/comando.rs`) e a superfície mínima testável; a `U2` (2026-12-16) extraiu o
`EstadoDaTela` explícito e centralizou em `erro.rs` códigos, textos e registros de `ErroApi`; a `U3`
(2026-12-16) dividiu os cinco comandos em `comandos/*.rs`, separou a borda Tauri e os caminhos/log em
`adaptador/` e deixou `main.rs` com 65 linhas de composição; a `U4` (2026-12-16) separou HTML, CSS e
JS e tratou acessibilidade com testes de página reais. Não há comando nem IO direto no `main.rs`; a `U6` fechou a guarda de importação/teto e a documentação final (`tests/qualidade/guardas.rs`, 3 testes), e resta o smoke Windows/WebView (`U5`), bloqueado por Windows/MSVC/WebView2 e pulado nesta fila.

## 3. Regras de organização (`P`)

| Regra | Forma na UI |
|---|---|
| UI é adaptador | comando traduz entrada da tela em chamada do núcleo; não decide regra |
| uma responsabilidade por arquivo | comando não desenha; estado não abre processo |
| estado explícito | `EstadoDaTela` com variantes e transições testáveis |
| erro apresentável | erro do núcleo vira mensagem curta, com código estável e sem detalhe sensível |
| sem lógica duplicada | nenhuma verificação de assinatura, hash ou patch em `main.rs` |
| teto de 300 linhas | `main.rs` vira composição; cada comando em arquivo próprio |
| nomes em português | `ComandoVerificar`, `EstadoDaTela`, `MensagemDeErro` |
| acessibilidade | foco, rótulo, contraste e teclado na página estática |
| sem segredo | nada de senha, token ou chave em log, HTML ou storage |

### 3.1 Teto de arquivo e exceção declarada

Não há exceção ao teto de 300 linhas nesta proposta. A `U3` eliminou a dívida: o `main.rs` caiu de
938 para 65 linhas e nenhum arquivo de `src/` passa de 300 (maior é `estado.rs`, com 253); a página
estática e a configuração Tauri não contam como módulo de lógica. O alvo de leitura é **150 linhas** (`Q18` = A): passar de 150 não reprova arquivo; reprova só
o teto de 300, pela guarda da fase `U6` (`tests/qualidade/guardas.rs`, `nenhum_modulo_de_src_passa_de_300_linhas`, provada em árvore sintética 300/301 e reprovando pelo nome do módulo).

## 4. Árvore-alvo (`P`)

```text
crates/wyd-launcher-ui/
├── src/
│   ├── main.rs                composição Tauri e registro de comandos
│   ├── lib.rs                 superfície testável sem WebView (U1)
│   ├── estado.rs              estado da tela, DTOs e transições (U2)
│   ├── erro.rs                erro do núcleo → mensagem curta e logs (U2)
│   ├── comandos/
│   │   ├── mod.rs
│   │   ├── verificar.rs       comando estado + log de integridade + --check
│   │   ├── atualizar.rs       comando atualizar
│   │   ├── configurar.rs      comando salvar
│   │   ├── escolher_pasta.rs  comando escolher_pasta
│   │   └── abrir_jogo.rs      comando jogar
│   └── adaptador/
│       ├── mod.rs
│       ├── tauri.rs           janela, diálogo e evento
│       └── caminho.rs         caminho do cliente e do log local
├── web/
│   ├── index.html
│   ├── estilo.css
│   └── tela.js
├── capabilities/
├── tauri.conf.json
└── tests/
    ├── estado.rs              transições de EstadoDaTela e DTOs sem WebView
    └── comando.rs             parsing, página, recusa, erro e corpos dos comandos sem abrir janela
```

`main.rs` só registra comandos e monta o estado. O comando chama `wyd-launcher`; se precisar de
regra, a regra vai para o núcleo e ganha teste lá.

| Camada | Responsabilidade | Limite |
|---|---|---|
| `main.rs` | composição Tauri e registro | não contém regra de domínio |
| `estado` | estado da tela e transição | não abre arquivo ou processo |
| `comandos` | traduzir entrada e chamar o núcleo | não verifica assinatura nem aplica patch |
| `adaptador/tauri` | janela, diálogo e evento | não decide confiança |
| `web` | apresentação e acessibilidade | não guarda segredo nem regra |
| `tests` | estado e parsing sem WebView | não substitui smoke Windows |

### 4.1 Mapa de migração (`P`)

Uma linha por arquivo de hoje. “Origem” é o que existe (`V`, §2); “destino” é arquivo da árvore de §4.

| Origem (hoje) | Destino | O que muda |
|---|---|---|
| `src/main.rs` (65; era 1.137 na aceitação, 1053 antes da `U1`, 931 antes da `U2` e 938 antes da `U3`) | `src/main.rs` + `lib.rs` + `estado.rs` + `erro.rs` + `comandos/*.rs` + `adaptador/{tauri,caminho}.rs` | composição fina; um comando por arquivo; `U3` extraiu os cinco comandos e os adaptadores |
| `web/index.html` (433 linhas antes da `U4`) | `web/{index.html,estilo.css,tela.js}` | separado na `U4` (2026-12-16): 111 + 136 + 231 = 478 linhas; estrutura, estilo e comportamento |
| `capabilities/default.json`, `tauri.conf.json`, `build.rs` | mesmos caminhos | configuração da janela; não muda na divisão |
| `icons/*` | mesmos caminhos | assets do binário |

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `U0` verdade — **feito (2026-12-15)** | mapear comandos, telas, estados, erros e chamadas ao núcleo; listar o que não tem teste | matriz comando → núcleo → estado → teste em `componentes.md`: 5 comandos (`estado`, `salvar`, `atualizar`, `jogar`, `escolher_pasta`), CLI `--check`, página estática, 21 testes inline e lacunas `H` de WebView |
| `U1` testes primeiro — **feito (2026-12-16)** | testar estado e parsing sem WebView; testar mensagem de erro e recusa de campo extra | `cargo test -p wyd-launcher-ui` verde no Linux com 33 testes (21 inline, 5 em `tests/estado.rs`, 7 em `tests/comando.rs`); criou `lib.rs`/`estado.rs`/`erro.rs`/`comandos/configurar.rs` como superfície testável; Windows/WebView fica em `U5` |
| `U2` estado e erro — **feito (2026-12-16)** | extrair `estado.rs` e `erro.rs`; remover `match` de erro espalhado | `EstadoDaTela` explícito (`Carregando`/`Pronta`, `concluir`, `recarregar`, `trocar_pasta` + `TransicaoInvalida`), integrado ao `main.rs`; códigos, textos e registros de `ErroApi` centralizados em `erro.rs` (sem `match` de erro no `main.rs`); 43 testes verdes na UI no Linux (21 inline + 13 estado + 9 comando) |
| `U3` comandos — **feito (2026-12-16)** | dividir `main.rs` em um comando por arquivo; cada um chama o núcleo e devolve resultado tipado | cinco comandos em `src/comandos/{verificar,atualizar,configurar,escolher_pasta,abrir_jogo}.rs`, borda Tauri em `src/adaptador/tauri.rs` e caminhos/log em `src/adaptador/caminho.rs`; `main.rs` com 65 linhas; guarda de IO direto nos módulos de comando; 51 testes verdes na UI no Linux (13 estado + 38 comando, sem inline) |
| `U4` página — **feito (2026-12-16)** | separar HTML, CSS e JS; adicionar rótulo, foco e teclado; nenhuma credencial no HTML | `web/{index.html,estilo.css,tela.js}` (111 + 136 + 231 = 478 linhas), sem `<style>`, `style=` nem evento/script inline; rótulos `for`, link para pular, `:focus-visible`, `aria-live`, `aria-busy`, `aria-valuetext` e `prefers-reduced-motion`; 4 testes novos de página em `tests/comando.rs` (total 55 na UI: 13 estado + 42 comando); revisão visual local em Chromium via servidor estático e árvore de acessibilidade sem erros; sem WebView Windows (fica em `U5`) |
| `U5` integração Windows | abrir janela em Windows real; verificar, atualizar, configurar e abrir jogo | **bloqueado (2026-12-16), pulado nesta fila:** falta Windows com MSVC/WebView2; o smoke manual não foi executado e continua pendente em máquina Windows |
| `U6` guarda e documentação — **feito (2026-12-16)** | teste de importação; guarda de 300 linhas que reprova por nome o módulo acima do teto; atualizar plano de testes e spec de canal; registrar limitação de CI | `tests/qualidade/guardas.rs` (3 testes: importação/borda Tauri, teto 300 com árvore sintética 300/301 reprovando pelo nome e borda única de `#[tauri::command]`); 13 `.rs` em `src/` (873 linhas, maior 253), nenhum ≥300; 58 testes UI (13+42+3) e `cargo check -p wyd-launcher-ui` verde no Linux; documentação sincera com a limitação de CI Linux sem WebView/Windows registrada na §6 |

### 5.1 Documentação que acompanha o código

A mudança de código e a página dona saem no mesmo PR. Documento desatualizado reprova a entrega; a
fase só fecha com o dono do número refletindo a janela.

| Documento | O que registra | Quando atualizar |
|---|---|---|
| [`métricas`](metricas.md) | arquivos, linhas e testes do launcher | toda fase que mover ou dividir arquivo |
| [`plano de testes`](plano-de-testes.md) | níveis, alvos e smoke | toda fase que criar teste ou meta |
| [`componentes`](../../../../wyd-docs/docs/sistemas/wyd-launcher/arquitetura/componentes.md) | fronteira do núcleo e da janela | toda fase que mudar comando ou tela |
| [`plano do launcher`](reorganizacao-em-camadas.md) | API fina que a UI consome | toda mudança de comando público |
| [`lista de canais`](../specs/lista-de-canais.md) | canal exibido e gravado | toda mudança de tela de canal |
| [`lacunas`](../../lacunas.md) | decisões de tela e smoke Windows | toda decisão fechada |

## 6. Testes e cobertura

| Nível | Onde | O que prova |
|---|---|---|
| unidade | `tests/estado.rs` | transições válidas e inválidas de `EstadoDaTela` sem Tauri + DTOs (13 testes: `Carregando`/`Pronta`, `concluir`, `recarregar`, `trocar_pasta`, mensagens de `TransicaoInvalida`, estado válido/inválido, integridade, serialização e fluxo real com `Config.bin`) |
| contrato | `tests/comando.rs` | parsing (campo obrigatório/extra/erro), página separada em HTML/CSS/JS e acessibilidade, argumentos, códigos/registros de `MensagemDeErro`, corpus de manifesto/estado e `--check` (inclui os casos movidos de `main.rs` e os novos de `estado`/`escolher_pasta`/`salvar`/`jogar`/`atualizar`/caminho e `U4`) |
| integração | `tests/comando.rs` + núcleo | os cinco corpos de comando chamam o núcleo e recusam entrada inválida sem gravar arquivo; `tests/comando.rs` tem 50 testes no total, incluindo a guarda de que `src/comandos/*.rs` não usa IO direto nem Tauri |
| guarda | `tests/qualidade/guardas.rs` | importação da UI (`wyd_launcher::api` e borda Tauri em `adaptador/tauri.rs`), borda única de `#[tauri::command]` e teto de 300 linhas reprovando pelo nome do módulo (árvore sintética 300/301) |
| núcleo | testes do `wyd-launcher` | assinatura, hash, patch e serverlist |
| smoke manual | Windows | janela, diálogo, progresso e abertura do cliente |
| acessibilidade | página | `tests/comando.rs` verifica HTML/CSS/JS separados, ids usados pelo JS, rótulos, foco visível, regiões de status, movimento reduzido e ausência de credencial; revisão visual/árvore de acessibilidade em Chromium local (`U4`, 2026-12-16); teclado usa controles nativos e link para pular |
| e2e (não se aplica) | — | sem WebView no CI Linux; a janela é provada pelo smoke Windows |

Não prometer E2E de WebView no CI Linux. O que roda em Linux são estado, parsing e contrato do
núcleo. O smoke de janela é Windows e precisa de registro com versão e data.

**Medido em 2026-12-19 (`cargo test -p wyd-launcher-ui`):** 66 testes verdes no Linux (13 em
`tests/estado.rs`, 50 em `tests/comando.rs`, 3 em `tests/qualidade/guardas.rs`; nenhum teste inline em `src/`). Eram 58 em 2026-12-16 (13 estado + 42 comando + 3 guardas); os 8 testes novos cobrem `adaptador/caminho.rs`, `comandos/atualizar.rs` e `comandos/abrir_jogo.rs` com processo falso e dublês em memória.
Todas as transições de `EstadoDaTela` têm caso válido e caso de recusa coberto; os cinco corpos de
comando têm teste real sem WebView; a guarda de contrato varre todos os fontes da UI; os 4 testes
novos da `U4` cobrem a página extraída e sua acessibilidade além da existência dos arquivos; a `U6`
fechou a importação, a borda Tauri e o teto de 300 por nome, com prova sintética.

**Limitação de CI (registrada na `U6`):** o CI Linux não compila o binário Tauri/WebView2 com
MSVC; `cargo test -p wyd-launcher-ui` e `cargo check -p wyd-launcher-ui` foram executados no Linux
nesta entrega, mas não provam janela, diálogo, WebView nem empacotamento Windows. O smoke Windows /
WebView (`U5`) foi pulado por bloqueio de ambiente e precisa ser registrado em máquina Windows antes
da release da janela. A cobertura da UI foi remedida localmente em 2026-12-19 (`V`), após os 8 testes novos: o recorte sem WebView (estado, comandos e erro) ficou em 93,96% de linha (280/298; 94,59% funções; 90,88% regiões), acima da meta de 70%, e o `src/` inteiro em 75,47% (320/424; `main.rs` e `adaptador/tauri.rs` sem cobertura por dependerem da janela); sem esses dois, incluindo `adaptador/caminho.rs`, 94,40% (320/339). `adaptador/caminho.rs` subiu de 47,37% (18/38) para 97,37% (37/38) de linha, `comandos/atualizar.rs` de 50,00% (20/40) para 75,00% (30/40) e `comandos/abrir_jogo.rs` de 68,18% (15/22) para 100,00% (30/30) com `jogar_em_com` e processo falso. O próximo item da UI
é `U5` (bloqueado por Windows/MSVC/WebView2) e não há item não bloqueado no launcher. O próximo item
executável da fila global é a `N3` do `wyd-net`, desbloqueada pela medição `LNET-01` de 2026-12-17
(a `S3` do `wyd-sim` fechou em 2026-12-17); `LLCH-04` depende de Windows/NSIS
e `Q-LC-1/2/4`/`G-19` dependem de captura, aceite de byte/rota de canais e texto do portal.

Metas de cobertura: **70% de linha** para estado, comandos e tratamento de erro sem WebView, com
`cargo llvm-cov -p wyd-launcher-ui`; **100% das transições de estado** e **100% dos comandos** com
caso válido e caso de recusa; **1 smoke Windows** por release da janela. A página estática tem
checklist manual de foco, rótulo, teclado e contraste; não entra na meta de linha. Decidido em
2026-12-14: as telas da primeira versão são **jogar e configuração**, e o smoke Windows fica em
**arquivo versionado**. O piso aplicado no
CI, o recorte e o que fica fora da conta estão em
[`medicao-de-cobertura-dos-oito.md`](../../../medicao-de-cobertura-dos-oito.md) §2 e §3. Decidido em
2026-12-14 (`Q8` = A): a UI ganha entrada própria na matriz, com o recorte de estado, comando e erro
(sem WebView) e piso de 70%, na fase `U0`.

## 7. Variáveis de ambiente e contratos

**Variáveis de ambiente:** nenhuma. A UI não lê `.env` nem `std::env`; caminho, canal e URL vêm do
núcleo/configuração. Não há variável de WebView, token ou chave. Se uma necessidade de build
aparecer, a chave pertence ao `wyd-launcher` e a linha no `.env.example` é do `wyd-ops`, com `Uso`,
`Formato` e `Onde`, não escondida no HTML.

- Nenhum token ou senha é armazenado na página ou no estado.
- Comando Tauri não aceita caminho arbitrário sem validação do núcleo.
- A janela só chama a API pública do `wyd-launcher`; não importa módulo interno.

## 8. Riscos e decisões abertas (`H`/`P`)

| Risco/decisão | Efeito | Mitigação |
|---|---|---|
| regra voltar para `main.rs` | duas verdades | teste de importação e revisão |
| WebView sem teste no CI | regressão visual | testes de estado/comando/guardas no Linux + smoke manual Windows; `U5` bloqueado por Windows (2026-12-16), limitação de CI registrada na §6 |
| caminho arbitrário no comando | leitura/escrita indevida | validar no núcleo e limitar ao diretório do cliente |
| erro técnico na tela | confusão e vazamento | mensagem curta e log sem segredo |
| página sem acessibilidade | jogador não consegue operar | `U4` (2026-12-16): rótulos, foco visível, regiões de status, link para pular, movimento reduzido e testes de página; smoke Windows em `U5` |

Decisões do dono: as 17 perguntas foram respondidas em 2026-12-14 — o registro está em
[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1; nenhuma decisão segue aberta
nesta página. O que trava é dependência: a API fina do núcleo (`L5`) foi entregue em 2026-12-15;
resta o texto do termo no portal (G-19).

## 9. Alinhamento com o jogo

- A tela lista canais publicados e chama o núcleo para gravar `serverlist.bin`.
- A tela configura o cliente (`Config.bin`) com o canal escolhido, sem inventar campo.
- A tela mostra progresso de patch e erro de assinatura, sem permitir ignorar a verificação.
- A tela abre o `WYD.exe` pelo núcleo; não fala CPSock nem autentica jogador.
- Nenhuma regra de classe, raça (não há raça jogável), skill, quest, item, economia, progressão,
  mapa, NPC ou mob fica na UI. A janela só mostra estado e chama o núcleo.

**Herança dos três pilotos:** camadas e fronteira (§3/§4), mapa de migração (§4.1) e citação de GAP
por seção e item (`Q13` = A) são exigência deste plano. A auditoria de organização de `wyd-db`,
`wyd-admin` e `wyd-portal` é referência de leitura, não cópia.

**GAPs do inventário aplicáveis (`GAP_INVENTORY`, lido em 2026-12-14):** o `GAP_INVENTORY` cobre DB/admin/portal, não este crate. Valem
como dívida transversal: `wyd-portal`, “Próximos passos medidos” item 3 (cobertura de 85% e testes
de integração pendentes); `wyd-admin`, “Gaps / pendências” 5; `wyd-portal`, “Gaps / pendências” 5;
e `wyd-db`, “Gaps / pendências” 10 (teto de 300 linhas). O limite de WebView no CI Linux não é GAP
do inventário; ele é declarado como risco e coberto por smoke Windows.

## 10. Definição de pronto e o que não entra

Pronto quando: `main.rs` é composição, estado e comandos têm teste, a página não tem regra nem
segredo, o núcleo é a única fonte de verificação e o smoke Windows está registrado.

Não entra: reimplementar manifesto, patch, assinatura, login, combate ou portal; criar E2E de
WebView no Linux; mudar o protocolo do cliente.
