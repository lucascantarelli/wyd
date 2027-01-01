# Auditoria de organização definida — D-04 = A

> Pergunta: "quais sistemas já têm organização definida sob o checklist D-04 = A e o que falta em cada um?"
> Público: dono do produto, arquitetura, `wyd-ops` e equipes dos 13 sistemas
> Dono: `wyd-ops` (auditoria); a decisão D-04 é do dono do produto
> Base: `wyd-0.1.0.md` §8.7; `prioridade-do-projeto.md` §0.1; `AGENTS.md` §5
> Revisado em: 2026-11-26

**Estado:** auditoria executada em **2026-11-25**; D-04 = **A** aprovada. **Revisão 2026-11-25 (segunda passada):** os 11 sistemas pendentes receberam a árvore `src/`/`tests/` (`.gitkeep`), `docs/arquitetura/componentes.md`, `docs/planos/plano-de-testes.md`, `docs/specs/requisitos.md` (RF/RNF numerados) e roadmap com DoD; **13 de 13** passam no checklist, com `wyd-ops` ainda com fronteira/contratos pendentes (fechado na quarta passada). **Terceira passada (2026-11-25):** as pastas vazias `wyd-db/prompts/` e `wyd-db/skills/` receberam `.gitkeep`, cada `docs/index.md` passou a alcançar todas as páginas da pasta (0 órfãos medidos), os quatro templates de issue exigem `skill_principal` em lista fechada de nove skills, os índices locais de ADR passaram a `aceito` e os 13 planos de teste declaram CI, cobertura e monitoramento. **Quarta passada (2026-11-26):** `OPS-03.4`/`OPS-03.5` foram formalizados em `ADR-OPS-0011` e no `ADR-OPS-0007` revisado; `OPS-03` fechou. **Quinta passada (2026-11-26):** `OPS-05` fechou com 121 issues e board de 121 itens; resta `OPS-04`. Nenhum código, issue, commit ou deploy foi criado por esta auditoria.

---

## 1. Critério aplicado

O checklist é o de `wyd-0.1.0.md` §8.7. Um sistema só é declarado **organizado** quando tem, no
documento dono:

1. fronteira em uma página: o que faz, o que não faz e o dono de cada exclusão;
2. contratos com forma, direção, erro, timeout e dono;
3. árvore de `src/`, `tests/` e operação — ou ausência justificada de operação própria;
4. requisitos com ID e critério de aceitação verificável;
5. plano de teste com alvos, dado, isolamento e comando;
6. roadmap com DoD executável por issue;
7. dashboard que mede páginas, requisitos, issues e verificação;
8. comando de verificação que falha de verdade.

**Marcas:** `sim` = existe e é verificável; `parcial` = existe incompleto ou só como lista de
próximas páginas; `não` = ausente. O veredito não mede implementação: um sistema organizado ainda
pode ter código vazio, e um sistema implementado (`wyd-docs`) ainda pode reprovar no checklist.

## 2. Resultado por sistema

| Sistema | Fronteira | Contratos | Árvore | RF/RNF | Teste | Roadmap | Verificação | Dashboard | Veredito |
|---|---|---|---|---|---|---|---|---|---|
| `wyd-db` | sim | sim | sim | sim (18/14) | sim | sim (42) | sim | sim | **organizado** |
| `wyd-admin` | sim | sim | sim | sim (15/5) | sim | sim (10) | sim | sim | **organizado** |
| `wyd-portal` | sim | sim | sim | sim (35/10) | sim | sim | sim | sim | **organizado** |
| `wyd-protocol` | sim | sim | sim | sim (6/6) | sim | sim | sim | sim | **organizado** |
| `wyd-net` | sim | sim (6 decididos) | sim | sim (8/6) | sim | sim | sim | sim | **organizado** |
| `wyd-core` | sim | sim | sim | sim (8/6) | sim | sim | sim | sim | **organizado** |
| `wyd-server` | sim | sim | sim | sim (7/6) | sim | sim | sim | sim | **organizado** |
| `wyd-sim` | sim | sim | sim | sim (7/6) | sim | sim | sim | sim | **organizado** |
| `wyd-launcher` | sim | sim | sim | sim (8/5) | sim | sim | sim | sim | **organizado** |
| `wyd-client` | sim | sim | sim | sim (7/5) | sim | sim | sim | sim | **organizado** |
| `wyd-bots` | sim | sim | sim | sim (6/5) | sim | sim | sim | sim | **organizado** |
| `wyd-docs` | sim | sim | sim (site implementado) | sim (7/5) | sim | sim | sim | sim | **organizado** |
| `wyd-ops` | sim | sim | sim | sim (8/7) | sim | sim | parcial | sim | **organizado (verificação parcial; implementação pendente)** |

**Somas:** 13 organizados (12 plenos + `wyd-ops` com verificação parcial e implementação pendente; os
contratos O1–O5 estão aprovados). `wyd-db` e `wyd-admin` seguem como referência do checklist.

## 3. O que falta em cada sistema (fora da organização)

A tabela abaixo não repete o checklist fechado em §2. Ela lista o que ainda falta **depois** do carimbo de organização: captura, medição, implementação ou aprovação. Nenhum item desta tabela reabre o D-04.

| Sistema | O que já existe | O que ainda falta (não é organização) |
|---|---|---|
| `wyd-db` | fronteira, contratos, 18 `RF` + 14 `RNF`, 37 páginas de `src/`, 12 de `tests/`, 42 de roadmap, verificação | `W0`–`W5` e `B0`–`B5` concluídos (`V`, 2026-12-23): 149 `.rs` em `src/`, 40 migrations, 110 tabelas, 7 seeds (`B4` aceito em 2026-12-13), `SCHEMA_VERSION = 40`; sem pendência executável no repositório; `A11`/`A20`/`M21` dependem de captura/titular. |
| `wyd-admin` | fronteira, contrato C4, 15 `RF` + 5 `RNF`, árvore de `src/`/`tests/` em `componentes.md`, plano de testes, 10 fatias com DoD, verificação | `P0`–`P6` concluídos em 2026-12-12 (`V`, 2026-12-19): 127 `.rs` em `src/` (13.756 linhas), 30 arquivos de teste, 0 chamadas `sqlx` em `src/`, nenhum módulo acima de 300 linhas; dependências externas: custódia real/carga de anúncios (`LAC-POR-09`/`LAC-POR-10`) e `G-18`. |
| `wyd-portal` | fronteira, contratos, 33 `RF` + 11 `RNF`, roadmap com fatias, verificação, 9 páginas de `docs/`, árvore e plano de teste na segunda passada | `P0`–`P7` concluídos em 2026-12-12/14 (`V`, 2026-12-18): 19 páginas Next.js, 23 rotas de API, 129 arquivos em `src/`, 22 em `tests/`; clientes HTTP de saída com prazos e teto de corpo desde 2026-12-18 (`lacunas.md`); `G-18` (cash shop) bloqueado por provedor externo/tabelas ausentes; `A20`/`M21` seguem `EXT`; `LAC-POR-09` (agendador de leilão) é operação do `wyd-ops`. |
| `wyd-protocol` | fronteira, 6 contratos de fio, 6 páginas de `docs/`, roadmap de fases, verificação, `RF-PRT`/`RNF-PRT` e árvore na segunda passada | `P0`–`P5` executadas em 2026-12-17 (`V`): 37 `.rs` em `src/` (5833 linhas), 10 `.rs` de teste, 106 testes verdes, 28 layouts; `LPRT-03`/`LPRT-06` fechadas em 2026-12-16 como decisão de escopo/registro; captura A1 e golden seguem evidência operacional pendente. |
| `wyd-net` | fronteira, 7 contratos (6 decididos), 3 páginas, verificação, `RF-NET`/`RNF-NET`, árvore, teste e roadmap na segunda passada | `LNET-01` fechada pela medição em 2026-12-17 (`medicoes-lnet-01-lbot-03.md` §4.6.2); `N3` fechada em 2026-12-17 (portas/aplicação, perfil medido no listener CPSock, recusa tipada, 50 testes verdes e cobertura); `N4` fechada em 2026-12-17 (adaptador Tokio consumido pelo CPSock; revisão da `N4` em 2026-12-18 corrigiu o prazo total do handshake, adicionou testes, ajustou o listener CPSock, aplicou o prazo ocioso medido à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever` e cobriu EOF prematuro em `ler_exato`; a revisão da escrita em 2026-12-18 fechou a isenção da escrita crua (porta só com `escrever_com_timeout`, primitivo único `escrever_na_metade_com_prazo`, `ConexaoTokio::escritor` interno, `EscritorTokio::escrever_com_limite` limitado ao perfil e `SessaoDeRede::escrever` por fase); a revisão no workspace (2026-12-18) fechou a sonda em `Transporte::escrever_com_timeout`/`ler_com_timeout` com `timeout_handshake_ms` e `sondar_caminho` para `/ready`, removeu a escrita crua dos testes da sonda e de `tests/adaptador_tokio.rs` e confirmou `cargo check -p wyd-net -p wyd-server -p wyd-admin --all-targets` = 0; 78 testes verdes no estado atual, 35 `.rs`/2775 linhas/89 funções públicas, cobertura remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções e loopback na §4.6.4); `N5` fechada em 2026-12-17 (guarda de importação/300 linhas em `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs`, 68 testes na `N5` e 78 no estado atual e cobertura da N5 de 2026-12-17); a revisão da N3 do `wyd-net` (2026-12-17) fechou o recuo de aceite do listener CPSock e a prova real de liberação de vaga/cota em `cpsock/testes_rede.rs` (10 testes), com `ConexoesPorIp` delegando a `RegistroDeConexoes` e aliases de timeout derivados de `PerfilDeRede`; plano `N0`–`N5` concluído e sem próximo item executável desbloqueado. |
| `wyd-core` | fronteira, 6 contratos (C4 decidida), 4 páginas, verificação, `RF-CORE`/`RNF-CORE`, árvore, teste e roadmap na segunda passada | `C0`–`C4`, `C6` e `Q-CORE-5`/`LCORE-22` concluídos (`V`, 2026-12-17): 57 `.rs` em `src/` (2715 linhas), 8 testes, 68 verdes; `C5` segue bloqueada por captura A1/catálogo de mapas; catálogo funcional completo em descoberta. |
| `wyd-server` | fronteira, 7 contratos, 4 páginas, spec do ECAP, verificação, `RF-SRV`/`RNF-SRV`, árvore, teste e roadmap na segunda passada | `R0`–`R7` concluídos; login CPSock real, seleção/entrada em cena, persistência de sessão/personagem e movimento (`LSIM-09`) implementados (`V`, 2026-12-17: 132 `.rs`, 281 testes sem `pg`/295 com `pg`, 73 de sistema db em PG17; sonda UDP do CPSock de produção ativa com `8281/udp`/`8282/udp` no Compose e teste em `cpsock/testes_rede.rs` (10 no módulo, com recuo de aceite e liberação de vaga/cota na revisão da N3); `/serv00.htm` publicado em `127.0.0.1:80` e canal 2 no alias `127.0.0.2:8281` TCP+UDP no Compose de dev, com contrato em `monitoramento.rs` e e2e `/serv00.htm`; `lacunas.md` §22/§23); ECAP/peer implementados; captura A1 e golden seguem evidência operacional pendente; `F-chat`/C e party pendentes. |
| `wyd-sim` | fronteira, 4 contratos, 3 páginas, verificação, `RF-SIM`/`RNF-SIM`, árvore, teste e roadmap na segunda passada | `S0`–`S5` concluídas em 2026-12-17 (`V`): 36 `.rs` em `src/` (1321 linhas), 70 testes verdes, 39 vetores em 5 fórmulas (`damage`, `accuracy`, `drop`, `economy`, `movement`); `G-16`/`G-17`/`G-20` seguem fora do plano de camadas e dependem de captura/conteúdo. |
| `wyd-launcher` | fronteira, 6 contratos (4 decididos), 3 páginas, verificação, `RF-LCH`/`RNF-LCH`, árvore, teste e roadmap na segunda passada | `L0`–`L6` e `U1`–`U4`/`U6` concluídos (`V`, 2026-12-17: 158 testes + 58 da UI, 68 `.rs` no launcher e 13 na UI); `U5` bloqueado por Windows/MSVC/WebView2; `LLCH-04` (instalador NSIS + updater) pendente. |
| `wyd-client` | fronteira, 5 contratos, 5 páginas, inventário e registro medidos, verificação, `RF-CLI`/`RNF-CLI`, árvore, teste e roadmap na segunda passada | `LCLI-01`–`LCLI-07` fechadas (7 fechadas, 0 bloqueadas; `V`, 2026-12-17); CLI `wyd-captura` implementada em `wyd-client/tools/` (51 testes; guarda de `--client-dir` já adaptado ou compartilhado entre duas sessões abertas e cliente TCP de controle com prazos e erro tipificado desde 2026-12-18) e ECAP/peer no `wyd-server`; captura A1, ficha e segunda leitura seguem evidência operacional pendente; distribuição congelada. |
| `wyd-bots` | fronteira, 5 contratos (B1–B5), 3 páginas, verificação, `RF-BOT`/`RNF-BOT`, árvore, teste e roadmap na segunda passada | `B0`–`B6` aplicadas em 2026-12-15/16 (`V`, 2026-12-17: 35 `.rs`, 68 testes verdes); `LBOT-05` bloqueada para combate/skill/item/trade/quest/morte/canal (`H`); `LBOT-03` (escada de jogo) pendente de `LPRT-03`/EPROD em `docs/planos/medicoes-lnet-01-lbot-03.md`. |
| `wyd-docs` | site implementado, contratos, verificação de build/publicação, 5 páginas de `docs/`, `RF-DOC`/`RNF-DOC`, teste e roadmap na segunda passada | Aceite editorial e publicação contínua; nenhum deploy novo. |
| `wyd-ops` | dashboard, `RF-OPS`/`RNF-OPS`, plano de teste, roadmap, árvore e verificação na segunda passada | Contratos O1–O5 aprovados (O4 em `ADR-OPS-0011`, O5 no `ADR-OPS-0007` revisado); CI, imagem, ambiente, monitoramento, segredo e deploy não implementados; `Q-OPS-2` não aplicado; `OPS-05` fechou com 121 itens no board. Ver `docs/lacunas.md`. |

## 4. O que a aprovação de D-04 = A muda

- **Muda o critério, não o estado:** “organizado” passa a ser um resultado auditável de planejamento,
  não sinônimo de “sistema aberto”. `wyd-db` e `wyd-admin` são o molde; os outros **11** receberam o
  carimbo na segunda passada (§2) e o que resta em cada um, fora da organização, está em §3.
- **Não autoriza código:** a árvore de `src/`/`tests/` é planejada antes do primeiro arquivo, mas a
  implementação continua subordinada à página `aceita` e à verificação do sistema (`AGENTS.md` §5, item 1).
- **Não muda D-01:** o foco continua finalizar o `wyd-db`. A auditoria só define o padrão que os
  outros sistemas devem cumprir quando forem trabalhados; não abre 11 frentes em paralelo.
- **Não muda D-02:** cobertura informativa no `ci.yml` e segurança bloqueante continuam como estão.
- **Dá destino ao que estava aberto:** os **11** sistemas agora têm uma lista explícita do que falta;
  a próxima decisão é de prioridade (qual sistema auditar primeiro), não de critério. Os contratos
  O1–O5 do `wyd-ops` estão aprovados; o que resta é implementação e `OPS-04`/`OPS-05`.

## 5. Próximos passos por sistema (depois da organização)

| Ordem sugerida | Sistema | Ação | Por que primeiro |
|---:|---|---|---|
| 1 | `wyd-db` | fechar o aceite editorial dos 108 atos e revisar os seeds bloqueados | é o piloto e o foco D-01 |
| 2 | `wyd-server`/`wyd-protocol` | executar a captura A1 e o golden (`LPRT-03`/`LPRT-06` fechadas como escopo/registro; `ECAP`/peer implementados em 2026-12-16/17) | destrava a prova de fio e o runtime |
| 3 | `wyd-net`/`wyd-bots` | medição `LNET-01` concluída em 2026-12-17; resta a escada de jogo de `LBOT-03` (`LPRT-03`/EPROD) | `N0`–`N5` concluídos; falta a medição de jogo |
| 4 | `wyd-core`/`wyd-sim` | `C5` bloqueada por captura/catálogo de mapas; `S0`–`S5` concluídas com fórmulas/fixtures (39 vetores) | a onda jogável depende do catálogo e da captura |
| 5 | `wyd-portal`/`wyd-admin`/`wyd-launcher`/`wyd-client` | `P0`–`P7`/`P0`–`P6` concluídos; faltam release/instalador (`LLCH-04`) e captura A1; respeitar direitos | são frentes de produto e distribuição |
| 6 | `wyd-docs`/`wyd-ops` | aceite editorial, aplicação de `OPS-04` — O1–O5 e o board (`OPS-05`) já estão fechados | são processos; não bloqueiam a onda jogável, mas fecham operação e publicação |

## 6. Como reproduzir a medição

```bash
# 1. páginas, cabeçalhos e sistemas
find planejamento-0.1.0 -maxdepth 2 -name '*-0.1.0.md' | sort
grep -rl '^> Pergunta:' planejamento-0.1.0 --include='*.md' | wc -l

# 2. requisitos por sistema (o número do quadro)
grep -rhoE 'RF-[A-Z]+-[0-9]{3}' planejamento-0.1.0/<sistema> | sort -u | wc -l
grep -rhoE 'RNF-[A-Z]+-[0-9]{3}' planejamento-0.1.0/<sistema> | sort -u | wc -l

# 3. árvore e teste
find planejamento-0.1.0/<sistema> -maxdepth 2 -type d \( -name src -o -name tests -o -name roadmap \)
find planejamento-0.1.0/<sistema> -iname '*plano*teste*' -o -iname '*testes*'

# 4. verificação do sistema e site
make doc-build
```

## 7. O que esta auditoria não decide

- Não aceita página, não abre issue e não cria código.
- Não escolhe qual frente vem primeiro; isso é prioridade do dono (D-01 continua `wyd-db`; D-06 = A foi decidida em 2026-11-25, com a frente `wyd-db`).
- Não fecha `LPRT-03`, `LPRT-06`, `LCLI-03`, `LCLI-05`, `LNET-01`, `LBOT-03`, `A11`, `A20` ou `M21`.
- Não substitui o checklist de `wyd-0.1.0.md` §8.7 nem a decisão D-04 em
  `prioridade-do-projeto.md` §0.1.

## 8. O que resta nas nove pendências bloqueadas (2026-11-25)

Esta seção foi reformulada contra os ledgers e o briefing: **não há aqui aprovação a repetir**. A1 foi
autorizada em 2026-11-23 e as políticas das dez linhas originais foram aceitas em 2026-11-25, na opção A
de cada bloco; `LCLI-02` tinha decisão de conteúdo (`Q-CLI-2`) e `LCLI-05` tem decisão de escopo, com o
pedido de direitos aprovado para envio. Em 2026-11-25 a execução avançou o que não dependia de terceiro:
uma linha fechou (§8.1) e duas foram provadas bloqueadas por artefato inexistente (§8.2). Restam nove
pendências: execução (§8.3), ato do dono que não é pergunta de desenho (§8.4), dependência de terceiro
(§8.5) e a única escolha real desta auditoria (§8.6).

### 8.1 Fechado em 2026-11-25 — `LCLI-02`

O patch da `0.1.0` está decidido e verificado: a lista fechada tem **três arquivos de tabela de
strings** com tamanho e `sha256` medidos (`wyd-client/registro-do-cliente.md` §5.1), a entrada existe em
`wyd-launcher/docs/specs/patch-1.0.0.json` no formato do `ADR-LCH-0001` e o verificador está em
`crates/wyd-launcher` (`src/manifest.rs`, `src/verify.rs`), com testes de hash divergente, tamanho
divergente e arquivo ausente (`tests/manifesto.rs`) e um teste que confere o manifesto real contra a
árvore local (`tests/patch_1_0_0.rs`). Nenhum binário de terceiro entra no pacote. A linha está
`fechada` em `wyd-client/lacunas.md` §2; a **distribuição continua congelada** por `LCLI-05`, porque a
lista é metadado e a evidência do titular ainda não existe.

### 8.2 Bloqueado por artefato que não existe — `LPRT-03` e `LPRT-06`

Tentei executar as duas capturas e o ambiente não as comporta; o bloqueio está medido, não suposto:

- o procedimento (`wyd-protocol/docs/goldens/como-capturar.md` §2, regra 8) exige `ECAP` + `PEER-A1`
  locais, e nenhum dos dois existe — `crates/wyd-server`, `crates/wyd-protocol` e `crates/wyd-net`
  contêm só `.gitkeep` (0 `Cargo.toml`, 0 `src`) e `wyd-client/tools/` não existe — estado medido em
  2026-11-25; em 2026-11-29 os três crates têm `Cargo.toml` e esqueleto, e nenhum tem `ECAP` nem `PEER-A1`
  (o bloqueio de §8.2 segue de pé, por ausência de endpoint operado);
- sem endpoint operado, o cliente 7662 não tem para onde conectar: captura de handshake exige um peer do
  outro lado do socket, e é justamente o handshake que se quer medir (`registro-do-cliente.md` §7);
- `LPRT-06` depende do mesmo endpoint mais um personagem sintético criado em servidor, que também não
  existe.

Nenhuma medição foi inventada nem reaproveitada de número antigo naquele marco. **Atualização
(2026-12-17):** o `ECAP`, o peer A1 e a CLI `wyd-captura` foram implementados; `LPRT-03`, `LPRT-06` e
`LCLI-03` fecharam em 2026-12-16 como decisão de escopo/registro; a captura A1, o golden e a segunda
leitura seguem evidência operacional pendente. **Quem destrava:** o operador executa a captura A1 e o QA
designado faz a segunda leitura.

### 8.3 Execução pendente — decisão dada, falta o artefato

| Linha | O que já está decidido (data) | Artefato que falta | Quem executa |
|---|---|---|---|
| `A11` | ASCII estrito `[A-Za-z0-9_]` em 1–16 bytes (2026-11-25) | captura `G-LOGIN` com acento, segunda leitura, golden, `CHECK` no DDL e teste de borda | `wyd-server` + `wyd-client`, no mesmo `ECAP` de §8.2 |
| `LNET-01` | `Q-NET-1` = A em `ADR-NET-0001` (aceito) e execução autorizada em 2026-11-25 | medição concluída em 2026-12-17 (`medicoes-lnet-01-lbot-03.md` §4.6.2); `N3` aplicou o perfil medido no listener CPSock e o teste de recusa por motivo em 2026-12-17; `N4` fechou o adaptador Tokio consumido pelo CPSock em 2026-12-17 (§4.6.4); `N5` fechou a guarda de importação/300 linhas em 2026-12-17 (§5 do plano; 68 testes na `N5` e 78 no estado atual após as revisões em 2026-12-18 e cobertura remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções); plano concluído e sem próximo item executável desbloqueado | QA + `wyd-ops`/`wyd-net` |
| `LBOT-03` | `Q-BOT-3` = A e execução autorizada em 2026-11-25 | esqueleto dos bots, execução datada e job de CI que reprova abaixo do congelado | QA + `wyd-ops`/`wyd-bots` |
| `A20` | MFA obrigatório para staff antes de publicar (2026-11-18, reafirmado em 2026-11-25); segue `externa` | ADR de segurança do portal, fluxo de inscrição/recuperação e teste que recusa staff sem segundo fator | `wyd-portal` |
| `M21` | fechar por fatia, rota a rota (2026-11-25); segue `externa` | telas do portal (`rotas-e-permissoes.md`) com E2E verde e relatório de execução | `wyd-portal` |

Em 2026-12-17 `LNET-01` foi medida em loopback no Compose (stack isolada, sem depender do ambiente
efêmero de `OPS-03.1`) e fechou; a `N3` aplicou os tetos no listener CPSock do `wyd-server` com recusa
tipada por motivo, cobertura das unidades novas e verificação em loopback na §4.6.3 da medição; a `N4`
colocou TCP/tasks/timeouts em `adaptador/tokio` e passou o listener CPSock a consumir `ListenerTokio`/
`ConexaoDeRede` sem duplicar o perfil; a revisão da `N4` (2026-12-18) corrigiu o prazo total do handshake,
adicionou testes de handshake lento e de serialização de escritores concorrentes, reordenou a criação de
runtime/listener no CPSock, trocou `key_word` para `Acquire`/`Release`, aplicou o prazo ocioso medido à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever` e cobriu EOF prematuro em `ler_exato`; a revisão da escrita (2026-12-18) tornou `ConexaoTokio::escritor` interno, unificou a escrita no primitivo `escrever_na_metade_com_prazo` e cobriu o bloqueio em socket real com prazo de 50 ms e falha em <1 s; a sonda passou a usar `Transporte` com `timeout_handshake_ms` e `sondar_caminho` para `/ready`, e `cargo check -p wyd-net -p wyd-server -p wyd-admin --all-targets` = 0; a suíte tem 78 testes verdes
(29 lib, 17 `adaptador_tokio`, 12 integração, 10 rede, 4 sessão, 1 carga), `src/` tem 35 `.rs`/2775 linhas/89 funções públicas (maior `adaptador/tokio/servidor.rs`, 273), `tests/` tem 7 `.rs`/2679 linhas e
a cobertura `llvm-cov` foi remedida em 2026-12-18 (91,12% linhas/91,54% regiões); a
`N5` fechou em 2026-12-17 com `tests/qualidade/guardas.rs` (5 testes) + `tests/qualidade/guardas/regras.rs`, 68 testes na `N5`
e 78 no estado atual, e o plano de camadas do `wyd-net` está concluído sem próximo item executável
desbloqueado na fila. A
escada de jogo de `LBOT-03` segue pendente de `LPRT-03`/EPROD. As outras linhas não esperam aprovação
nenhuma.

### 8.4 Ato do dono — não é pergunta de desenho

| Ato | Por que não é escolha | Onde está |
|---|---|---|
| nomear o operador da primeira ficha de captura (`LCLI-03`) | a cadeia de aceite já está decidida — revisor **Lucas Cantarelli**, operador distinto — e `LCLI-03` fechou como escopo/registro em 2026-12-16; falta o nome do operador na ficha e executar a captura A1 (`ECAP`/peer já implementados) | `wyd-client/lacunas.md` §4 |
| enviar o pedido ao titular (`Q-IP-1`/`Q-IP-2`, `LCLI-05`) | o pedido está redigido e aprovado para envio; falta confirmar signatário e abrir o ticket | `wyd-client/docs/specs/pedido-ao-titular.md` §7 |

### 8.5 Dependência de terceiro

- **Resposta do titular** (`Q-IP-1`/`Q-IP-2`): única saída de `LCLI-05`; sem ela não existe o parecer
  datado de `registro-do-cliente.md` §6 e a distribuição continua congelada.
- **`ECAP`/`PEER-A1`**: não é terceiro; foram implementados em 2026-12-16 e são pré-requisito das
  capturas de §8.2 e da ficha de `LCLI-03` (fechada como escopo/registro).

### 8.6 A escolha real do dono nesta auditoria

1. **Qual frente vem depois do `wyd-db` (`D-06`)?** Recomendação: implementar o `ECAP`/peer e concluir
   as capturas de §8.2, que destravam mais sistemas por esforço. Impacto: define a ordem das ondas; não
   fecha lacuna por si.

As demais decisões de dono do projeto (`OPS-04`, `OPS-05`, `D-06` e a `Q-SEP-1`) não pertencem a
esta auditoria; seu estado está na
pauta em `checklist-aceite-donos.md`. `Q-SERIE-1` = B foi implementada e provada como ciclo SQL
em PG17, `Q-SEP-1` = A′ renomeou os 28 nomes e `CAP-37` foi fechada por `runner_pg` no mesmo dia.

---

## 9. Decisão registrada — cobertura do classificador de citações (2026-11-25)

**DEC-CIT-01.** Não é ADR: não muda schema, fronteira nem operação; fica no documento dono, com ID
(`AGENTS.md` §7, Etapa 3).

**Contexto.** O classificador de citações (ferramenta de medição, fora do repositório) nasceu lendo
backticks e caminhos com `/`. Duas classes ficaram declaradas em prosa sem medição: caminho **sem
extensão** (`Makefile`, `Dockerfile`) e nome **não-ASCII** (`grão.json`); **não existe** nenhum
desses arquivos no repositório — são o vocabulário da ferramenta, não artefatos do projeto.

**Medição (V, 2026-11-25).** Fixture descartável com 18 defeitos — 10 de nome sem extensão em prosa,
tabela, lista, blockquote, ADR, `AGENTS.md`, `.agents/`, `SKILL.md` e cerca; 8 de nome não-ASCII nos
mesmos contextos — mais 3 controles que declaram a ausência. Antes do ajuste: **0/18 (0 %)**. Depois:
**18/18 (100 %)**, controles **3/3** não acusados. Revalidação dos quatro conjuntos anteriores, todos
em 100 %: 5 citações antigas (overlay `DEMO`), 10 defeitos da passagem anterior, fixture de
links/HTML/prosa com `/` (11/11) e fixture de caminhos nus sem `/` (13/13, já com um nome
não-ASCII entre os defeitos).

**Decisão.** (a) Nome sem extensão é extraído por **lista fechada** — `Makefile`, `Dockerfile*`,
`LICENSE`/`LICENCE`, `CODEOWNERS`, `Jenkinsfile`, `Procfile`, `Gemfile`, `Rakefile`, `Justfile`,
`rust-toolchain`, `.gitignore`, `.dockerignore`, `.editorconfig`, `.gitattributes`, `.mailmap` — nunca
por heurística de maiúscula, que acusaria nome próprio do texto. (b) Nome não-ASCII passa a ser
extraído como qualquer outro, com `\p{L}` na fronteira do token.

**Medição da forma `arquivo.md` sem barra (V, 2026-11-25).** Extraídas **146 citações** nessa forma
nos 613 documentos; **135 resolvem**, **11 estão declaradas** (com nota no próprio local) e **0 são acusadas**. Discriminador lexical de "exemplo de nome" (`exemplo`/`ilustra`/
`nome do arquivo`) encontraria **0 linhas** e foi **recusado**: esconderia citação real introduzida
por "por exemplo, ver …". Os exemplos de nome que existem hoje são resolvidos por outra via — série
placeholder (`0001-….md`), exemplo de sintaxe de link dentro de code span e nota de ausência.

**Custo medido.** Varredura do repositório: **124 menções** a nome sem extensão em documento; **0
acusações** — todas resolvem (`LICENSE` na raiz; `Makefile` e `Dockerfile.*` existem só em
`referência do jogo`, contados como existentes pela resolução por basename) ou estão declaradas; nome
não-ASCII citado: **0**. Nome sem extensão **fora da lista** não é extraído: medido **caso** hoje,
e é o limite conhecido desta decisão — acrescentar nome novo à lista é uma linha no classificador,
não muda documento.

## 10. Nova medição de organização (2026-12-07)

**Medido por execução, depois da última edição do turno.** `make layout` classifica **1434 arquivos**
com **0 desvio**; `make doc-build` exit 0; `cargo fmt --all -- --check` limpo; `verificação caminhos`
confere **2515 citações** (2454 resolvidas, 49 declaradas ausentes, 12 isentas por data, 0
reprovada); `verificação links` sobre o site montado por `make docs-build` (305 páginas) confere **306
páginas** e **305 fontes**, exit 0.

**Passe de organização seguinte (mesmo dia).** `make layout` passa a classificar **1432 arquivos**,
ainda com **0 desvio**: saíram dois `.gitkeep` que só reservavam pasta e cuja pasta já tinha conteúdo —
`planejamento-0.1.0/wyd-db/docs/specs/estados/` (5 páginas) e `.../fluxos/` (6 páginas). O
`wyd-client/tools/.gitkeep` **não** saiu: o `layout` o reserva e `ORG-Q5` continua aberta na pauta para
decidir a remoção. Citação de `git ls-files wyd-client` corrigida de 1 para **6** arquivos da CLI em
quatro páginas do `wyd-client` (a CLI existe desde `#341`; a contagem era de 2026-11-29).

**Artefatos removidos (saída de build dentro da árvore de código).** Nove `target/` de crate e o de
`referência do jogo` existiam fora do `target/` do workspace, com `llvm-cov-target/*.profraw`, `ci.log`,
`verificação.log`, `disk-map.txt` e capturas de tela. A regra que os proíbe é o `.gitignore`
(`**/target/`) e `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2.4: saída de build
não mora na pasta de código. Também saíram `.tmp/` (vazio) e `.ruff_cache/`.

**Cobertura dos links.** `planejamento-0.1.0/` **não é publicado** (decisão `LPDOC-08`), então
`verificação links`, que varre `site/**/*.html`, não alcança página de planejamento; quem as mede é
`verificação caminhos`. Os 20 grupos `G-01`–`G-20` do catálogo passaram a ser citados como caminho em
crase — o formato que `caminhos` confere. Prova negativa e positiva: com 17 caminhos errados de
propósito, `caminhos` reprovou as 17 citações do catálogo (exit 1); corrigidos, exit 0 com as 20
resolvidas.

**Defeito do verificador corrigido.** `links.run` devolvia PASS com zero páginas (site ausente), medindo nada. A guarda em `make doc-build` reprova quando o site não é montado.

**Fechado em 2026-12-14 (decisão do dono).** `Q-4` de
`planejamento-0.1.0/checklist-aceite-donos.md` §4: os 12 módulos reserva de uma linha
(`events`, `persistence`, `observability` e `validation` no `wyd-core`; `economy`, `movement` e
`fixtures` no `wyd-sim`; `reconnect`/`routing`, `auth`/`config` e `environment` nos demais) foram
decididos — core A, net B, server A, sim A e bots A —, e cada plano dono registra a resposta na §8.1;
a execução fica na fase `0` de cada sistema.

**Execução em 2026-12-15 (`V`).** `N0` do `wyd-net` (remoção de `reconnect`/`routing`), `C0` do
`wyd-core` (portas/adaptadores de eventos e persistência, remoção de `observability`/`validation`),
`S0` do `wyd-sim` (remoção de `economy`/`movement`/`fixtures` de produção; auxiliares em `tests/comum/`)
e `B0` do `wyd-bots` (`environment` como porta/adaptador local) foram aplicadas e testadas; os
marcadores de uma linha dos quatro sistemas saíram do código.
