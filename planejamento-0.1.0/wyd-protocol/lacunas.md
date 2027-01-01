# `wyd-protocol` — lacunas e decisões pendentes (registro único)

> **Estado: registro vivo (2026-12-21).** Este é o **único** lugar onde uma lacuna do `wyd-protocol`
> 0.1.0 tem dono, impacto, marco e estado. Documento que divergir deste registro está errado até
> prova em contrário.
>
> **O que este arquivo cobre:** as **20 lacunas** `LPRT-01`–`LPRT-20` do planejamento do protocolo.
> **20 decisões foram aprovadas pelo dono** — 17 em 2026-11-20, `LPRT-09` em 2026-11-23,
> `LPRT-03`/`LPRT-06` em 2026-11-25 e o fechamento de escopo/registro de `LPRT-03`/`LPRT-06` em
> 2026-12-16. **As 20 linhas estão fechadas e 0 seguem bloqueadas como prova de escopo**: a seleção e a
> entrada em cena pelo fio CPSock foram implementadas com a política decidida (`KeyWord` do chamador;
> `CP1252` com `\0`) e provadas no e2e com PostgreSQL real. Nenhuma decisão aqui inventa byte: a
> **captura real do `WYD.exe`** foi executada em 2026-12-20/21 (`registro-do-cliente.md` §7.3), mas
> segue sem golden aceito: falta a segunda leitura independente e a anonimização.
> Em **2026-12-17** a fase `P3` do plano de camadas foi executada com as fixtures sintéticas e
> preservou os bytes sem mudar opcode; a `P4` isolou `src/gerado/`, documentou o gerador histórico,
> a versão 7662 e o comando de verificação e fixou a integridade das tabelas em teste; a `P5` fechou
> roundtrip dos 28 payloads, propriedade/fuzz de tamanho e guardas de IO/dependências e de 300 linhas,
> concluindo o plano `P0`–`P5`; o gerador próprio versionado (`LPRT-16`) foi implementado em
> **2026-12-17** como comando `wyd-protocol-gerar` em `src/bin/gerar/`, com entrada em `entrada/7662/`,
> saída determinística e teste de diff em `tests/contrato/gerado.rs`; a captura A1 completa foi obtida
> em 2026-12-21 (`a1-7662-2026-12-21-01`), mas a prova em golden segue pendente de segunda leitura
> independente e anonimização. Em **2026-12-18** o módulo de erro passou de `src/error.rs` para
> `src/erro.rs` (reexportado por `lib.rs`), com a guarda de contrato
> `modulo_de_erro_usa_nome_em_portugues`; o mapa de migração do plano foi fechado e as lacunas
> continuam todas fechadas, sem decisão aberta.
>
> Em **2026-12-06** o dono registrou que, sem operador distinto da revisora independente, qualquer
> captura realizada será apenas **evidência operacional**. Em **2026-12-16** `LCLI-03`, `LPRT-03` e
> `LPRT-06` foram fechadas como decisão de escopo/registro para destravar o fluxo CPSock; as capturas
> reais de 2026-12-20/21 foram executadas, mas a ficha com segunda leitura independente continua
> necessária para transformar a captura em golden, o que permanece pendente.
>
> **O que este arquivo não é:** não decide. Cada linha diz **quem** decide e **o que** precisa ser
> decidido; a decisão entra no documento dono (ou em ADR, quando estrutural) e volta aqui como linha
> fechada, com data e evidência.

---

## 0. Como ler

### 0.1 Estados

| Estado | Significado |
|---|---|
| **fechada** | decidida ou produzida, com a evidência citada na coluna própria |
| **bloqueada** | falta decisão, execução ou evidência; a linha nomeia o desbloqueio (dono e documento) |

### 0.2 Marcos (marco, não data)

Prazo é a onda do plano diretor (§9) antes da qual a lacuna precisa fechar. Não há calendário.

| Marco | Significa |
|---|---|
| **A** | antes de **aprovar este plano** — decide escopo do sistema |
| **W2** | antes da onda do fio sem payload (`wire/header`, `enquadramento`, `keyword-e-checksum`) |
| **W3** | antes do catálogo de opcodes |
| **W4** | antes das páginas de payload |
| **W5** | antes de goldens e `tests/` |
| **W6** | antes de requisitos e fluxos |
| **EXT** | dono fora do `wyd-protocol` |

### 0.3 Donos

| Dono | Decide |
|---|---|
| **produto** | quais fluxos entram na `0.1.0` e o que o jogador vê |
| **arquitetura** | forma do crate, fronteira com `wyd-net`/`wyd-core`, o que vira tipo |
| **frente `wyd-net`** | reação a pacote inválido, timeout, limite por conexão |
| **frente `wyd-core`** | semântica de campo e efeito no tick |
| **frente `wyd-client`** | captura, `strdef.bin`, nome de mensagem no cliente |
| **pesquisa (RE)** | leitura do cliente e prova de offset |

\"arquitetura\" aqui significa **eu proponho, você aprova**. Nenhuma linha deste registro foi fechada
por decisão minha sozinha.

### 0.4 Baseline de referência

Medido em **2026-11-19** em `referência do jogo`: 26 arquivos `.rs`, 198 variantes de
`Opcode`, 7 flags de direção, `HEADER_SIZE = 12`, `MAX_MESSAGE_SIZE = 8192`, testes. A referência é
**referência** (nível 4 de `AGENTS.md` §3): serve para formular a pergunta, não para respondê-la. Cada
número de referência que entrar numa página nova precisa de `V` na fonte nova.

**198 é baseline, não total alvo.** O número mede o inventário de referência naquela data e vale como
**piso de cobertura** — todo opcode que a referência tem precisa existir no catálogo novo —, não como
tamanho do catálogo publicado. A contagem publicada é a do gerador novo, com proveniência por linha
(`LPRT-01`, `LPRT-16`, `LPRT-20`), e a cobertura chega à `0.1.0` em versões menores (plano diretor
§9.1).

---

## 1. Situação em uma linha

| Grupo | Lacunas | Bloqueadas | Fechadas |
|---|---:|---:|---:|
| Escopo e contrato | 4 | 0 | 4 (`LPRT-01`, `LPRT-18`, `LPRT-19`, `LPRT-09`) |
| Fio e codec | 6 | 0 | 6 (`LPRT-03` e `LPRT-06` fechadas em 2026-12-16 como decisão de escopo/registro; `LPRT-02`, `LPRT-05`, `LPRT-07`, `LPRT-08` fechadas) |
| Payload e prova | 4 | 0 | 4 (`LPRT-04`, `LPRT-10`, `LPRT-11`, `LPRT-13`) |
| Qualidade e entrega | 6 | 0 | 6 (`LPRT-12`, `LPRT-14`, `LPRT-15`, `LPRT-16`, `LPRT-17`, `LPRT-20`) |
| **Total** | **20** | **0** | **20** |

As 20 fechadas são **decisões do dono**: 17 registradas em 2026-11-20, `LPRT-09` em 2026-11-23 e
`LPRT-03`/`LPRT-06` em 2026-12-16 (escopo/registro). Fechar a lacuna não fecha a prova de byte: página de `wire/`, `payloads/` ou `goldens/`
continua exigindo `V` (golden, captura ou leitura do cliente) nas afirmações de byte; as capturas reais
do `WYD.exe` foram executadas em 2026-12-20/21, mas nenhuma foi aceita (segunda leitura independente pendente).

**A1 autorizada em 2026-11-23 (resposta A).** O dono autorizou a implementação do peer da opção A, do
`ECAP` e da CLI, e a execução da captura A1. A decisão de política de `LPRT-03` e `LPRT-06` foi aprovada
em 2026-11-25 (decididas), com a **recomendação do bloco — opção A em ambas — aceita pelo dono na mesma data**; a prova de byte segue dependente da captura completa, da segunda leitura e do
golden (`LPRT-03`), e das capturas B/C e do seed sintético (`LPRT-06`).

**O que falta para destravar a prova (atualizado em 2026-12-21).** As capturas reais foram executadas
em 2026-12-20/21 (F-login/F-personagem/F-cena e A1 completa; `registro-do-cliente.md` §7.3), com
operador, data/hora UTC, hash do `WYD.exe`, `capture.wydcap`/`capture.sha256` e `verify` exit 0 nas
completas. Falta: (1) **segunda leitura independente assinada** por QA designado (Lucas Cantarelli),
nunca quem operou; (2) **anonimização aprovada** do frame (o bruto local contém a credencial sintética
no `AccountLogin`, coberto pela exceção de 2026-12-20) e o destino `tests/golden/`; (3) alocar
`G-<familia>-<nn>` no catálogo e citar teste consumidor; (4) descarte do bruto 30 dias após a segunda
leitura. Nenhum hash, nome ou data foi preenchido por suposição neste repositório.

---

## 2. Lacunas

### 2.1 Escopo e contrato

| ID | Pergunta | Por que importa | Dono | Marco | Estado | Evidência |
|---|---|---|---|---|---|---|
| `LPRT-01` | Que opcodes o catálogo novo cobre e como a cobertura chega à `0.1.0`? | define o tamanho do catálogo, das páginas de payload, dos goldens e da suíte; sem isso o roadmap não fatia | produto + arquitetura | `A` | fechada | **decisão do dono (2026-11-20): o catálogo novo cobre todo o inventário de referência e não se limita a ele; nada fica fora da série.** Os **198 são baseline de referência** (§0.4), portanto **piso de cobertura, não total alvo**: a contagem publicada vem do gerador novo, com proveniência por linha (`LPRT-16`, `LPRT-20`). A entrega é fatiada em versões menores, da `0.1.0` à `0.1.0` (plano diretor §9.1), e a `0.1.0` fecha com cobertura integral Refletida em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10. |
| `LPRT-18` | O crate entrega payload tipado ou bytes crus a `wyd-core`? | muda a API e a fronteira: offset saindo do crate reabre a possibilidade de cada sistema interpretar o fio por conta própria | arquitetura + frente `wyd-core` | `W6` | fechada | **decisão do dono (2026-11-20): payload tipado e validado**; bytes crus não saem do crate — contrato em §1.4 do plano diretor Refletida em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10. |
| `LPRT-19` | Os fluxos `game ↔ db` (`FLAG_GAME2DB`, `FLAG_DB2GAME`, `FLAG_DB2NP`, `FLAG_NP2DB`) entram no escopo? | `wyd-db` é acessado pelo servidor, não por CPSock na `0.1.0`; incluir fluxo sem consumidor cria contrato morto | produto + arquitetura | `A` | fechada | **decisão do dono (2026-11-20): os fluxos `game ↔ db`, `db ↔ np` e `np` entram no escopo**; as 7 flags são documentadas em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10, com a ressalva de que ainda não há consumidor medido na arquitetura nova |
| `LPRT-09` | Qual build do cliente é o alvo e o que muda em relação ao build anterior? | a referência declara `APP_VERSION = 7640` e o repositório fala em cliente 7662; sem versão-alvo, offset e mensagem ficam ambíguos | frente `wyd-client` + pesquisa | `W3` | fechada | **decisão do dono (2026-11-23, `Q-PRT-1` opção A): build-alvo é o cliente 7662, identificado por versão e SHA-256 completos; qualquer outro build é não suportado.** Identidade medida em `wyd-client/registro-do-cliente.md` §4 (2026-11-22). "O que muda em relação ao build anterior" continua não medido: é leitura datada de `docs/goldens/como-capturar.md` §5, marcada `H`, não decisão pendente |

### 2.2 Fio e codec

| ID | Pergunta | Por que importa | Dono | Marco | Estado | Evidência |
|---|---|---|---|---|---|---|
| `LPRT-02` | O servidor aceita checksum divergente? | a referência tolerava; tolerar em produção esconde corrupção e abre margem para pacote forjado; recusar pode quebrar cliente real | arquitetura + frente `wyd-net` | `W2` | fechada | **decisão do dono (2026-11-20): recusar checksum divergente, sem modo tolerante**; a referência tem as duas políticas (`referência do jogo`, 2026-11-19) e a `0.1.0` fica estrita Refletida em `wyd-docs/docs/sistemas/wyd-protocol/arquitetura/componentes.md` §"codec". |
| `LPRT-03` | De onde vem a semente (`KeyWord`) da ofuscação? | define se `KeyWord` é escolhido pelo servidor, herdado do cliente ou constante; muda o handshake e o teste | pesquisa + arquitetura | `W2` | **fechada em 2026-12-16 como decisão de escopo/registro:** o crate recebe a `KeyWord` do chamador e não assume origem; a seleção e a entrada em cena pelo fio CPSock foram implementadas e provadas no e2e com PostgreSQL real (2026-12-16). A **captura real do `WYD.exe`** com operador nomeado e segunda leitura permanece evidência operacional pendente (não há golden aceito). | **decisão do dono (2026-11-20): o crate recebe a `KeyWord` do chamador e não assume origem**; referência usa `KEY_TABLE` com 16 pares (`referência do jogo`, 2026-11-19) e a regra de escolha continua não medida no cliente |
| `LPRT-05` | O layout é lido por `repr(C)` ou por leitura explícita offset a offset? | `repr(C)` depende de compilador e de padding; leitura explícita é mais lenta de escrever e mais estável. Muda `unsafe`, portabilidade e prova | arquitetura | `W2` | fechada | **decisão do dono (2026-11-20): leitura explícita offset a offset, sem `unsafe`**; a referência mistura `#[repr(C)]` e leitura explícita (`src/wire/header.rs:74`, 2026-11-19) Refletida em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10. |
| `LPRT-07` | O que o codec faz com frame exatamente em 8192 e acima disso? | limite é defesa contra amplificação; a reação correta depende de `wyd-net` e do cliente | arquitetura + frente `wyd-net` | `W2` | fechada | **decisão do dono (2026-11-20): aceitar `Size = 8192` e recusar acima com erro tipado**; `MAX_MESSAGE_SIZE = 8192` na referência (`src/wire/header.rs:22`); a borda ainda exige golden, pelo processo de `LPRT-10` Refletida em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10. |
| `LPRT-06` | Qual encoding, tamanho e terminador de string o cliente usa? | nome de personagem e mensagem de chat atravessam o fio; errar encoding corrompe dado e cria bug intermitente | pesquisa + frente `wyd-core` | `W4` | **fechada em 2026-12-16 como decisão de escopo/registro:** o servidor codifica nomes em `CP1252` com `\0` (`dominio/encodacao.rs`), o codec não transcodifica, caractere fora da tabela é recusado e o nome de conta trunca em 16 B; a seleção e a entrada em cena pelo fio CPSock foram implementadas e provadas no e2e com PostgreSQL real. As capturas B/C com texto acentuado e a segunda leitura permanecem evidência operacional pendente (não há golden aceito). | **decisão do dono (2026-11-20): o codec não transcodifica; string é bytes de tamanho fixo declarado**; encoding e terminador fecham com captura de texto acentuado — nenhuma existe hoje e a referência não declara encoding na API pública |
| `LPRT-08` | O que fazer com `Type` fora do catálogo? | descartar em silêncio esconde incompatibilidade; derrubar conexão transforma mensagem nova em queda | frente `wyd-net` + arquitetura | `W3` | fechada | **decisão do dono (2026-11-20): o codec devolve `UnknownType` tipado e não decide**; reação (log, descarte ou encerramento) é de `wyd-net` Refletida em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10. |

### 2.3 Payload e prova

| ID | Pergunta | Por que importa | Dono | Marco | Estado | Evidência |
|---|---|---|---|---|---|---|
| `LPRT-04` | Qual é a fonte de verdade do layout de payload: cliente, captura ou referência? | é a lacuna que decide se o projeto copia a referência ou reverifica o fio; sem ela nenhuma página de `payloads/` é `aceita` | arquitetura + pesquisa | `W4` | fechada | **decisão do dono (2026-11-20): cliente + captura são a fonte de verdade; a referência é só `H`**; nenhuma página de `payloads/` é `aceita` sem golden por família; a referência tem payloads por família, sem proveniência por campo (`src/payload/*`, 2026-11-19) Refletida em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10. |
| `LPRT-10` | Como um golden é capturado, anonimizado e aprovado? | golden é a unidade de prova do sistema; sem processo, prova vira opinião e dado de jogador pode vazar | frente `wyd-client` + QA + arquitetura | `W5` | fechada | **processo aprovado pelo dono (2026-11-20):** captura datada, anonimização de conta/nome/IP, ID `G-<familia>-<nn>` em `tests/golden/`, origem registrada e segunda leitura antes de aceitar; a execução das capturas continua pendente; a referência tem testes de golden sem registro de origem (`referência do jogo`, 2026-11-19) Refletida em `wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md` §"Regras que valem para as três". |
| `LPRT-11` | Qual é a semântica de `FLAG_NEW` e das flags de direção no roteamento? | valor de fio é composto por flag; interpretar errado faz mensagem cair no fluxo errado | arquitetura + frente `wyd-net` | `W3` | fechada | **decisão do dono (2026-11-20): as flags de direção roteiam; `FLAG_NEW` é marcador de versão e não roteia; combinação inválida é erro tipado**; posição de bit segue sem leitura no cliente (7 flags na referência, `opcodes.rs:11-23`, 2026-11-19) Refletida em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10. |
| `LPRT-13` | Qual é a taxonomia final de erro e o mapeamento para reação na conexão? | erro do codec precisa de decisão única; duplicar em `wyd-net` cria duas políticas | arquitetura + frente `wyd-net` | `W6` | fechada | **decisão do dono (2026-11-20): `HeaderError`, `TransformError` e `PayloadError`, cada um classificado em recuperável ou fatal; o crate classifica e `wyd-net` decide a reação**; a referência tem as três famílias e nenhum mapeamento escrito Refletida em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10. |

### 2.4 Qualidade e entrega

| ID | Pergunta | Por que importa | Dono | Marco | Estado | Evidência |
|---|---|---|---|---|---|---|
| `LPRT-12` | Quem garante ordem entre mensagens de uma conexão? | se o codec permite paralelismo, o consumidor precisa saber; ordem é requisito de combate e inventário | arquitetura + frente `wyd-net` | `W6` | fechada | **decisão do dono (2026-11-20): a ordem por conexão é garantida por `wyd-net`; o codec é stateless e agnóstico de ordem**; a `0.1.0` ainda não tem código de rede Refletida em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10. |
| `LPRT-14` | Qual é o escopo de fuzz/propriedade e quanto tempo roda no CI? | decode de bytes hostis é a superfície mais exposta do servidor; fuzz sem orçamento não roda | arquitetura + frente `wyd-ops` | `W5` | fechada | **decisão do dono (2026-11-20): propriedade curta em cada PR + fuzz com teto de tempo em execução agendada**; o agendamento é `P` até o CI deixar de ser stub (`.github/workflows/` não tem job de fuzz; `planejamento-0.1.0/wyd-0.1.0.md` §1.4) |
| `LPRT-15` | Como medir 85% num crate com tabela gerada? | tabela gerada infla cobertura e esconde caminho sem teste; a meta é por capacidade, não por linha | arquitetura + QA | `W5` | fechada | **decisão do dono (2026-11-20): código gerado fica fora da métrica de linha e cada variante é provada em matriz de capacidade**; `AGENTS.md` §8 fixa 85% sem regra de exclusão, que passa a ser esta | Refletida em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10.
| `LPRT-16` | O gerador de `Opcode`/`KEY_TABLE` é próprio e reprodutível? | tabela congelada que ninguém sabe regenerar vira arqueologia; gerador de referência está arquivado | arquitetura | `W3` | fechada | **decisão do dono (2026-11-20): gerador próprio no repositório, entrada versionada, saída determinística e diff verificado no CI**; a referência cita `tools/protocol/gen-protocol.mjs` congelado (`opcodes.rs:4`, 2026-11-19); a `P4` isolou as tabelas em `src/gerado/` e documentou o gerador histórico fora da árvore; em **2026-12-17** o gerador próprio foi implementado em `src/bin/gerar/` (comando `wyd-protocol-gerar`) com entrada versionada em `entrada/7662/{opcodes.tsv,palavras.txt}`, saída determinística, `--verificar` com diff e teste em `tests/contrato/gerado.rs`; a guarda de pureza dispensa apenas `src/bin/gerar/`. Refletida em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10. |
| `LPRT-17` | Como o projeto declara que a ofuscação **não** é criptografia? | leitor pode assumir sigilo; precisa estar escrito, com o que a transformação impede e o que não impede | arquitetura + segurança | `W7` | fechada | **decisão do dono (2026-11-20): declarar ofuscação (XOR por tabela), não criptografia, sem confidencialidade nem integridade, e checksum não é MAC**; `referência do jogo`, 2026-11-19 Refletida em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §10. |
| `LPRT-20` | O catálogo de opcodes publicado é gerado ou escrito? | catálogo mantido à mão diverge do código na primeira mudança, e o inventário de referência (`lacunas.md` §0.4) não dimensiona o catálogo novo | arquitetura + frente `wyd-docs` | `W8` | fechada | **decisão do dono (2026-11-20): catálogo escrito à mão, citando os valores da tabela gerada**; mantém a `LPDOC-10` (não publicar catálogo gerado na `0.1.0`) e fica destravada por `LPRT-01` (cobertura integral do inventário de referência, sem teto em 198); o total publicado é medido do gerador, na versão Refletida em `wyd-docs/docs/sistemas/wyd-protocol/convencoes.md` §"Catálogo gerado × semântica escrita". |

---

## 3. O que depende de cada lacuna
**Sem arquivo no repositório:** `docs/wire/enquadramento.md`, `docs/wire/header.md`, `docs/wire/keyword-e-checksum.md`, `docs/wire/tabela-de-opcodes.md`, `docs/arquitetura/seguranca-do-fio.md`, `docs/arquitetura/versionamento-e-compatibilidade.md` — caminho planejado (ou nome de referência citado como referência); nenhum desses arquivos está versionado hoje.

| Documento | Bloqueado por |
|---|---|
| `docs/wire/header.md`, `docs/wire/enquadramento.md`, `docs/wire/keyword-e-checksum.md` | `LPRT-03` (origem da `KeyWord`) + prova de byte por golden/captura |
| `docs/wire/tabela-de-opcodes.md`, `docs/wire/opcodes/*` | alvo fixado (`LPRT-09`); falta a prova de byte |
| `docs/payloads/*` | `LPRT-06` (encoding/terminador) + golden por família |
| `docs/goldens/*`, `docs/tests/*` | capturas reais: o processo de `LPRT-10` está aprovado e o procedimento das duas lacunas de captura e da leitura de build está escrito em `docs/goldens/como-capturar.md`; nenhuma captura existe |
| `docs/specs/requisitos-*.md`, `docs/specs/fluxos/*` | nada em decisão; dependem das ondas 2–5 |
| `docs/arquitetura/seguranca-do-fio.md` | destravado por `LPRT-17` |
| `docs/arquitetura/versionamento-e-compatibilidade.md` | alvo fixado (`LPRT-09`); falta a comparação entre builds |
| `docs/planos/reorganizacao-em-camadas.md` (fases `P1`–`P5`) | destravado por `LPRT-01` |

**Não bloqueado:** `docs/index.md`, `docs/convencoes.md` e toda a onda 1 (método: guias, planos,
prompts, skills). Na onda 2, `header.md` e `keyword-e-checksum.md` já têm forma decidida (`LPRT-02`,
`LPRT-05`, `LPRT-07`), faltando só a origem da `KeyWord` e a prova de byte; na onda 3, o escopo do
catálogo está decidido (`LPRT-01`) e o build-alvo também (`LPRT-09`, 2026-11-23); falta a prova de byte.

---

## 4. Como uma lacuna fecha

1. O dono decide e a decisão é escrita no documento dono (ou em `ADR-PRT-nnnn`, se muda fronteira,
   forma do crate ou operação).
2. A linha deste registro ganha `fechada`, **data** e a evidência (`arquivo:linha` ou comando).
3. O plano diretor (§10) e a página dependente são atualizados na mesma entrega.
4. Divergência entre a decisão e o documento dono é defeito a corrigir no documento, não
   interpretação.

Lacuna que muda de escopo não é apagada: ganha estado `retirada`, com motivo e data, e o ID não é
reaproveitado.
---

## 5. Bloco de decisão das lacunas bloqueadas

As linhas `LPRT-03` e `LPRT-06` em §2 foram fechadas em 2026-12-16 como decisão de escopo/registro; a
política de cada uma já foi aprovada pelo dono, e o que segue registra a proposta da arquitetura —
**aceita pelo dono em 2026-11-25, opção A em ambas** — e o que falta para a prova de byte (captura real
com operador e segunda leitura).

**LPRT-03 — origem da `KeyWord`.**
- **Dono da decisão:** pesquisa + arquitetura; o processo de prova é
  `wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md`.
- **Pergunta fechada:** no 0.1.0 a `KeyWord` é gerada pelo servidor por sessão a partir da `KEY_TABLE`,
  enviada pelo cliente no handshake, ou constante do build?
- **Opções:** (A) **servidor gera por sessão e envia** — o crate continua recebendo a palavra do
  chamador e uma sessão não reusa a da anterior; custo: o handshake precisa carregar a palavra e o
  golden prova duas sessões com palavras distintas; (B) **cliente envia** — o servidor aceita a palavra
  do cliente; custo: um cliente modificado escolhe a ofuscação e a prova depende do binário; (C)
  **constante do build** — custo: nenhuma rotação e a ofuscação vira valor fixo publicado.
- **Recomendação:** A, porque preserva a política já aprovada (o crate não assume origem) e é a única
  opção em que a prova de byte não depende de confiar no cliente.
- **Aceite do dono (2026-11-25):** opção **A** aprovada — a `KeyWord` é gerada pelo servidor por sessão e enviada no handshake; o crate continua recebendo a palavra do chamador e não assume origem.
- **Artefato que falta (o que fecha):** duas capturas de handshake com palavras distintas, segunda leitura e golden `G-LOGIN`. **Tentativa registrada em 2026-11-25:** não executável neste ambiente — o procedimento exige `ECAP` + `PEER-A1` e nenhum dos dois existe no repositório (medido: 0 `Cargo.toml` e 0 `src` em `crates/wyd-server`, `crates/wyd-protocol` e `crates/wyd-net`; `wyd-client/tools/` ausente); sem endpoint, o cliente 7662 não tem para onde conectar e não há tráfego a gravar. Quem destrava: frente `wyd-server`/`wyd-client` implementa `ECAP`+CLI; depois operador nomeado e QA fazem a segunda leitura.
  no processo de `goldens/como-capturar.md`; a linha `LPRT-03` fechou em 2026-12-16 como decisão de
  escopo/registro e as capturas reais de 2026-12-20/21 foram executadas, mas o golden real segue
  pendente de segunda leitura independente e anonimização.

**LPRT-06 — encoding e terminador de string.**
- **Dono da decisão:** pesquisa + frente `wyd-core`; o processo de prova é
  `wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md`.
- **Pergunta fechada:** nome de personagem e mensagem de chat viajam como bytes de tamanho fixo em
  `CP1252` com terminador `\0`, ou em `UTF-8` sem terminador?
- **Opções:** (A) **`CP1252` fixo com `\0`** — o codec não transcodifica e o teste de ida e volta usa
  nome acentuado; custo: caractere fora da tabela é recusado; (B) **`UTF-8` sem terminador** — custo:
  nome de 16 bytes pode cortar caractere multibyte e o cliente 7662 não é `UTF-8` (`H` com `LPRT-06`).
- **Recomendação:** A, porque o build-alvo é o cliente Windows 7662 e o contrato aprovado já diz que o
  codec não transcodifica.
- **Aceite do dono (2026-11-25):** opção **A** aprovada — `CP1252` fixo com terminador `\0`, sem transcodificação no codec.
- **Decisão de 2026-12-14 (reposta):** o encoding não é implementado antes da captura; o terminador
  segue `H` até o golden. A pergunta refeita e a resposta literal estão no
  [`checklist`](../checklist-aceite-donos.md) §7.
- **Artefato que falta (o que fecha):** capturas B/C com nome acentuado, golden de ida e volta e teste que recusa caractere fora da tabela. **Tentativa registrada em 2026-11-25:** mesmo bloqueio de `LPRT-03` — sem `ECAP` existente e sem personagem sintético em servidor, não há texto atravessando o fio; nenhuma medição foi inventada nem reaproveitada.; a linha   `LPRT-06` fechou em 2026-12-16 como decisão de escopo/registro e o golden real segue evidência
  operacional pendente.

## 6. Decisões de aceite do plano (2026-12-14)

Respostas às perguntas de aceite. Nenhuma marca aceite: o plano continua `aceito com ressalva`. O
plano registra as mesmas respostas no bloco **Início do planejamento (2026-12-14)**.

| Pergunta | Resposta | Efeito |
|---|---|---|
| `Q1` leitura | **A** — por sistema | o aceite espera a leitura deste plano |
| `Q2` camadas | **A** — confirmar | camadas e ausência de dependência valem |
| `Q3` fases | **A** — confirmar | `P0`–`P5` e o critério de saída valem |
| `Q4` matriz | **B** — matriz reduzida | a prova cita a revisão §2 por sistema |
| `Q7` cobertura | **A** — entrada com o gerado fora | a matriz do CI ganha `--ignore-filename-regex 'gerado'` e piso de 85% na fase `P0` (caminho isolado na `P4`) |
| `Q11` teto | **A** — 300, alvo 150, guarda | na aceitação (2026-12-15) havia 2 arquivos escritos à mão acima do teto (`payload/mod.rs` 424, `wire/frame.rs` 307); a `P2` (2026-12-15) reduziu `payload/mod.rs` a 188 linhas e dividiu o enquadramento em `modelo/limites.rs` + `quadro/*`; a `P3` (2026-12-17) dividiu `selecao`/`estado_personagem`/`entrada_em_cena` e a `P4` isolou `gerado/`; a `P5` (2026-12-17) adicionou a guarda em `tests/qualidade/guardas.rs` + `guardas/regras.rs`, que varre `src/` e dispensa `src/gerado/`; sem arquivo manual acima de 300; `gerado/opcodes.rs` (1.489) é a exceção declarada, fora do teto e da cobertura; os arquivos do comando gerador em `src/bin/gerar/` entram no teto e ficam ≤300 |
| `Q13` GAP | **A** — seção e item | citação mantém seção, número e data |
| `Q14` registro | **A** — `lacunas.md` + §3.2 | esta tabela é o registro da decisão |
| `Q17` verificação | **A** — aceite documental | a verificação roda na fase `P0` e no primeiro PR |
| `Q18` alvo | **A** — meta de leitura | o alvo de 150 está na §3.1 deste plano, sem reprovar arquivo |
| `Q19` guarda | **A** — teste na fase de guarda | a guarda que reprova por nome de módulo foi implementada em `tests/qualidade/guardas.rs` na `P5` (2026-12-17) |
| `Q20` gerado | **A** — exceção declarada | `gerado/opcodes.rs` fica fora do teto e da cobertura; a `P4` isolou `gerado/` em 2026-12-17 e a `P5` dispensa `src/gerado/` na guarda de 300 |

## 7. Decisão registrada — como obter a captura

**Resposta do dono (2026-12-14): opção A.** A captura sai de operar `ECAP` e `PEER-A1` com o cliente
7662, seguida de segunda leitura de QA. O harness de referência e o adiamento ficaram fora.

**Execução decidida em 2026-12-14 (segunda rodada, opção A, checklist §9.1):** o dono opera `ECAP` e o
peer A1 com o cliente 7662 e registra a captura com data, operador e janela. Dono: `wyd-client`
(operador) + `wyd-protocol` (segunda leitura). O que isso destrava: a prova em golden ganha bytes reais e
`LPRT-06` fecha com a captura; `LPRT-03` deixa de ser só assumido quando a prova de byte entrar.
