# `wyd-client` — lacunas e decisões pendentes (registro único)

> **Estado: registro vivo (2026-12-24).** Único lugar onde uma lacuna do `wyd-client` tem dono,
> impacto e estado. `LCLI-04` foi decidida pelo dono em 2026-11-23 e `LCLI-01` fechou com `LPRT-09`
> (`Q-PRT-1`) na mesma data. Em 2026-11-23 o dono assumiu a segunda leitura (`LCLI-03`) e a
> responsabilidade nominal por direitos (`LCLI-05`), com distribuição congelada. `LCLI-02` foi aprovada
> e executada em 2026-11-25. Em **2026-12-16** `LCLI-03` fechou como decisão de escopo/registro junto
> com `LPRT-03`/`LPRT-06`, com o fluxo CPSock de seleção/entrada em cena provado no e2e com PostgreSQL
> real; as sessões de 2026-12-20/21 foram perdidas na limpeza do disco e a execução recomeçou em
> 2026-12-30 em `D:\WYD\capture` com 9 sessões completas prontas para segunda leitura (0 aceitas;
> `docs/planos/programa-de-captura.md` §8), mas a segunda leitura independente e o golden seguem pendentes.
> Em **2026-12-04** o dono declarou o uso do cliente 7662 autorizado, sem pedido formal; `LCLI-05`
> fechou como decisão de uso, **não** como evidência documental do titular, e a distribuição de
> conteúdo continua congelada.
> `LCLI-07` fechou em 2026-12-03 com a `STRUCT_INITITEM` e o `CreateItem` do servidor. `LCLI-06` também
> fechou em 2026-12-03: a política de `grade`/`unique`/nome vencedor está provada na referência e aplicada
> ao seed `0017`; o resíduo (`unique` 145…148 e blocos de `extra`) fica nomeado como opaco, sem valor
> semeado.
> Em **2026-12-06** o dono declarou o projeto de **estudo e aprendizado, sem fins lucrativos**, sem apoio
> jurídico e sem VPS; a captura e a verificação podem usar ambiente local ou serviços gratuitos. Isso
> não altera `LCLI-05`: a distribuição de conteúdo continua congelada e não há evidência documental do
> titular.
> Em **2026-12-06** o dono registrou que, **sem operador distinto da revisora independente**, qualquer
> captura realizada será apenas **evidência operacional**. Em **2026-12-16** `LCLI-03`, `LPRT-03` e
> `LPRT-06` foram fechadas como decisão de escopo/registro para destravar o fluxo CPSock; as capturas
> reais de 2026-12-20/21 (A1 incompleta e completa, F-login/F-personagem/F-cena, estas últimas
> inclusive nas sessões 16 e 17 de 2026-12-21) foram medidas, mas a segunda leitura independente
> continua necessária para transformar captura em golden, o que permanece pendente.

## 0. Como ler

Estados: **fechada** (com evidência citada) e **bloqueada** (falta decisão, execução ou evidência; a
linha nomeia o desbloqueio — dono e documento). `arquitetura` propõe; o dono do
sistema aprova. Lacuna de outro sistema que este consome é citada pelo ID de origem.

## 1. Situação em uma linha

| Grupo | Lacunas | Bloqueadas | Fechadas |
|---|---:|---:|---:|
| Medição do cliente | 4 | 0 | 4 |
| Distribuição | 2 | 0 | 2 |
| Processo | 1 | 0 | 1 |
| **Total** | **7** | **0** | **7** |

## 2. Lacunas

| ID | Pergunta | Por que importa | Dono | Estado |
|---|---|---|---|---|
| `LCLI-01` | Qual build do cliente é o alvo, e qual é a identidade verificável dele (versão declarada e hash do binário)? | é `LPRT-09` vista do lado do cliente: sem build-alvo, offset e opcode ficam ambíguos | frente `wyd-client` + pesquisa | fechada (2026-11-23: `Q-PRT-1`/`LPRT-09` fixou o cliente 7662 com versão e SHA-256 completos; identidade em `registro-do-cliente.md` §4) |
| `LCLI-02` | O que exatamente o patch entrega (`strdef.bin`, assets, executável) e com que versionamento? | é a entrada do manifesto do `wyd-launcher`; sem lista, o patch vira cópia da árvore inteira | `wyd-client` + `wyd-launcher` | **fechada** (2026-11-25: opção A executada — três arquivos de tabela com hash medido em `registro-do-cliente.md` §5.1, entrada em `planejamento-0.1.0/wyd-launcher/docs/specs/patch-1.0.0.json` e verificador com testes em `crates/wyd-launcher/tests/contrato/manifesto.rs`; distribuição de conteúdo continua congelada por decisão do dono) |
| `LCLI-03` | Onde mora o registro de captura — ficha, data e quem aprova a segunda leitura? | o processo de `LPRT-10` e o QA já estão fixados; falta a primeira ficha assinada com o nome do operador | Lucas Cantarelli (dono do produto), QA designado; `wyd-protocol` suplente | **fechada em 2026-12-16 como decisão de escopo/registro:** o fluxo CPSock de seleção/entrada em cena foi implementado e provado no e2e com PostgreSQL real, e `LPRT-03`/`LPRT-06` foram fechadas como escopo/registro. A captura A1 completa foi obtida em 2026-12-21 (`a1-7662-2026-12-21-01`, operador `Automacao Dev`, `complete=true`, `verify` exit 0) e as sessões F-login/F-personagem/F-cena em 2026-12-20/21, incluindo `captura-personagem-2026-12-21-16` (F-personagem com `CharacterLogin` no bruto) e `captura-cena-2026-12-21-17` (F-cena com `cena-carregada`; `mapa-trocado` não observado) (`registro-do-cliente.md` §7.3.4), mas nenhuma tem segunda leitura assinada; o golden segue pendente |
| `LCLI-04` | Qual ferramenta faz a captura, onde ela mora, quem responde por ela e como impede gravar dado de jogador? | captura sem ferramenta e fronteira aprovadas vira script solto ou grava dado pessoal; `AGENTS.md` §5, item 6 proíbe executável em `planejamento-0.1.0/` | dono de `wyd-client`; `wyd-protocol` valida o golden; QA revisa | fechada (opção A em 2026-11-23; D3–D6 decididos; CLI, adaptador `serverlist-7662` e `restore` implementados em 2026-12-03 em `wyd-client/tools/src/adapters.rs`) |
| `LCLI-05` | Que conteúdo do cliente e marcas pode ser copiado, modificado, publicado ou redistribuído, e que evidência autoriza cada uso? | presença de arquivo local não comprova direito; sem escopo e autorização verificáveis, patch/release/site podem incluir material não liberado | Lucas Cantarelli (dono do produto), responsável nominal por direitos; `wyd-client` inventaria; `wyd-launcher`/`wyd-ops` aplicam | **fechada por decisão do dono (2026-12-04/2026-12-06)** — uso técnico do cliente 7662 autorizado, sem pedido formal e sem apoio jurídico; projeto de estudo/aprendizado sem fins lucrativos, sem VPS; **não há evidência documental do titular**; publicação/redistribuição de conteúdo não são cobertas e seguem congeladas. Decisão e pacote em [`docs/specs/pacote-de-decisao-captura-a1.md`](docs/specs/pacote-de-decisao-captura-a1.md) e issue #199 |
| `LCLI-06` | Qual é o significado dos enums do `ItemList` (id de efeito, bits de `pos`, `unique id`, `extra`, `grade`, ordem dos quatro requisitos) e qual nome vence quando `ItemList` e `Itemname` divergem? | o layout e os domínios estão provados; a política residual decidia o seed `0017` | frente `wyd-client` + curadoria do `wyd-db` | **fechada (2026-12-03)** — `grade` copia `STRUCT_ITEMLIST.Grade` (`Basedef.h:1185`): `1=Normal`, `2=Mistico`, `3=Arcano`, `4=Le`; `5..8` são o bloco de bônus de equipamento (`CMob.cpp:831-840`), `0` é sem grau e `9+` não tem nome/consumo na referência (fica inteiro opaco). `unique` é `nUnique`, código de comportamento: `41..50` condiciona `EF_DAMAGEADD`/`EF_MAGICADD` (`Basedef.cpp:1548`, `:1701`), `41..49` com `Extra > 0` é extração (`GetFunc.cpp:94`), `42/43/46/48` são armas (`Basedef.cpp:3254-3267`), `44/47` têm exceção de slot (`Server.cpp:1908`, `:2107`) e `5..40` identificam famílias de armadura (`_MSG_UseItem.cpp:1117`); `145..148` não têm leitura no servidor e ficam opacos. Nome vence por `ItemList.Name` (`Basedef.cpp:5741`), não por `Itemname` (o servidor não lê `Itemname`); nome não é chave (488 nomes repetidos em 1.367 slots). O seed `0017` registra a política no cabeçalho e não inventa coluna `unique`/`extra`. Evidência: `docs/specs/formato-itemlist-e-itemname.md` §2.9, §3.4 e §4. |
| `LCLI-07` | Qual é o papel de cada coluna do `InitItem.bin` e o que o enum de valor 0…3 nomeia? | a estrutura, a codificação e a correspondência com os outros arquivos do cliente estão provadas; sem o rótulo do servidor a curadoria não pode nomear coluna nem ligar a linha a personagem, inventário ou mapa | frente `wyd-client` + curadoria do `wyd-db` | **fechada (2026-12-03)** — `STRUCT_INITITEM` (`Basedef.h:1188`) declara `PosX`, `PosY`, `ItemIndex`, `Rotate`; `CreateItem(PosX, PosY, &Item, Rotate, 1)` (`TMSrv/Server.cpp:7961`) cria item de chão. `c0`/`c1` são coordenadas, não índices (a leitura anterior era coincidência de faixa); `c2` é o item; `c3` é a rotação. O ângulo exato de `Rotate` `0…3` fica aberto como detalhe visual, sem bloquear o seed. Evidência em `docs/specs/formato-inititem.md` §5–§6. |

### 2.1 `LCLI-04` — decisão da ferramenta e pendências de execução (2026-11-23)

**Decisão do dono: opção A — ferramenta específica do cliente em `wyd-client/tools/`.** A pasta existe
com a CLI Rust `wyd-captura` implementada em 2026-12-03 e restaurada no workspace em 2026-12-15; as
capturas reais foram executadas em 2026-12-20/21, mas nenhuma foi aceita (sem segunda leitura
independente; `registro-do-cliente.md` §7.3).
A opção B (utilitário compartilhado em `wyd-ops/`) e a C (ferramenta externa sem código versionado)
não foram escolhidas para esta ferramenta.

**Escopo estreito aprovado:** orquestrar a captura específica do cliente e normalizar sua evidência:
configurar o cliente para o `ECAP` ([spec](../wyd-server/docs/specs/endpoint-de-captura.md)), iniciar/parar a sessão,
recortar o frame necessário e produzir a ficha de captura. Não implementa proxy, servidor ou protocolo;
esses componentes permanecem em seus sistemas donos. A ferramenta só captura ambiente controlado,
segue `LPRT-10` e nunca grava bruto com dados de jogador no repositório.

| Opção considerada (registro da comparação) | Onde moraria | Quem aprova / responde | Como evitaria dado de jogador | Trade-offs |
|---|---|---|---|---|
| **A — ferramenta específica do cliente** | `wyd-client/tools/` (artefato executável na raiz do projeto, não em `planejamento-0.1.0/`) | dono de `wyd-client` aprova localização e manutenção; `wyd-protocol` valida que a saída serve ao processo de golden; QA faz a segunda leitura exigida por `LPRT-10` | executar só com conta/personagem de teste sintéticos, contra servidor local ou proxy controlado, sem sessão de produção ou tráfego de terceiros; capturar somente o cenário necessário; se surgir dado real, interromper, não persistir nem versionar o bruto e descartar a captura. Bruto de sessão sintética, quando necessário para a segunda leitura, fica restrito fora do git; no repositório entra apenas frame anonimizado e ficha resumida | alinhada com a responsabilidade de captura do `wyd-client` e pode evoluir com o cliente; cria ferramenta específica e manutenção no sistema cliente |
| **B — utilitário de operação compartilhado** | `wyd-ops/` (subpasta ainda inexistente; alternativa é o dono implementar ferramenta operacional reutilizável) | dono de `wyd-ops` aprova localização e operação; `wyd-client` define o cenário de captura; `wyd-protocol` valida saída e QA faz a segunda leitura | mesmas barreiras da A: exclusivamente sessão sintética em ambiente controlado, sem produção nem terceiros; parar e descartar se aparecer dado real; bruto de teste restrito fora do git, e somente artefato anonimizado revisado pode ser versionado | centraliza dependências e execução operacional; pode misturar captura específica do cliente com infraestrutura comum e tornar `wyd-client` dependente de `wyd-ops` |
| **C — ferramenta externa, sem código no repositório** | instalada apenas na estação/ambiente de pesquisa, fora da árvore versionada | pesquisa registra a ferramenta e versão; dono de `wyd-client` aprova o uso no cenário; `wyd-protocol` e QA conferem evidência conforme `LPRT-10` | configurar a ferramenta para uma sessão sintética em ambiente controlado, sem produção/terceiros; interromper e descartar se aparecer dado real; bruto de teste restrito fora do repositório, sem versioná-lo; revisar e anonimizar antes de produzir o frame versionado | evita criar/manter executável próprio e permite começar com ferramenta disponível; repetibilidade depende de versão/configuração externa, e o projeto não controla seu ciclo de vida |

**Decisões de implementação (D3–D6; todas decididas em 2026-11-23):**

| ID | O que falta decidir | Dono / aprovação |
|---|---|---|
| D3 | **decidido em 2026-11-23:** proxy gravador sobre servidor local controlado; a ferramenta em `wyd-client/tools/` configura e recorta, e o endpoint é operado por `wyd-server`, com conta sintética e sem produção | `wyd-client` + `wyd-protocol`; dono de `wyd-protocol` aprova o contrato de captura. Não bloqueia mais `LPRT-03` nem `LPRT-06` (`LPRT-09` está decidido); endpoint implementado e capturas reais executadas em 2026-12-20/21; falta segunda leitura independente e aceite |
| D4 | **decidido em 2026-11-23: CLI em Rust** em `wyd-client/tools/`, binário próprio, sem runtime Python; exige Cargo próprio ou workspace; não implementa o proxy | dono de `wyd-client`, com arquitetura |
| D5 | **decidido em 2026-11-23:** bruto fora do repositório, acesso restrito e descarte **30 dias após a segunda leitura**; só frame anonimizado e ficha entram no git | QA propõe; dono de `wyd-client` aprova |
| D6 | **decidido em 2026-11-23:** segunda leitura por **QA ou dono do `wyd-protocol`, nunca quem capturou**; a pessoa é nomeada em `LCLI-03` e assina a ficha | QA + arquitetura; registrar junto de `LCLI-03` |

**A1 autorizada em 2026-11-23 (resposta A).** O dono autorizou implementar o peer da opção A com handshake
mínimo local, o `ECAP` e a CLI, e executar a captura A1. A CLI existe desde 2026-12-03 e as capturas reais
foram executadas em 2026-12-20/21 (A1 completa em 2026-12-21, `a1-7662-2026-12-21-01`; `registro-do-cliente.md`
§7.3). `LPRT-03`/`LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro; a segunda leitura
independente e as capturas B/C com seed sintético seguem pendentes. Nenhuma lacuna deste sistema fecha com
a autorização.

**O desenho técnico do ECAP e o peer de A1 estão fora de D3–D6.** D3 continua sendo a decisão de
princípio do proxy gravador local, D4 a CLI Rust, D5 o bruto fora do repositório e D6 a segunda leitura.
O endpoint local, o listener e a gravação estão em
[`endpoint-de-captura.md`](../wyd-server/docs/specs/endpoint-de-captura.md); o peer que completa o
handshake foi decidido em `Q-SRV-5`/`LSRV-05` (C, com quarentena), mas a condição foi reprovada na
medição de 2026-11-23: A1 passa a depender da opção A.

A localização e o dono de `wyd-client/tools/` estão decididos; D3–D6 também estão decididos. O `ECAP`,
o peer de A1 e a CLI `wyd-captura` existem desde 2026-12-03 (a CLI foi restaurada no workspace em
2026-12-15); as capturas reais foram executadas em 2026-12-20/21 (A1 completa em 2026-12-21), e falta a
segunda leitura independente. Em 2026-11-23 o dono escolheu que **QA designado**
assina a segunda leitura e assumiu ele próprio a função: **Lucas Cantarelli** (dono do produto); o dono do
`wyd-protocol` é suplente. `LCLI-03` fechou em 2026-12-16 como decisão de escopo/registro; as capturas reais de 2026-12-20/21 têm
ficha datada, operador e hash (`registro-do-cliente.md` §7.3), mas a segunda leitura independente segue
pendente; `wyd-protocol` valida a conformidade do frame com `LPRT-10`, e uma pessoa diferente de quem
capturou faz a segunda leitura.

**Salvaguardas adotadas para A:** (1) usar apenas conta e personagem de teste, com valores sintéticos;
nunca abrir sessão de produção nem capturar tráfego de terceiros; (2) usar servidor local ou proxy sob
controle da equipe e limitar a captura ao cenário de uma ação, com chat vazio; (3) se surgir dado real,
interromper, não persistir nem versionar o bruto e descartá-lo; se não for possível garantir ambiente
sintético, não capturar; (4) quando necessário à segunda leitura de `LPRT-10`, manter o bruto
exclusivamente fora do repositório, em local restrito a decidir em D5; (5) revisar independentemente
e só versionar frame anonimizado e ficha resumida, sem login, nome, IP, porta ou chat real, conforme
`wyd-protocol/docs/goldens/como-capturar.md` §2 e §6–§7. Anonimizar não substitui prevenção de
captura de sessão real nem autoriza tráfego de produção.

### 2.2 Nomeações de 2026-11-23 — segunda leitura e direitos

| Item | Decisão do dono | Efeito imediato | O que ainda falta |
|---|---|---|---|
| `LCLI-03` | **Lucas Cantarelli** (dono do produto) assina a segunda leitura e **não é o operador**; dono do `wyd-protocol` é suplente; nunca quem capturou (D6) | a lacuna fechou em 2026-12-16 como decisão de escopo/registro; a cadeia de aceite de A1 tem assinante | segunda leitura independente assinada pelo QA nomeado; as capturas reais de 2026-12-20/21 têm operador e hash nas fichas (`registro-do-cliente.md` §7.3) |
| `LCLI-05` | **Lucas Cantarelli** assume a responsabilidade nominal por direitos e mantém a **distribuição congelada**; `Q-IP-3`–`Q-IP-6` decididas; em **2026-12-04** declarou o uso do cliente 7662 autorizado e encerrou o pedido formal; em **2026-12-06** declarou o projeto de estudo/aprendizado sem fins lucrativos, sem apoio jurídico e sem VPS | uso técnico e captura autorizados por decisão do dono; inventário pode seguir sem publicar conteúdo; ambiente local/serviços gratuitos | nada para o uso técnico; publicação/redistribuição de conteúdo continua exigindo decisão específica por artefato; não há evidência documental de terceiro |

`LCLI-03` fechou em 2026-12-16 como decisão de escopo/registro; as capturas reais foram executadas em 2026-12-20/21, mas a ficha com segunda leitura independente segue pendente (contagens atuais: 7 fechadas, 0 bloqueadas; `registro-do-cliente.md` §7.3). `LCLI-05` fechou em
2026-12-04 por decisão de uso do dono, sem evidência documental de terceiro; a distribuição de conteúdo
continua congelada e vale para patch, release, site e qualquer artefato público.

### 2.3 Passos executáveis da frente de direitos (não são lacunas)

Os passos técnicos, com dono e limite, estão em
`docs/specs/propriedade-intelectual-e-distribuicao.md` §9: inventário de metadados (`wyd-client`), pacote
do pedido ao titular (`wyd-client`), lista candidata do patch (`wyd-client` + `wyd-launcher`), usos de
marca/screenshot (`wyd-portal` + `wyd-launcher`) e template do registro de evidência (`wyd-client` +
`wyd-ops`). O inventário item a item está em `docs/specs/inventario-da-arvore.md` e o pacote em
`docs/specs/pedido-ao-titular.md`; ambos existem, o pedido não foi enviado e foi encerrado pela decisão
de 2026-12-04. O pacote fica como registro, não como evidência do titular, e não autoriza
distribuição.

## 3. Medições herdadas (não são lacunas deste registro)

| ID de origem | O que falta medir | Estado lá |
|---|---|---|
| `LPRT-03` | origem da `KeyWord` no handshake | fechada em 2026-12-16 como decisão de escopo/registro (`wyd-protocol/lacunas.md`); captura real operacional pendente |
| `LPRT-06` | encoding e terminador de string | fechada em 2026-12-16 como decisão de escopo/registro (idem); captura real operacional pendente |
| `LPRT-09` | build-alvo e compatibilidade | fechada em 2026-11-23 (`Q-PRT-1`: 7662 + SHA-256); a comparação entre builds segue não medida Refletida em `planejamento-0.1.0/wyd-client/registro-do-cliente.md`. |

`LPRT-03` e `LPRT-06` fecharam no `wyd-protocol` em 2026-12-16 como decisão de escopo/registro, com a
implementação e o e2e do fluxo CPSock; a captura real que o `wyd-client` fornece segue operacional
pendente para golden. `LPRT-09` fechou por decisão de alvo. Duplicar o registro aqui criaria dois
donos para a mesma lacuna.

## 5. Notas da revisão de 2026-12-24 (sem lacuna nova)

- **`LCLI-04` (D4) continua valendo:** a CLI Rust `wyd-captura` em `wyd-client/tools/` é a ferramenta
de captura; a migração Python em
[`docs/planos/migracao-automacao-python.md`](docs/planos/migracao-automacao-python.md) é da
**automação/operação do cliente**, não altera a CLI de captura nem o `ECAP`. O dono aprovou o plano
e as decisões PY-1..PY-12 em 2026-12-24; F1–F5 foram executadas em `wyd-client/automacoes/`
(`pyproject.toml`, `uv.lock`, `.python-version` 3.14.11, `src/wyd_automacao/`, `tests/`, README) e a
F6 (2026-12-24) cortou o `login/fluxo-login.ps1` para o executor Python via `client/executar.sh`
(`WYD_AUTOMACAO_EXECUTOR=ps1` reativa o legado); os demais fluxos seguem nos scripts `client/` até o
corte final. Em 2026-12-24 o modo `sombra` rodou com o cliente real no canal 2 e banco temporario
descartavel: `restart` passou 10/10 (V) e `visibilidade` (4 execucoes, B `admin1`, `teleporte-dev`)
passou `VIS-01`..`VIS-04`, capturas e limpeza, mas `VIS-05` falhou nas 4 (A fora da faixa
`2116..2119 x 2100..2103` ou dialogo aberto sem `result=teleporte`); `VIS-06`..`VIS-08` nao
rodaram e o operador segue necessario no portal/`Confirmar`. Evidencias fora do repo em
`%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f6-sombra-restart-visibilidade-20261224-130132\`;
os `.ps1` legados e `.github/` ficaram intactos.
- **Automação:** `testes-analise.md` §5 registra a investigação do `REC-01ERRO` de 2026-12-21
  (launcher não abriu `WYD` em 25 s; retry de clique com refoco em `Open-WydJogo`, não reexecutado no
  cliente real nesta rodada) e a revisão de 2026-12-24 em `GAP_INVENTORY.md` registra a correção de
  `.vscode` (task de PostgreSQL removida, comentário de `make py-cov` corrigido). A contagem de lacunas segue 7 fechadas e 0 bloqueadas.
- **`Action.speed`** é lacuna do `wyd-server` (`lacunas.md` §41.5), não deste sistema; a opção B
  foi aprovada e implementada lá em 2026-12-24.
---

## 4. Bloco de decisão das lacunas bloqueadas

As linhas `LCLI-02` e `LCLI-03` em §2 fecharam (2026-11-25 e 2026-12-16, esta como escopo/registro);
`LCLI-05` fechou em 2026-12-04 por decisão de uso do dono, sem evidência documental. O que segue é a
proposta da arquitetura, **aceita pelo dono em 2026-11-25 na opção A de cada bloco** (`AGENTS.md` §5,
item 8).

**LCLI-02 — o que o patch entrega.**
- **Dono da decisão:** `wyd-client` + `wyd-launcher`; o formato do pacote é do ADR
  `wyd-docs/docs/sistemas/wyd-launcher/arquitetura/adr/adr-lch-0001-manifesto-canonico-assinado.md`.
- **Pergunta fechada:** quais arquivos o patch do 0.1.0 entrega — `strdef.bin`, assets de dados e/ou
  executável — e como cada um é versionado e verificado?
- **Opções:** (A) **dados + launcher próprio** — `strdef.bin` e assets com SHA-256 no manifesto
  assinado, versão semântica do patch, nenhum binário de terceiro no pacote; custo: o jogador precisa
  da instalação base; (B) **substituir a árvore inteira do cliente** — inclui o executável original;
  custo: pacote grande e redistribuição de binário de terceiro, contra o que `LCLI-05` discute.
- **Recomendação:** A, porque o ADR do manifesto canônico já exige hash por arquivo e o mínimo
  distribuível é o que a distribuição congelada permite.
- **Aceite do dono (2026-11-25):** opção **A** aprovada — dados + launcher próprio, nenhum binário de terceiro no pacote.
- **Executado em 2026-11-25:** lista fechada de três arquivos com hash medido em `registro-do-cliente.md` §5.1, manifesto `patch-1.0.0.json` e verificador em `crates/wyd-launcher` com testes de hash divergente; a linha passou a `fechada`.
- **O que fechou:** lista fechada de arquivos com hash em
  `planejamento-0.1.0/wyd-client/registro-do-cliente.md` §3 e §5, entrada correspondente no manifesto e
  teste do launcher que recusa hash divergente; a linha `LCLI-02` cita os três.

**LCLI-03 — onde mora a ficha de captura.**
- **Dono da decisão:** QA designado + dono do produto; o plano de captura é
  `planejamento-0.1.0/wyd-client/registro-do-cliente.md` §7.
- **Pergunta fechada:** onde a ficha de captura fica registrada, quem assina a segunda leitura e com
  que data e identificador?
- **Opções:** (A) **ficha datada como seção do registro do cliente**, com operador, revisor nominal,
  hash do artefato e link para o golden; custo: o registro cresce a cada captura; (B) **ficha solta em
  cada golden**, sem registro central; custo: perde a trilha única e a segunda leitura não é
  verificável em um lugar.
- **Recomendação:** A, porque §7 já fixa o plano e centralizar mantém a trilha auditável no arquivo que
  já é dono do estado do cliente.
- **Aceite do dono (2026-11-25):** opção **A** aprovada — ficha datada como seção do registro do cliente.
- **Fechamento (2026-12-16):** a linha `LCLI-03` fechou como decisão de escopo/registro com o fluxo
  CPSock de seleção/entrada em cena provado no e2e real; as capturas de 2026-12-20/21 têm ficha datada,
  operador e hash do bruto, mas a segunda leitura independente segue pendente para golden
  (`registro-do-cliente.md` §7.3).

**LCLI-05 — o que pode ser distribuído.**
- **Dono da decisão:** dono do produto (direito e licença) + arquitetura.
- **Pergunta fechada:** o 0.1.0 pode distribuir o binário do cliente, ou só dados e peças próprias, com
  as marcas removidas e qual evidência autoriza cada uso?
- **Opções:** (A) **só dados e peças próprias** — `strdef.bin` e assets derivados, launcher próprio,
  nenhum binário de terceiro e nenhuma marca; custo: o usuário aplica sobre a instalação que já possui;
  (B) **distribuir o binário original com o patch**; custo: redistribuição sem licença registrada e
  exposição do projeto público.
- **Recomendação:** A, porque é a única forma que não depende de licença de terceiro (`H` com `LCLI-05`) e mantém
  `wyd-client/files/` fora do git.
- **Aceite do dono (2026-11-25):** opção **A** aprovada — só dados e peças próprias, distribuição congelada, pedido `Q-IP-1`/`Q-IP-2` aprovado para envio.
- **Decisão do dono (2026-12-04):** o uso técnico do cliente 7662 está autorizado; o pedido formal não
  será enviado. A linha fecha por **decisão de uso**, sem parecer ou evidência documental do titular.
  A distribuição de conteúdo do cliente continua congelada.
- **O que fechou:** decisão registrada na issue #199 e nesta linha; não há parecer, ticket ou resposta do
  titular. A lista de arquivos permitidos e o pacote sem marca continuam sendo requisitos de uma
  distribuição futura, não desta captura.
