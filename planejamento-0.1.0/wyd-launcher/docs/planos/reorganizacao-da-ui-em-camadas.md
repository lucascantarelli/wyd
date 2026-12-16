# Plano do `wyd-launcher-ui`: camadas e testes da janela

> Pergunta: "como a janela Tauri fica fina, separa comando, estado e página sem reimplementar a regra do `wyd-launcher`, e como testar o que não depende de WebView no Linux?"
> Público: desenvolvimento, arquitetura, QA e design do launcher
> Dono: equipe do `wyd-launcher`
> Base: [plano do `wyd-launcher`](reorganizacao-em-camadas.md); [plano de testes do launcher](plano-de-testes.md); [lista de canais](../specs/lista-de-canais.md); [manifesto e patch](../specs/manifesto-e-patch.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md)
> Revisado em: 2026-12-16

**Estado:** aceito (2026-12-15). A fase `U0` foi executada em 2026-12-15 (matriz comando → núcleo → estado → teste em `wyd-docs/docs/sistemas/wyd-launcher/arquitetura/componentes.md`); a fase `L5` do núcleo entregou a API fina em `src/api/` no mesmo dia e a UI já importa só `wyd_launcher::api`; a fase `L6` do núcleo fechou a guarda de importação/teto e a divisão dos módulos em 2026-12-15 (158 testes no launcher; próximo item é `U1`); `U1`–`U6` seguem pendentes.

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
| `Q11` teto | 300 linhas com guarda; o `main.rs` de 1053 linhas (era 1.137 na aceitação) vira dívida em `U3` |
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
| arquivo de lógica | `src/main.rs`, com 1053 linhas (era 1.137; a `L5` retirou a verificação de assinatura e a aplicação de patch) |
| página | `web/index.html` estática |
| configuração | `tauri.conf.json`, `build.rs`, `capabilities/default.json` |
| ícone | `icons/icon.png` e `icons/icon.ico` |
| testes próprios | 21 `#[test]` inline em `src/main.rs`; nenhum diretório `tests/` (`U0`) |
| dependências | `wyd-launcher`, `serde`, `tauri`, `tauri-plugin-dialog` |
| teste de dev | `serde_json` para recusar campo extra |

`main.rs` ainda concentra estado da janela, comandos, tratamento de erro, caminho de arquivo,
progresso e abertura do jogo (1053 linhas); a `L5` removeu dele a verificação de assinatura e a
aplicação de patch, que passaram para `wyd_launcher::api`. Esse é o arquivo que o plano divide.

Não existe pasta `planejamento-0.1.0/wyd-launcher-ui/`; esta página é o plano da janela dentro do
sistema `wyd-launcher` (decisão `Q16`), e o caminho citado nas referências não é usado.

### 2.2 Pontos de integração (`V`, 2026-12-14)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `ui` → `launcher` | `src/main.rs:36` importa só `wyd_launcher::api::{...}` | ligado; a API fina (`L5`) encapsula confiança, integridade, configuração, download/aplicação e abertura; contrato em `tests/contrato/interface.rs` e guarda de importação em `tests/contrato/importacao.rs` |
| `ui` → testes | `crates/wyd-launcher-ui` não tem `tests/`; `Cargo.toml` usa `serde_json` só em `dev-dependencies` | 21 testes inline; a fronteira de importação é varrida pelo contrato do núcleo (`tests/contrato/interface.rs`), mas ainda falta o alvo sem WebView (`U1`) |
| `ui` → termo | nenhum `termo`, `aceite` ou `consent` em `src/` | **não ligado**; o aceite é da spec G-19 |
| build | crate só no Windows (WebView2/MSVC) e fora do `default-members` da raiz | CI Linux não compila a janela |

**O que a doc dizia e o código não mostra.** As telas acordadas em 2026-12-14 são jogar e
configuração; `main.rs` já tem 21 testes inline de estado, formulário, integridade e abertura e,
desde a `L5`, não verifica assinatura nem aplica patch — a varredura de `tests/contrato/interface.rs`
e a guarda de importação de `tests/contrato/importacao.rs` proíbem esses caminhos e módulos antigos. Ainda assim, `main.rs` concentra estado, comandos e UI e não
tem `tests/`, `EstadoDaTela` nem smoke Windows. A fase `U1` cria o alvo dedicado de testes sem WebView.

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

Não há exceção ao teto de 300 linhas nesta proposta. O `main.rs` de 1053 linhas (era 1.137) está
acima do teto e é a dívida que a fase `U3` elimina; a página estática e a configuração Tauri não
contam como módulo de lógica. O alvo de leitura é **150 linhas** (`Q18` = A): passar de 150 não reprova arquivo; reprova só
o teto de 300, pela guarda da fase `U6`.

## 4. Árvore-alvo (`P`)

```text
crates/wyd-launcher-ui/
├── src/
│   ├── main.rs                composição Tauri e registro de comandos
│   ├── estado.rs              estado da tela e transições
│   ├── erro.rs                erro do núcleo → mensagem curta
│   ├── comandos/
│   │   ├── verificar.rs
│   │   ├── atualizar.rs
│   │   ├── configurar.rs
│   │   ├── listar_canais.rs
│   │   └── abrir_jogo.rs
│   └── adaptador/
│       ├── tauri.rs           janela, diálogo e evento
│       └── caminho.rs         caminho do cliente e do arquivo local
├── web/
│   ├── index.html
│   ├── estilo.css
│   └── tela.js
├── capabilities/
├── tauri.conf.json
└── tests/
    ├── estado.rs              transições sem WebView
    └── comando.rs             parsing e recusa sem abrir janela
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
| `src/main.rs` (1053; era 1.137) | `src/main.rs` + `estado.rs` + `erro.rs` + `comandos/*.rs` + `adaptador/{tauri,caminho}.rs` | composição fina; um comando por arquivo |
| `web/index.html` | `web/{index.html,estilo.css,tela.js}` | separa estrutura, estilo e comportamento |
| `capabilities/default.json`, `tauri.conf.json`, `build.rs` | mesmos caminhos | configuração da janela; não muda na divisão |
| `icons/*` | mesmos caminhos | assets do binário |

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `U0` verdade — **feito (2026-12-15)** | mapear comandos, telas, estados, erros e chamadas ao núcleo; listar o que não tem teste | matriz comando → núcleo → estado → teste em `componentes.md`: 5 comandos (`estado`, `salvar`, `atualizar`, `jogar`, `escolher_pasta`), CLI `--check`, página estática, 21 testes inline e lacunas `H` de WebView |
| `U1` testes primeiro | testar estado e parsing sem WebView; testar mensagem de erro e recusa de campo extra | `cargo test -p wyd-launcher-ui` verde no Windows; no Linux, teste condicional |
| `U2` estado e erro | extrair `estado.rs` e `erro.rs`; remover `match` de erro espalhado | transições cobertas; nenhuma regra de negócio no erro |
| `U3` comandos | dividir `main.rs` em um comando por arquivo; cada um chama o núcleo e devolve resultado tipado | `main.rs` abaixo de 300 linhas; comando sem IO direto |
| `U4` página | separar HTML, CSS e JS; adicionar rótulo, foco e teclado; nenhuma credencial no HTML | revisão visual e teste de acessibilidade manual |
| `U5` integração Windows | abrir janela em Windows real; verificar, atualizar, configurar e abrir jogo | smoke manual registrado; erro de assinatura aparece sem fechar |
| `U6` guarda e documentação | teste de importação; guarda de 300 linhas que reprova por nome o módulo acima do teto; atualizar plano de testes e spec de canal; registrar limitação de CI | `cargo check -p wyd-launcher-ui` no Windows; nenhum módulo acima de 300; documentação sincera |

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
| unidade | `tests/estado.rs` | transição válida e inválida sem Tauri |
| contrato | `tests/comando.rs` | campo obrigatório, campo extra e erro de entrada |
| integração | `tests/comando.rs` + núcleo | comando chama o núcleo e recusa campo inválido |
| núcleo | testes do `wyd-launcher` | assinatura, hash, patch e serverlist |
| smoke manual | Windows | janela, diálogo, progresso e abertura do cliente |
| acessibilidade | página | rótulo, foco, teclado e contraste |
| e2e (não se aplica) | — | sem WebView no CI Linux; a janela é provada pelo smoke Windows |

Não prometer E2E de WebView no CI Linux. O que roda em Linux são estado, parsing e contrato do
núcleo. O smoke de janela é Windows e precisa de registro com versão e data.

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
| WebView sem teste no CI | regressão visual | smoke manual Windows + testes de estado |
| caminho arbitrário no comando | leitura/escrita indevida | validar no núcleo e limitar ao diretório do cliente |
| erro técnico na tela | confusão e vazamento | mensagem curta e log sem segredo |
| página sem acessibilidade | jogador não consegue operar | checklist de foco/rótulo/teclado |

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
