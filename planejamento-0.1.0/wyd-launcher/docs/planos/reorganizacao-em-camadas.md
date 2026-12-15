# Plano do `wyd-launcher`: camadas, testes e integridade

> Pergunta: "como o `wyd-launcher` separa manifesto, canonização, assinatura, patch, serverlist e abertura do cliente sem afrouxar a verificação, e como cada regra fica provada por vetor e por integração?"
> Público: desenvolvimento, arquitetura, segurança e QA do `wyd-launcher`
> Dono: equipe do `wyd-launcher`
> Base: [plano de testes](plano-de-testes.md); [métricas](metricas.md); [lista de canais](../specs/lista-de-canais.md); [manifesto e patch](../specs/manifesto-e-patch.md); [reorganização do `wyd-server`](../../../wyd-server/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-15). A fase `L0` foi executada em 2026-12-15 (matriz campo → arquivo → teste → fixture em `wyd-docs/docs/sistemas/wyd-launcher/arquitetura/componentes.md`); `L1`–`L6` seguem pendentes.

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
| `Q11` teto | 300 linhas com guarda; os 4 arquivos acima hoje viram dívida em `L2`–`L4` |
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

## 2. O que existe (`V`, 2026-12-14)

Comandos na raiz:

```bash
find crates/wyd-launcher/src -name '*.rs' -exec wc -l {} +
find crates/wyd-launcher/tests -type f
```

| Fato | Medição |
|---|---|
| arquivos em `src/` | 12 arquivos `.rs`, incluindo o assinador |
| maior arquivo | `config_jogo.rs`, com 913 linhas |
| outros acima de 300 | `serverlist.rs` (391), `manifest.rs` (350), `signature.rs` (303) |
| dependências | `ed25519-dalek`, `reqwest` (blocking), `serde`, `serde_json`, `sha2`, `thiserror` |
| testes | contrato, integração, unidade e fixtures de assinatura, serverlist, patch e schema |
| fixtures | manifesto válido, assinatura, chave pública/errada, tabela binária e serverlist golden |

### 2.1 O que cada área cobre

| Área | Módulo | Estado de partida |
|---|---|---|
| manifesto e schema | `manifest` | implementado e acima de 300 |
| canonização RFC 8785 | `canon` | implementado, com teste |
| assinatura Ed25519 | `signature` | implementado e acima de 300 |
| verificação | `verify` | implementado |
| patch por arquivo | `patch` | implementado |
| fonte HTTP | `http` | implementado |
| serverlist/sn.bin | `serverlist` | implementado e acima de 300 |
| Config.bin | `config_jogo` | implementado e acima de 300 |
| abrir cliente | `jogo` | implementado |
| WYT | `wyt` | implementado |
| CLI do assinador | `bin/wyd-manifest-sign` | implementado |

### 2.2 Pontos de integração (`V`, 2026-12-14)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `ui` → `launcher` | `crates/wyd-launcher-ui/src/main.rs:35` importa `config_jogo, http, jogo, manifest, patch, signature, verify` | ligado; a UI não reimplementa regra |
| `launcher` → HTTP | `src/http.rs:19` usa `reqwest::blocking`; `url_permitida` aceita `https` e `http` só em loopback | download do patch |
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

Não há exceção ao teto de 300 linhas nesta proposta. Os quatro arquivos acima do teto hoje
(`config_jogo` 913, `serverlist` 391, `manifest` 350 e `signature` 303) são dívida a dividir nas fases
`L2`–`L4`; nenhum deles ganha dispensa. O alvo de leitura é **150 linhas** (`Q18` = A): passar de 150 não
reprova arquivo; reprova só o teto de 300, pela guarda da fase `L6`.

## 4. Árvore-alvo (`P`)

```text
crates/wyd-launcher/src/
├── lib.rs                     reexports
├── erro.rs                    erro de manifesto, assinatura, patch e IO
├── modelo/                    dados sem IO
│   ├── manifesto.rs
│   ├── canal.rs
│   ├── patch.rs
│   └── configuracao.rs
├── dominio/                   regra pura
│   ├── canonizacao.rs
│   ├── assinatura.rs
│   ├── verificacao.rs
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
├── adaptador/
│   ├── http/                  reqwest bloqueante
│   ├── arquivo/               filesystem local e atômico
│   ├── processo/              Windows e caminho do cliente
│   └── formato/               binário `serverlist`, `sn.bin`, `Config.bin`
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
| `adaptador` | HTTP, filesystem, processo e formato binário | não decide confiança |
| `bin` | CLI do assinador | não reimplementa regra |

### 4.1 Mapa de migração (`P`)

Uma linha por módulo de hoje. “Origem” é o que existe (`V`, §2); “destino” é arquivo da árvore de §4.

| Origem (hoje) | Destino | O que muda |
|---|---|---|
| `lib.rs` | `lib.rs` | reexports |
| `manifest.rs` (350) | `modelo/manifesto.rs` + `dominio/verificacao.rs` | modelo de dados e regra separados |
| `canon.rs` | `dominio/canonizacao.rs` | canonização é domínio puro |
| `signature.rs` (303) | `dominio/assinatura.rs` | assinatura no domínio |
| `verify.rs` | `dominio/verificacao.rs` | verificação no domínio |
| `patch.rs` (275) | `dominio/integridade.rs` + `aplicacao/aplicar_atualizacao.rs` | hash puro e caso de uso |
| `http.rs` | `porta/fonte_http.rs` + `adaptador/http/fonte.rs` | porta antes do driver |
| `serverlist.rs` (391) | `dominio/lista_servidores.rs` + `adaptador/formato/serverlist/` | regra e formato binário separados |
| `config_jogo.rs` (913) | `modelo/configuracao.rs` + `adaptador/formato/configuracao/` | uma seção do `Config.bin` por arquivo |
| `jogo.rs` | `aplicacao/abrir_jogo.rs` + `porta/processo.rs` + `adaptador/processo/windows.rs` | abrir é caso de uso |
| `wyt.rs` | `adaptador/formato/wyt.rs` | formato, não regra |
| `bin/wyd-manifest-sign.rs` | `bin/wyd-manifest-sign.rs` | CLI fina do assinador |

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `L0` verdade — **feito (2026-12-15)** | mapear manifesto, schema, campos de `Config.bin`, `serverlist` e patch; listar fixtures e origem | matriz campo → arquivo → teste → fixture em `componentes.md`; 12 `.rs` em `src/`, 123 testes, fixture binária de `Config.bin` marcada `H` |
| `L1` testes primeiro | fixar vetores de canonização, assinatura, hash, patch, serverlist e config; testar recusa e rollback | `cargo test -p wyd-launcher` verde |
| `L2` modelo e domínio | extrair modelo e regras puras; mover canonização e verificação para domínio; sem `reqwest`/fs | domínio puro; nenhum acesso a rede/arquivo |
| `L3` portas e aplicação | criar fonte HTTP, arquivo, processo e relógio; mover casos de uso | teste com dublê; nenhuma regra no adaptador |
| `L4` adaptadores | mover HTTP, filesystem, processo e formatos; aplicar troca atômica e rollback | integração local verde; arquivo parcial não fica visível |
| `L5` UI boundary | expor API fina para `wyd-launcher-ui`; erro e progresso tipados | UI não verifica assinatura nem aplica patch |
| `L6` guarda e documentação | teste de importação; guarda de 300 linhas que reprova por nome o módulo acima do teto; atualizar métricas, plano de testes e specs de manifesto/patch | `cargo doc --no-deps` e `cargo test -p wyd-launcher` verdes; nenhum módulo acima de 300 |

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
| contrato | `tests/contrato/` | schema, manifesto, serverlist golden e assinatura |
| integração | `tests/integracao/` | patch, atualização, assinador e serverlist |
| recusa | contrato | chave errada, hash errado, schema inválido e arquivo truncado |
| rollback | integração | falha no meio do patch restaura o arquivo anterior |
| UI | `wyd-launcher-ui` | comando fino chama o núcleo; não reimplementa regra |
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
