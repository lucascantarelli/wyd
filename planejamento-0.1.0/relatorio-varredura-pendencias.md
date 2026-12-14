# Varredura de pendências — módulos de uma linha (2026-12-14)

> Pergunta: "resta alguma pendência aberta sobre os módulos de uma linha nos oito planos e nos documentos de topo?"
> Público: donos dos oito sistemas, arquitetura e QA
> Dono: arquitetura (consolidação) — cada decisão é do dono citado na §8.1 do plano
> Base: os oito planos de camadas; [checklist](checklist-aceite-donos.md); [GAP_INVENTORY](GAP_INVENTORY.md)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Relatório de leitura; nenhum gate, teste, build ou commit rodou.

Escopo: `planejamento-0.1.0/wyd-core`, `wyd-net`, `wyd-protocol`, `wyd-server`, `wyd-sim`, `wyd-bots`, `wyd-launcher` e os `.md` da raiz de `planejamento-0.1.0`. `wyd-db`, `wyd-admin` e `wyd-portal` não foram lidos nem alterados.

## 1. Comandos exatos

```bash
cd planejamento-0.1.0
F="wyd-core wyd-net wyd-protocol wyd-server wyd-sim wyd-bots wyd-launcher \n   GAP_INVENTORY.md checklist-aceite-donos.md \n   matriz-de-contratos-entre-os-oito-planos.md revisao-dos-oito-planos.md \n   status-planejamento.md caminho-critico-das-decisoes.md wyd-0.1.0.md"

grep -rn -B3 -A3 -E "abert|pendent|question|reservad|a definir|TBD|implementar ou remover|decidir|decid|sem decid|por decid|Q-|LSIM-|ADR-" \n  --include="*.md" $F > /tmp/ii_full.txt

grep -rnE "abert|pendent|question|reservad|a definir|TBD|implementar ou remover|decidir|decid|sem decid|por decid|Q-|LSIM-|ADR-" \n  --include="*.md" $F > /tmp/m.txt

for n in events persistence reconnect routing config auth economy movement environment; do
  grep -rn -B3 -A3 -E "($n)" --include="*.md" $F
done
```

## 2. Linhas de match com `Q-`/`LSIM-`/`ADR-` e/ou nome de módulo

Cada linha em `arquivo:linha`, com classe e justificativa. Classe: (a) já decidido e coerente com 2026-12-14; (b) neutro/não-decisório; (c) ainda aberto.

| # | arquivo:linha | classe | justificativa | trecho |
|---|---|---|---|---|
| 1 | `wyd-core/docs/proposta-decisoes-core.md:19` | (b) | referência/histórico neutro | `estado e a porta C4 estão em `wyd-core-0.1.0.md` §3.2. **Não fecha:** a implementação da fórmula e da aritmética decididas (`LSIM-01` e `LSIM-04`, 2026-11-23),` |
| 2 | `wyd-core/docs/proposta-decisoes-core.md:45` | (b) | referência/histórico neutro | `### Q-CORE-1 — Qual é o escopo funcional da 0.1.0 sem inventar catálogo?` |
| 3 | `wyd-core/docs/proposta-decisoes-core.md:69` | (b) | referência/histórico neutro | `### Q-CORE-2 — O que é memória, o que é durável e com que frequência se grava?` |
| 4 | `wyd-core/docs/proposta-decisoes-core.md:94` | (b) | referência/histórico neutro | `### Q-CORE-3 — Onde termina a regra do `core` e começa a fórmula do `sim`?` |
| 5 | `wyd-core/docs/proposta-decisoes-core.md:107` | (b) | referência/histórico neutro | `sessão, repositório, `Clock`, `Rng` ou I/O; (2) cada fórmula tem vetor de entrada/saída (`LSIM-03`), cujo` |
| 6 | `wyd-core/docs/proposta-decisoes-core.md:108` | (b) | pendência de execução/captura, não de decisão | `local/formato foi decidido em 2026-11-23 (`Q-SIM-3` = A), mas cujas fixtures ainda não foram implementadas;` |
| 7 | `wyd-core/docs/proposta-decisoes-core.md:111` | (b) | referência/histórico neutro | `deslocamento puro. A fórmula concreta está decidida em `LSIM-01` (`Q-SIM-1` = A) e a aritmética em `LSIM-04`` |
| 8 | `wyd-core/docs/proposta-decisoes-core.md:112` | (b) | referência/histórico neutro | `(`Q-SIM-4` = A), ambas em 2026-11-23.` |
| 9 | `wyd-core/docs/proposta-decisoes-core.md:117` | (b) | referência/histórico neutro | `### Q-CORE-4 — Como o core lê e grava sem SQL, e o que é transacional?` |
| 10 | `wyd-core/docs/proposta-decisoes-core.md:151` | (b) | referência/histórico neutro | `/ `LCORE-01` / `Q-CORE-1` / fechada (A, 2026-11-23) /` |
| 11 | `wyd-core/docs/proposta-decisoes-core.md:152` | (b) | referência/histórico neutro | `/ `LCORE-02` / `Q-CORE-2` / fechada (A, 2026-11-23; checkpoint no release, sem snapshot periódico na primeira fatia) /` |
| 12 | `wyd-core/docs/proposta-decisoes-core.md:153` | (b) | referência/histórico neutro | `/ `LCORE-03` / `Q-CORE-3` / fechada (regra de 2026-11-23) /` |
| 13 | `wyd-core/docs/proposta-decisoes-core.md:154` | (b) | referência/histórico neutro | `/ `LCORE-04` / `Q-CORE-4` / fechada (A, recorte C4, 2026-11-23) /` |
| 14 | `wyd-core/docs/proposta-decisoes-core.md:163` | (b) | referência/histórico neutro | `/ `Q-CORE-1` / `LCORE-01` / A — 0.1.0 = catálogo completo; primeiro domínio = entrada na cena /` |
| 15 | `wyd-core/docs/proposta-decisoes-core.md:164` | (b) | referência/histórico neutro | `/ `Q-CORE-2` / `LCORE-02` / A — crítico antes do ack; posição no release, sem periódico na primeira fatia; memória derivada /` |
| 16 | `wyd-core/docs/proposta-decisoes-core.md:165` | (b) | referência/histórico neutro | `/ `Q-CORE-3` / `LCORE-03` / Regra — sim puro; core dono do estado/decisão/RNG/aplicação /` |
| 17 | `wyd-core/docs/proposta-decisoes-core.md:166` | (b) | referência/histórico neutro | `/ `Q-CORE-4` / `LCORE-04` / A — C4 única com `load_session`, `load_character` e `commit(UoW)`; `wyd-db` dono da transação /` |
| 18 | `wyd-core/docs/specs/funcionalidades/g-17-gema-e-refino.md:6` | (b) | referência/histórico neutro | `> Base: `planejamento-0.1.0/wyd-sim/lacunas.md` (`LSIM-06`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3` |
| 19 | `wyd-core/docs/specs/funcionalidades/g-17-gema-e-refino.md:9` | (b) | referência/histórico neutro | `**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LSIM-06`); sem código.` |
| 20 | `wyd-core/docs/specs/funcionalidades/g-17-gema-e-refino.md:67` | (b) | referência/histórico neutro | `- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-sim/lacunas.md` (`LSIM-06`)` |
| 21 | `wyd-core/docs/specs/funcionalidades/g-16-forja-e-crafting.md:6` | (b) | referência/histórico neutro | `> Base: `planejamento-0.1.0/wyd-sim/lacunas.md` (`LSIM-05`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3` |
| 22 | `wyd-core/docs/specs/funcionalidades/g-16-forja-e-crafting.md:9` | (b) | referência/histórico neutro | `**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LSIM-05`); sem código. Sem` |
| 23 | `wyd-core/docs/specs/funcionalidades/g-16-forja-e-crafting.md:16` | (b) | referência/histórico neutro | `base; coeficiente vindo do conteúdo com `formula_version` (`LSIM-02`); fixture com seed fixa.` |
| 24 | `wyd-core/docs/specs/funcionalidades/g-16-forja-e-crafting.md:69` | (b) | referência/histórico neutro | `- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-sim/lacunas.md` (`LSIM-05`)` |
| 25 | `wyd-core/docs/specs/requisitos.md:29` | (b) | referência/histórico neutro | `- **Contrato:** `LCORE-03`, `LSIM-01`.` |
| 26 | `wyd-core/docs/planos/duplicacao-da-formula-de-dano.md:35` | (b) | referência/histórico neutro | `defeito" e que o `ADR-0029` do legado fechou (`H`).` |
| 27 | `wyd-core/docs/planos/duplicacao-da-formula-de-dano.md:46` | (b) | referência/histórico neutro | `/ Aritmética duplicada / `Bps` (com `ZERO`, `FULL`, `new`, `from_percent`, `apply`, `clamp`, `raw`) e `mul_bps` também no `core`; o `sim` já tem `arithmetic` (`LSIM-04`) / `crates/wyd-sim/src/ar...` |
| 28 | `wyd-core/docs/planos/duplicacao-da-formula-de-dano.md:58` | (b) | referência/histórico neutro | `aritmética versionada (`LSIM-04`); o `core` tem uma cópia **sem** `div_round` e sem versão de fórmula.` |
| 29 | `wyd-core/docs/planos/duplicacao-da-formula-de-dano.md:88` | (b) | referência/histórico neutro | ``#![deny(missing_docs)]`, aritmética própria (`LSIM-04`) e versão de fórmula (`LSIM-02`). Criar um terceiro` |
| 30 | `wyd-core/docs/planos/duplicacao-da-formula-de-dano.md:133` | (b) | referência/histórico neutro | `exatamente o defeito que o `ADR-0029` do legado já pagou para corrigir (`H`).` |
| 31 | `wyd-core/docs/planos/duplicacao-da-formula-de-dano.md:135` | (b) | referência/histórico neutro | `O risco de não corrigir não é abstrato: o `sim` é quem carrega `formula_version` (`LSIM-02`) e `div_round`` |
| 32 | `wyd-core/docs/planos/duplicacao-da-formula-de-dano.md:136` | (b) | referência/histórico neutro | `(`LSIM-04`). Se o `core` for a fonte usada em produção, o jogo roda sem versão de fórmula e com` |
| 33 | `wyd-core/wyd-core-0.1.0.md:47` | (b) | referência/histórico neutro | `/ C3 / fórmula de dano, EXP, drop, cooldown / core ← `wyd-sim` / função pura, determinística / mesma entrada, mesma saída / `wyd-sim` / **decidido** (`LCORE-03`); fórmulas em `LSIM-01`, com...` |
| 34 | `wyd-core/wyd-core-0.1.0.md:68` | (b) | referência/histórico neutro | `4. A prova é dupla: vetor de entrada/saída no `sim` (`LSIM-03`) e teste de estado/decisão no core com` |
| 35 | `wyd-core/wyd-core-0.1.0.md:73` | (b) | referência/histórico neutro | `   fórmula concreta está decidida em `LSIM-01` (`Q-SIM-1` = A) e a aritmética em `LSIM-04`,` |
| 36 | `wyd-core/lacunas.md:24` | (b) | referência/histórico neutro | `/ Qualidade (`Q-4`) / 1 / 0 / 1 /` |
| 37 | `wyd-core/lacunas.md:33` | (b) | referência/histórico neutro | `/ `LCORE-03` / Onde termina a regra do core e começa a fórmula do `wyd-sim`? / a divisão foi decidida em tese (2026-11-20); sem critério de fronteira, a mesma regra nasce duas vezes / arquitetu...` |
| 38 | `wyd-core/lacunas.md:42` | (b) | referência/histórico neutro | `/ `LCORE-05` / A fórmula de dano duplicada em `crates/wyd-core/src/combat/mod.rs` e `crates/wyd-sim/src/damage/mod.rs` (`attack_power`, `effective_defense`, `damage_after_absorb`, `damage_chain`, ...` |
| 39 | `wyd-core/lacunas.md:57` | (b) | referência/histórico neutro | `/ `LCORE-20` / **Eventos: Kefra, invasão e Battle Royale (`G-15`)**: quais entram e como são agendados? Decisões: (1) lista de eventos da `0.1.0`; (2) agendamento (conteúdo, operação ou cron)...` |
| 40 | `wyd-core/lacunas.md:58` | (b) | referência/histórico neutro | `/ `LCORE-21` / **Eventos: persistência e ack (`Q-4`)**: eventos exigem persistência/ack ou ficam fire-and-forget? / define contrato de evento e perda aceitável; sem decisão cada consumidor inve...` |
| 41 | `wyd-net/wyd-net-0.1.0.md:49` | (b) | referência/histórico neutro | `/ N6 / limite por conexão, timeout e rate-limit / net decide / balde por conexão, porte por IP, total por shard, timeout; recusa tipada + contador + fechamento / valores medidos, não prometidos ...` |
| 42 | `wyd-net/wyd-net-0.1.0.md:50` | (b) | referência/histórico neutro | `/ N7 / política de versão de protocolo na sessão / net impõe / build-alvo 7662 no handshake; erro tipado para build não suportado / build fora do alvo é recusado; sem tabela de compatibilidad...` |
| 43 | `wyd-net/wyd-net-0.1.0.md:66` | (b) | referência/histórico neutro | `aberta como medição, mas a **política** do N6 foi fixada em 2026-11-23 por `Q-NET-1` = A: balde por` |
| 44 | `wyd-net/wyd-net-0.1.0.md:69` | (b) | referência/histórico neutro | ``Q-NET-2` = A — impor o build-alvo 7662 no handshake, com erro tipado para build não suportado —;` |
| 45 | `wyd-net/docs/proposta-decisoes-net.md:11` | (b) | referência/histórico neutro | `**Estado:** proposto (2026-11-23). **Nenhuma pergunta aguarda o dono**: `Q-NET-1` e `Q-NET-2` foram` |
| 46 | `wyd-net/docs/proposta-decisoes-net.md:13` | (b) | referência/histórico neutro | `**regra vigente** (`Q-NET-4` = A, derivada em §4), sem escolha do usuário. `LNET-01` continua **aberta` |
| 47 | `wyd-net/docs/proposta-decisoes-net.md:20` | (a) | decisão registrada, coerente com 2026-12-14 | `de versão), fechada em 2026-11-23 por `Q-NET-2` = A; `LNET-03` (modelo de sessão), fechada pela regra` |
| 48 | `wyd-net/docs/proposta-decisoes-net.md:23` | (b) | referência/histórico neutro | `decidida em `Q-NET-1` = A, mas a lacuna **não fecha** até a primeira medição no CI efêmero.` |
| 49 | `wyd-net/docs/proposta-decisoes-net.md:49` | (b) | referência/histórico neutro | `### Q-NET-1 — Qual limite, timeout e rate-limit?` |
| 50 | `wyd-net/docs/proposta-decisoes-net.md:71` | (b) | referência/histórico neutro | `Os **valores** não entram antes da primeira execução no CI efêmero de `Q-BOT-1`, com o seed de `Q-BOT-2`` |
| 51 | `wyd-net/docs/proposta-decisoes-net.md:72` | (b) | referência/histórico neutro | `e o método de `Q-BOT-3`; o valor medido é congelado com ambiente/data. O cenário de carga declara o` |
| 52 | `wyd-net/docs/proposta-decisoes-net.md:85` | (b) | referência/histórico neutro | `levar a **8**. Nenhum workflow novo; o job de carga é o de `Q-BOT-1`. O gate do `wyd-net` continua devendo` |
| 53 | `wyd-net/docs/proposta-decisoes-net.md:94` | (b) | referência/histórico neutro | `/ resposta `Q-NET-1` encerrada; a seguinte foi `LAC-POR-09` / §6 /` |
| 54 | `wyd-net/docs/proposta-decisoes-net.md:100` | (b) | referência/histórico neutro | `### Q-NET-2 — A versão do protocolo é negociada ou imposta pelo build?` |
| 55 | `wyd-net/docs/proposta-decisoes-net.md:125` | (b) | referência/histórico neutro | `### Q-NET-4 — O que o transporte expõe em métrica e log?` |
| 56 | `wyd-net/docs/proposta-decisoes-net.md:150` | (b) | referência/histórico neutro | ``LNET-01` não fecha, porque o valor do limite é medição (§4 `Q-NET-1`). A pauta em `../../wyd-ops/docs/pauta-de-decisoes-pendentes.md` e `../../lacunas.md`` |
| 57 | `wyd-net/docs/proposta-decisoes-net.md:157` | (b) | referência/histórico neutro | `/ `LNET-01` / `Q-NET-1` / **aberta como medição** (2026-11-23): política A decidida — balde/porte/total/timeout com recusa tipada; valores só após a primeira execução no CI efêmero. /` |
| 58 | `wyd-net/docs/proposta-decisoes-net.md:158` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LNET-02` / `Q-NET-2` / fechada em 2026-11-23 (A): impor o build-alvo 7662 no handshake, com erro tipado para build não suportado; o transporte implementa, não escolhe. /` |
| 59 | `wyd-net/docs/proposta-decisoes-net.md:160` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LNET-04` / `Q-NET-4` / fechada em 2026-11-23 (A): **derivada das regras vigentes, sem escolha do usuário** — métricas de conexão/erro/bytes/latência em `/metrics` (`X10`), fonte externa (`...` |
| 60 | `wyd-net/docs/proposta-decisoes-net.md:164` | (b) | referência/histórico neutro | `**`Q-NET-1` e `Q-NET-2` respondidas e `Q-NET-4` derivada em 2026-11-23.** `LNET-02` fechou na opção A;` |
| 61 | `wyd-net/docs/proposta-decisoes-net.md:165` | (b) | referência/histórico neutro | ``LNET-04` fechou por **regra vigente** (A derivada, §4), sem escolha do usuário; `Q-NET-1` = A fixou a` |
| 62 | `wyd-net/docs/proposta-decisoes-net.md:171` | (b) | referência/histórico neutro | `/ `Q-NET-1` / `LNET-01` / A — **medir e congelar** (2026-11-23): forma do N6 fechada (balde/porte/total/timeout, recusa tipada, contador e fechamento); valores só após a primeira execução no ...` |
| 63 | `wyd-net/docs/proposta-decisoes-net.md:172` | (b) | referência/histórico neutro | `/ `Q-NET-2` / `LNET-02` / A — impor o build-alvo 7662 no handshake, com erro tipado para build não suportado (2026-11-23) /` |
| 64 | `wyd-net/docs/proposta-decisoes-net.md:173` | (b) | referência/histórico neutro | `/ `Q-NET-4` / `LNET-04` / A — **derivada das regras vigentes, sem escolha do usuário** (2026-11-23): métricas de conexão/erro/bytes/latência em `/metrics` e log só de metadados, sem payload/...` |
| 65 | `wyd-net/docs/specs/requisitos.md:41` | (b) | referência/histórico neutro | `- **Contrato:** N7, `LNET-02`, `Q-NET-2` = A.` |
| 66 | `wyd-net/docs/specs/requisitos.md:52` | (b) | referência/histórico neutro | `- **Aceitação:** forma fechada por `Q-NET-1` = A; valores medidos no CI efêmero (`LNET-01` aberta).` |
| 67 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:33` | (b) | coluna de fase: nenhuma decisão pendente | `/ Em aberto / nenhuma decisão de dono; a remoção de `reconnect`/`routing` está na §8.1 /` |
| 68 | `wyd-net/lacunas.md:4` | (b) | referência/histórico neutro | `> dono, impacto e estado. `LNET-02` fechou em 2026-11-23 pela decisão do dono (`Q-NET-2` = A) e` |
| 69 | `wyd-net/lacunas.md:6` | (b) | referência/histórico neutro | `> **regra vigente** (`X10`, `LAC-POR-06` e `AGENTS.md` §5, item 7), sem escolha do usuário. `Q-NET-1` = A` |
| 70 | `wyd-net/lacunas.md:7` | (b) | referência/histórico neutro | `> fixou a **política** de limites em 2026-11-23, formalizada em `ADR-NET-0001` (aceito em 2026-11-25);` |
| 71 | `wyd-net/lacunas.md:36` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LNET-01` / Qual é o limite por conexão, o timeout ocioso e a política de rate-limit, e com que valor medido? / sem número, o limite vira opinião; abuso e conexão zumbi não têm defesa dec...` |
| 72 | `wyd-net/lacunas.md:37` | (b) | referência/histórico neutro | `/ `LNET-02` / A versão de protocolo é negociada na sessão ou imposta pelo build do cliente? / `LPRT-09` fixou o build-alvo em 7662 + SHA-256 e esta lacuna decidiu a política: impor em vez de ne...` |
| 73 | `wyd-net/lacunas.md:62` | (b) | referência/histórico neutro | `- **Recomendação:** A, porque `ADR-NET-0001` já fixou política estrita e o que falta é o número que o` |
| 74 | `wyd-protocol/docs/proposta-decisoes-protocol.md:32` | (b) | referência/histórico neutro | `/ build-alvo / **decidido em 2026-11-23: cliente 7662**, identificado por versão e SHA-256 completos / §4 `Q-PRT-1`; `lacunas.md` `LPRT-09` /` |
| 75 | `wyd-protocol/docs/proposta-decisoes-protocol.md:48` | (b) | referência/histórico neutro | `### Q-PRT-1 — Qual build é o alvo?` |
| 76 | `wyd-protocol/docs/proposta-decisoes-protocol.md:68` | (b) | referência/histórico neutro | `paralela a `Q-SRV-5` quando a dependência mostra o contrário. A ficha de toda captura identifica a build` |
| 77 | `wyd-protocol/docs/proposta-decisoes-protocol.md:86` | (b) | referência/histórico neutro | `/ `LPRT-09` / `Q-PRT-1` / fechada (A, 2026-11-23): alvo 7662 + SHA-256 completo; outro build não suportado /` |
| 78 | `wyd-protocol/docs/proposta-decisoes-protocol.md:96` | (b) | referência/histórico neutro | ``Q-NET-2` = A (2026-11-23): a sessão impõe o build no handshake —, nem substitui a leitura que confirma a` |
| 79 | `wyd-protocol/docs/proposta-decisoes-protocol.md:103` | (b) | referência/histórico neutro | `/ `Q-PRT-1` / `LPRT-09` / A — build-alvo 7662 com versão e SHA-256 completos; outro build não suportado /` |
| 80 | `wyd-protocol/wyd-protocol-0.1.0.md:431` | (b) | referência/histórico neutro | `/ `adr/index.md` / \"que decisões estão registradas?\" / tabela `ADR-PRT-nnn / decisão / estado / data / substitui`; **vazia enquanto não houver decisão**, e diz isso /` |
| 81 | `wyd-protocol/wyd-protocol-0.1.0.md:434` | (b) | referência/histórico neutro | ``ADR-PRT-0001`. Registrar decisão futura é proibido (`AGENTS.md` §5, item 3).` |
| 82 | `wyd-protocol/wyd-protocol-0.1.0.md:520` | (b) | referência/histórico neutro | `/ `ADR-PRT-nnnn` / decisão estrutural registrada / `arquitetura/adr/` /` |
| 83 | `wyd-protocol/lacunas.md:112` | (b) | referência/histórico neutro | `/ `LPRT-09` / Qual build do cliente é o alvo e o que muda em relação ao build anterior? / o legado declara `APP_VERSION = 7640` e o repositório fala em cliente 7662; sem versão-alvo, offset e ...` |
| 84 | `wyd-protocol/lacunas.md:170` | (b) | referência/histórico neutro | `1. O dono decide e a decisão é escrita no documento dono (ou em `ADR-PRT-nnnn`, se muda fronteira,` |
| 85 | `wyd-server/docs/proposta-decisoes-server.md:12` | (b) | referência/histórico neutro | `**Estado:** proposto (2026-11-23). **Cinco perguntas respondidas em 2026-11-23**: `Q-SRV-1`–`Q-SRV-4`` |
| 86 | `wyd-server/docs/proposta-decisoes-server.md:13` | (b) | referência/histórico neutro | `na opção A e `Q-SRV-5` na opção C, com quarentena do servidor legado. O encerramento já é exigido` |
| 87 | `wyd-server/docs/proposta-decisoes-server.md:36` | (b) | referência/histórico neutro | `/ peer de A1 / **decidido em C, condição reprovada**: A1 depende de A (`LSRV-05`, 2026-11-23) / §4 `Q-SRV-5`; spec §9.1 /` |
| 88 | `wyd-server/docs/proposta-decisoes-server.md:53` | (b) | referência/histórico neutro | ``Q-SRV-5` e implementado como `wyd-peer-a1`; o `ECAP` e a CLI existem. A captura real com o cliente 7662` |
| 89 | `wyd-server/docs/proposta-decisoes-server.md:58` | (b) | referência/histórico neutro | `### Q-SRV-1 — Como o processo é composto?` |
| 90 | `wyd-server/docs/proposta-decisoes-server.md:80` | (b) | referência/histórico neutro | `### Q-SRV-2 — Quantos canais a 0.1.0 abre?` |
| 91 | `wyd-server/docs/proposta-decisoes-server.md:100` | (b) | referência/histórico neutro | `### Q-SRV-3 — O que `ready` significa?` |
| 92 | `wyd-server/docs/proposta-decisoes-server.md:120` | (b) | referência/histórico neutro | `### Q-SRV-4 — Encerramento é decisão de desenho ou execução?` |
| 93 | `wyd-server/docs/proposta-decisoes-server.md:138` | (b) | referência/histórico neutro | `### Q-SRV-5 — Quem completa o handshake em A1? (respondida em 2026-11-23)` |
| 94 | `wyd-server/docs/proposta-decisoes-server.md:169` | (b) | referência/histórico neutro | `sozinha: ela libera a captura que as fecha. O build-alvo (`Q-PRT-1`, decidido em 2026-11-23) não impede` |
| 95 | `wyd-server/docs/proposta-decisoes-server.md:182` | (b) | referência/histórico neutro | `versão/hash dele e o par com o alvo fixado em `Q-PRT-1`.` |
| 96 | `wyd-server/docs/proposta-decisoes-server.md:194` | (b) | referência/histórico neutro | `build-alvo (`LPRT-09`/`Q-PRT-1`), implementação do `ECAP`/CLI, schema e cópia de código legado. A` |
| 97 | `wyd-server/docs/proposta-decisoes-server.md:206` | (b) | referência/histórico neutro | `/ `LSRV-01` / `Q-SRV-1` / fechada (A, 2026-11-23) /` |
| 98 | `wyd-server/docs/proposta-decisoes-server.md:207` | (b) | referência/histórico neutro | `/ `LSRV-02` / `Q-SRV-2` / fechada (A, 2026-11-23) /` |
| 99 | `wyd-server/docs/proposta-decisoes-server.md:208` | (b) | referência/histórico neutro | `/ `LSRV-03` / `Q-SRV-3` / fechada (A, 2026-11-23) /` |
| 100 | `wyd-server/docs/proposta-decisoes-server.md:209` | (b) | referência/histórico neutro | `/ `LSRV-04` / `Q-SRV-4` / fechada (A, 2026-11-23) como execução; `WYDDB-021` é a dona da sequência /` |
| 101 | `wyd-server/docs/proposta-decisoes-server.md:210` | (b) | referência/histórico neutro | `/ `LSRV-05` / `Q-SRV-5` / fechada (C, com quarentena, 2026-11-23); condição reprovada na medição da mesma data — A1 depende de A /` |
| 102 | `wyd-server/docs/proposta-decisoes-server.md:214` | (b) | referência/histórico neutro | `**Respondidas em 2026-11-23; nenhuma pendente.** `Q-SRV-1`–`Q-SRV-4` foram aprovadas na opção A e` |
| 103 | `wyd-server/docs/proposta-decisoes-server.md:215` | (b) | referência/histórico neutro | ``Q-SRV-5` na opção C, com quarentena — cuja condição foi medida e reprovada, levando A1 à opção A.` |
| 104 | `wyd-server/docs/proposta-decisoes-server.md:220` | (b) | referência/histórico neutro | `/ `Q-SRV-1` / `LSRV-01` / A — um binário, um processo por canal; bibliotecas /` |
| 105 | `wyd-server/docs/proposta-decisoes-server.md:221` | (b) | referência/histórico neutro | `/ `Q-SRV-2` / `LSRV-02` / A — 2 canais no total; 1 na primeira fatia; lista no launcher/login /` |
| 106 | `wyd-server/docs/proposta-decisoes-server.md:222` | (b) | referência/histórico neutro | `/ `Q-SRV-3` / `LSRV-03` / A — socket + banco + tick; senão 503 /` |
| 107 | `wyd-server/docs/proposta-decisoes-server.md:223` | (b) | referência/histórico neutro | `/ `Q-SRV-4` / `LSRV-04` / A — execução; gate drena/persiste; `WYDDB-021` dona da sequência /` |
| 108 | `wyd-server/docs/proposta-decisoes-server.md:224` | (b) | referência/histórico neutro | `/ `Q-SRV-5` / `LSRV-05` / C — servidor legado em quarentena; condição reprovada em 2026-11-23 (clone limpo, `MIGRATIONS_DIR`, gate 12000); A1 passa a A /` |
| 109 | `wyd-server/docs/specs/endpoint-de-captura.md:11` | (b) | referência/histórico neutro | ``Q-SRV-5`/`LSRV-05` como opção **C, com quarentena** (servidor legado de `deprecated/` como harness` |
| 110 | `wyd-server/docs/specs/endpoint-de-captura.md:38` | (b) | referência/histórico neutro | `/ 2. Topologia / **FECHADO nesta spec** / peer definido em `Q-SRV-5`, mas a condição de C foi reprovada (§9.1): vale o peer da opção A /` |
| 111 | `wyd-server/docs/specs/endpoint-de-captura.md:266` | (b) | referência/histórico neutro | ``client_changed=true`. O hash é a identidade da build contra o alvo fixado em `Q-PRT-1` (7662, 2026-11-23);` |
| 112 | `wyd-server/docs/specs/endpoint-de-captura.md:281` | (b) | referência/histórico neutro | `/ conta sintética / o peer e o banco local usam seed de captura; o `ECAP` não classifica conta / checklist de ambiente: banco `wyd_capture`, seed sintética, peer local; a decisão de `Q-SRV-5` e...` |
| 113 | `wyd-server/docs/specs/endpoint-de-captura.md:287` | (b) | referência/histórico neutro | `banco é o de captura com seed sintética. Se o peer escolhido em `Q-SRV-5` não conseguir recusar uma` |
| 114 | `wyd-server/docs/specs/endpoint-de-captura.md:394` | (b) | referência/histórico neutro | `**Depende de:** `Q-SRV-5` respondida (feito em 2026-11-23) e peer da opção A implementado, porque a condição de C foi reprovada; `LCLI-04` para a CLI e o adaptador do serverlist, com o build fi...` |
| 115 | `wyd-server/docs/specs/endpoint-de-captura.md:422` | (a) | decisão registrada, coerente com 2026-12-14 | `## 9. Decisão registrada — peer de A1 (`Q-SRV-5` / `LSRV-05`)` |
| 116 | `wyd-server/docs/specs/endpoint-de-captura.md:514` | (b) | referência/histórico neutro | `- O peer de A1 está implementado em `crates/wyd-server/src/peer/` e `src/bin/peer-a1.rs`; a captura real e a segunda leitura não foram executadas. A escolha está registrada em `Q-SRV-5`, com a c...` |
| 117 | `wyd-server/docs/specs/endpoint-de-captura.md:535` | (b) | referência/histórico neutro | `/ decisão do peer / `proposta-decisoes-server.md` `Q-SRV-5`; `lacunas.md` `LSRV-05` / §9 /` |
| 118 | `wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md:47` | (b) | referência/histórico neutro | `/ 6 / um passo muda a posição e o resultado chega ao cliente / `X2`, `X3` / `LCORE-03` decidida: sim calcula deslocamento puro; core valida, resolve colisão, aplica e emite / implementar a chama...` |
| 119 | `wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md:56` | (b) | referência/histórico neutro | `resultado. A fórmula concreta **não** é decidida aqui: é a de `LSIM-01` (`Q-SIM-1` = A) e a aritmética` |
| 120 | `wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md:57` | (b) | referência/histórico neutro | `é a de `LSIM-04` (`Q-SIM-4` = A), ambas em 2026-11-23.` |
| 121 | `wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md:96` | (b) | referência/histórico neutro | `/ A1 / abrir o cliente contra o `ECAP` e capturar o handshake; registrar a build na ficha antes de qualquer login / fio / 0 (alimenta os 3 goldens do fio) / `ECAP` e `PEER-A1` ([spec](../specs/endp...` |
| 122 | `wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md:166` | (b) | referência/histórico neutro | `- Não fixa a fórmula de movimento: a fronteira está decidida (`LCORE-03`), mas velocidade e colisão seguem a fórmula de `LSIM-01` e a implementação do core; a aritmética é a de` |
| 123 | `wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md:167` | (b) | referência/histórico neutro | ``LSIM-04`.` |
| 124 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:33` | (b) | coluna de fase: nenhuma decisão pendente | `/ Em aberto / nenhuma decisão de dono; a remoção de `config`/`auth` está na §8.1 /` |
| 125 | `wyd-server/wyd-server-0.1.0.md:69` | (b) | referência/histórico neutro | `peer do `wyd-server` no passo 0, com `ECAP` e CLI —, conforme a contingência de `Q-SRV-5`. O `ECAP`` |
| 126 | `wyd-server/wyd-server-0.1.0.md:80` | (b) | referência/histórico neutro | `3. `Q-SRV-5` respondida em 2026-11-23 (C, com quarentena) e a condição **reprovada** na medição: A1` |
| 127 | `wyd-server/wyd-server-0.1.0.md:91` | (b) | referência/histórico neutro | `O peer de A1 vem da opção A (`Q-SRV-5`): a condição de C foi medida e reprovada em 2026-11-23, com` |
| 128 | `wyd-server/lacunas.md:5` | (b) | referência/histórico neutro | `> `ADR-SRV-0001` em 2026-11-25** (aprovado pelo dono). A medição do peer reprovou a condição da` |
| 129 | `wyd-server/lacunas.md:32` | (b) | referência/histórico neutro | `/ `LSRV-05` / Quem completa o handshake CPSock em A1: servidor local novo, harness mínimo, legado de `deprecated/` ou modo de captura no `wyd-server`? / sem peer, o `ECAP` grava bytes mas A1 fica ...` |
| 130 | `wyd-server/lacunas.md:63` | (b) | referência/histórico neutro | ``Q-SRV-5`; B segue recusada. `LSRV-05` permanece fechada como decisão — a lacuna era qual peer, e a` |
| 131 | `wyd-sim/wyd-sim-0.1.0.md:19` | (a) | decisão registrada, coerente com 2026-12-14 | `provada. O dono respondeu em 2026-12-14: `LSIM-08` fica com parâmetro provisório, `LSIM-09` espera a fonte` |
| 132 | `wyd-sim/wyd-sim-0.1.0.md:20` | (b) | referência/histórico neutro | `(sem delta provisório) e `LSIM-10` ficou na opção B: o conteúdo entrega o divisor efetivo e o `sim` o aplica; o` |
| 133 | `wyd-sim/wyd-sim-0.1.0.md:48` | (b) | referência/histórico neutro | `/ M3 / versão do cálculo / sim declara / `formula_version` próprio + `content_version` usado, na resposta / mudança de fórmula é rastreável / `wyd-sim` + `wyd-db` / **decidido** `LSIM-02` (`...` |
| 134 | `wyd-sim/wyd-sim-0.1.0.md:49` | (b) | pendência de execução/captura, não de decisão | `/ M4 / prova de determinismo / sim → QA / fixtures JSON versionadas com entrada, saída esperada e identificador da versão de fórmula / reprova quando diverge / QA + `wyd-sim` / **implementado*...` |
| 135 | `wyd-sim/wyd-sim-0.1.0.md:51` | (a) | decisão registrada, coerente com 2026-12-14 | `**Organização (D-04 = A): fechada em 2026-11-25.** A auditoria (`wyd-ops/auditoria-de-organizacao.md`) listava para este sistema: árvore de `src/`/`tests/` ausente, `RF-SIM` não numerados, plan...` |
| 136 | `wyd-sim/wyd-sim-0.1.0.md:64` | (b) | referência/histórico neutro | ``lacunas.md`: as quatro de projeto fecharam, e `LSIM-05`–`LSIM-07` abriram em 2026-12-05 para as áreas `G-16`, `G-17` e `G-20` (forja, gema/refino e RNG de paridade), todas **bloqueadas** em dec...` |
| 137 | `wyd-sim/wyd-sim-0.1.0.md:65` | (b) | referência/histórico neutro | `dono (`Q-SIM-2` = A): cada fórmula carrega `formula_version` próprio, registrado na spec e no cabeçalho` |
| 138 | `wyd-sim/wyd-sim-0.1.0.md:66` | (b) | referência/histórico neutro | `do fixture junto do número de `content_version` usado. `LSIM-03` fechou na mesma data (`Q-SIM-3` = A):` |
| 139 | `wyd-sim/wyd-sim-0.1.0.md:68` | (b) | referência/histórico neutro | `identificador da versão de fórmula (os arquivos ainda não existem). `LSIM-01` (lista de fórmulas) fechou em` |
| 140 | `wyd-sim/wyd-sim-0.1.0.md:70` | (b) | referência/histórico neutro | `economia e o deslocamento puro do passo 6. `LSIM-04` (aritmética) fechou na mesma data: aritmética` |
| 141 | `wyd-sim/wyd-sim-0.1.0.md:80` | (b) | referência/histórico neutro | `forma numérica em fonte alguma: viraram `LSIM-08`–`LSIM-10`, com recomendação em` |
| 142 | `wyd-sim/wyd-sim-0.1.0.md:82` | (a) | decisão registrada, coerente com 2026-12-14 | `2026-12-14; os parâmetros de economia seguem provisórios (`LSIM-08`), o deslocamento espera a fonte` |
| 143 | `wyd-sim/wyd-sim-0.1.0.md:83` | (b) | referência/histórico neutro | `(`LSIM-09`), e em `LSIM-10` o conteúdo entrega o divisor efetivo, sem cálculo de escala no `sim`.` |
| 144 | `wyd-sim/wyd-sim-0.1.0.md:89` | (b) | referência/histórico neutro | `fórmulas restantes da lista (`LSIM-01`) não têm expressão decidida: `LSIM-08`/`LSIM-09`.` |
| 145 | `wyd-sim/wyd-sim-0.1.0.md:90` | (b) | referência/histórico neutro | `2. `LSIM-04` decidida em 2026-11-23: aritmética inteira, percentual em bps, sem escala global, e` |
| 146 | `wyd-sim/docs/proposta-decisoes-sim.md:7` | (b) | referência/histórico neutro | `> Base: `lacunas.md` (`LSIM-01`–`LSIM-04`); `docs/index.md`; `wyd-sim-0.1.0.md` §1–§6;` |
| 147 | `wyd-sim/docs/proposta-decisoes-sim.md:12` | (b) | referência/histórico neutro | `resposta do dono em 2026-11-23: `Q-SIM-1` = A (`LSIM-01`), `Q-SIM-2` = A (`LSIM-02`), `Q-SIM-3` = A` |
| 148 | `wyd-sim/docs/proposta-decisoes-sim.md:13` | (b) | referência/histórico neutro | `(`LSIM-03`) e `Q-SIM-4` = A (`LSIM-04`), com registro em §4 e §6. Nada foi implementado: não há fórmula,` |
| 149 | `wyd-sim/docs/proposta-decisoes-sim.md:19` | (b) | referência/histórico neutro | `(`LSIM-01`, `Q-SIM-1` = A), a versão da fórmula (`LSIM-02`, `Q-SIM-2` = A), a localização/formato dos` |
| 150 | `wyd-sim/docs/proposta-decisoes-sim.md:20` | (b) | referência/histórico neutro | `vetores (`LSIM-03`, `Q-SIM-3` = A) e a política aritmética (`LSIM-04`, `Q-SIM-4` = A), registradas em §4` |
| 151 | `wyd-sim/docs/proposta-decisoes-sim.md:35` | (b) | referência/histórico neutro | `/ contrato X4 / fórmula determinística: **decidido** (`LSIM-01`, `LSIM-02`, `LSIM-04`, 2026-11-23) / `wyd-0.1.0.md` §7.3 /` |
| 152 | `wyd-sim/docs/proposta-decisoes-sim.md:47` | (b) | referência/histórico neutro | `### Q-SIM-1 — Quais fórmulas existem na 0.1.0?` |
| 153 | `wyd-sim/docs/proposta-decisoes-sim.md:49` | (b) | referência/histórico neutro | `**Medido.** Não havia catálogo funcional nem fórmula escrita; `LSIM-01` fechou em 2026-11-23 pela` |
| 154 | `wyd-sim/docs/proposta-decisoes-sim.md:63` | (b) | referência/histórico neutro | `depois acrescenta. **Custo:** cobertura parcial. **Fontes:** `lacunas.md` `LSIM-01`;` |
| 155 | `wyd-sim/docs/proposta-decisoes-sim.md:75` | (b) | referência/histórico neutro | `vem do conteúdo, e o exemplo numérico nasce junto do vetor (`LSIM-03`) e da escrita da fórmula; nenhum` |
| 156 | `wyd-sim/docs/proposta-decisoes-sim.md:82` | (b) | referência/histórico neutro | `/ fecha `LSIM-01`; o `wyd-sim` passa de 3 para 2 lacunas abertas / `lacunas.md` §1 /` |
| 157 | `wyd-sim/docs/proposta-decisoes-sim.md:87` | (b) | referência/histórico neutro | `**Não fecha:** os `RF-SIM` e a escrita das fórmulas com coeficiente de fonte. `LSIM-02` foi decidida` |
| 158 | `wyd-sim/docs/proposta-decisoes-sim.md:88` | (b) | pendência de execução/captura, não de decisão | `depois, em 2026-11-23 (`Q-SIM-2` = A), e `LSIM-03` também (`Q-SIM-3` = A); as fixtures ainda precisam` |
| 159 | `wyd-sim/docs/proposta-decisoes-sim.md:91` | (b) | referência/histórico neutro | `### Q-SIM-2 — Como a versão da fórmula acompanha o `content_version`?` |
| 160 | `wyd-sim/docs/proposta-decisoes-sim.md:94` | (b) | referência/histórico neutro | `mudança. `LSIM-02` estava aberta quando esta pergunta foi escrita e fechou em 2026-11-23 (§6).` |
| 161 | `wyd-sim/docs/proposta-decisoes-sim.md:106` | (b) | referência/histórico neutro | `**Custo:** um identificador de versão. **Fontes:** `lacunas.md` `LSIM-02`;` |
| 162 | `wyd-sim/docs/proposta-decisoes-sim.md:113` | (b) | pendência de execução/captura, não de decisão | `escrita no cabeçalho da fixture decidida em `LSIM-03` (`tests/fixtures/sim/<formula>.json`). `LSIM-02`` |
| 163 | `wyd-sim/docs/proposta-decisoes-sim.md:135` | (b) | referência/histórico neutro | `é decisão do `wyd-db` e não foi tomada aqui; `Q-SIM-2` fixa apenas que o cálculo e o fixture registram o` |
| 164 | `wyd-sim/docs/proposta-decisoes-sim.md:142` | (b) | referência/histórico neutro | `/ fecha `LSIM-02` / `lacunas.md` §1 /` |
| 165 | `wyd-sim/docs/proposta-decisoes-sim.md:144` | (b) | referência/histórico neutro | `/ preenche o identificador que `LSIM-03` deixou aberto no cabeçalho do fixture / §4, `Q-SIM-3` /` |
| 166 | `wyd-sim/docs/proposta-decisoes-sim.md:147` | (b) | pendência de execução/captura, não de decisão | `**Não fecha:** as fórmulas, os `RF-SIM`, as fixtures de `LSIM-03` (arquivos não escritos) e a` |
| 167 | `wyd-sim/docs/proposta-decisoes-sim.md:150` | (b) | referência/histórico neutro | `### Q-SIM-3 — Onde ficam os vetores de entrada e saída? (`LSIM-03` fechada; A escolhida)` |
| 168 | `wyd-sim/docs/proposta-decisoes-sim.md:152` | (b) | referência/histórico neutro | `**Medido.** `LSIM-03` fechou em 2026-11-23 pela resposta explícita do dono, `Q-SIM-3` = A; ainda não` |
| 169 | `wyd-sim/docs/proposta-decisoes-sim.md:167` | (b) | referência/histórico neutro | ``lacunas.md` `LSIM-03`; `wyd-0.1.0.md` §7.6; `AGENTS.md` §8. **Recusa B** por baixo reuso; **C** por` |
| 170 | `wyd-sim/docs/proposta-decisoes-sim.md:172` | (b) | referência/histórico neutro | `da versão de fórmula. `LSIM-03` fecha com esta escolha; o valor que preenche o identificador foi` |
| 171 | `wyd-sim/docs/proposta-decisoes-sim.md:173` | (b) | referência/histórico neutro | `definido depois por `LSIM-02` (`Q-SIM-2` = A: `formula_version` + `content_version` usado). A decisão` |
| 172 | `wyd-sim/docs/proposta-decisoes-sim.md:176` | (b) | referência/histórico neutro | `**Justificativa de prioridade registrada antes da resposta.** `Q-SIM-3` foi priorizada porque era a` |
| 173 | `wyd-sim/docs/proposta-decisoes-sim.md:178` | (b) | referência/histórico neutro | `(`wyd-0.1.0.md` §7.7) — depois de fecharem `LSIM-01` e `LSIM-04`. Isso não dizia que A1 não desbloqueia` |
| 174 | `wyd-sim/docs/proposta-decisoes-sim.md:180` | (b) | referência/histórico neutro | `outras dependências: `LAC-POR-09` é da onda D/F9; `Q-LCH-*` (`X11`) e `Q-BOT-*` (`X13`) são da onda E e` |
| 175 | `wyd-sim/docs/proposta-decisoes-sim.md:181` | (b) | referência/histórico neutro | `dependem da C; `Q-NET-1` é uma medição, cuja política pode ser indicada sem inventar o número;` |
| 176 | `wyd-sim/docs/proposta-decisoes-sim.md:182` | (b) | referência/histórico neutro | ``Q-NET-4` já fechou por regra vigente (`X10`/`LAC-POR-06`/`AGENTS.md` §5, item 7). Com a resposta do dono` |
| 177 | `wyd-sim/docs/proposta-decisoes-sim.md:183` | (b) | referência/histórico neutro | `registrada acima, `Q-SIM-3` deixou de estar pendente; `Q-SIM-2`, a seguinte, foi respondida na mesma data` |
| 178 | `wyd-sim/docs/proposta-decisoes-sim.md:194` | (b) | referência/histórico neutro | `**Efeito da resposta registrada em `LSIM-02` e `LSIM-03`.**` |
| 179 | `wyd-sim/docs/proposta-decisoes-sim.md:196` | (b) | referência/histórico neutro | `/ Se a resposta for / `LSIM-03` / `LSIM-02` /` |
| 180 | `wyd-sim/docs/proposta-decisoes-sim.md:198` | (b) | pendência de execução/captura, não de decisão | `/ A (escolhida pelo dono) / **fechada**: local/formato de fixtures JSON versionadas em `tests/fixtures/sim/<formula>.json`, com entrada, saída esperada e identificador da versão de fórmula; **im...` |
| 181 | `wyd-sim/docs/proposta-decisoes-sim.md:204` | (b) | referência/histórico neutro | `balanceamento. A versão que preenche o identificador foi fixada por `LSIM-02` (`Q-SIM-2` = A); se o` |
| 182 | `wyd-sim/docs/proposta-decisoes-sim.md:209` | (b) | referência/histórico neutro | `### Q-SIM-4 — Ponto flutuante é permitido e com que arredondamento?` |
| 183 | `wyd-sim/docs/proposta-decisoes-sim.md:211` | (b) | referência/histórico neutro | `**Medido.** Não havia política aritmética; `LSIM-04` fechou em 2026-11-23 pela resposta abaixo; `P-07`` |
| 184 | `wyd-sim/docs/proposta-decisoes-sim.md:212` | (b) | referência/histórico neutro | `já fixa dinheiro inteiro no banco. A linha de `LSIM-04` citava `P-06`, mas a regra de dinheiro inteiro é` |
| 185 | `wyd-sim/docs/proposta-decisoes-sim.md:226` | (b) | referência/histórico neutro | ``lacunas.md` `LSIM-04`;` |
| 186 | `wyd-sim/docs/proposta-decisoes-sim.md:255` | (b) | pendência de execução/captura, não de decisão | `regra única registrada acima é o que mantém o resultado reproduzível. A decisão fecha `LSIM-04` e não escreve fórmula, coeficiente nem fixture: o local/formato do vetor está decidido em `LS...` |
| 187 | `wyd-sim/docs/proposta-decisoes-sim.md:261` | (b) | referência/histórico neutro | `/ fecha `LSIM-04` / `lacunas.md` §1 /` |
| 188 | `wyd-sim/docs/proposta-decisoes-sim.md:262` | (b) | referência/histórico neutro | `/ remove a metade aritmética do bloqueio de `X4`, que ficou dependendo da lista (`LSIM-01`) / `wyd-0.1.0.md` §7.3 /` |
| 189 | `wyd-sim/docs/proposta-decisoes-sim.md:267` | (b) | referência/histórico neutro | `**Não fecha:** a captura (`LPRT-03`/`LPRT-06`). `LSIM-02` fechou na mesma data (`Q-SIM-2` = A) e `LSIM-03` fechou` |
| 190 | `wyd-sim/docs/proposta-decisoes-sim.md:274` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-01` / `Q-SIM-1` / fechada em 2026-11-23 (A): fatia vertical com vetor por fórmula — dano físico, chance de acerto, drop, uma fórmula de economia e o deslocamento puro do passo 6; coefi...` |
| 191 | `wyd-sim/docs/proposta-decisoes-sim.md:275` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-02` / `Q-SIM-2` / fechada em 2026-11-23 (A): `formula_version` próprio por fórmula, declarado na spec e registrado no cabeçalho do fixture junto do número de `content_version` usado; mu...` |
| 192 | `wyd-sim/docs/proposta-decisoes-sim.md:276` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-03` / `Q-SIM-3` / fechada em 2026-11-23 (A, resposta explícita do dono): fixtures JSON versionadas em `tests/fixtures/sim/<formula>.json`, com entrada, saída esperada e identificador da v...` |
| 193 | `wyd-sim/docs/proposta-decisoes-sim.md:277` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-04` / `Q-SIM-4` / fechada em 2026-11-23 (A): aritmética inteira em estado e economia, percentual em bps, sem escala global (1/1000 dispensada por falta de consumidor no schema), arredondam...` |
| 194 | `wyd-sim/docs/proposta-decisoes-sim.md:278` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-08` / `Q-SIM-5` / **decidida em 2026-12-14 (A, recomendação):** o parâmetro de economia entra provisório, marcado a calibrar; a família `economy` fica fora do crate até a `S3` (decis�...` |
| 195 | `wyd-sim/docs/proposta-decisoes-sim.md:279` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-09` / `Q-SIM-6` / **decidida em 2026-12-14 (B, espera a fonte):** o deslocamento só entra com expressão publicada; `movement` fica fora do crate até a `S3` (decisão A, §8.1 do plano de...` |
| 196 | `wyd-sim/docs/proposta-decisoes-sim.md:280` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-10` / `Q-SIM-7` / **decidida em 2026-12-14 (B):** o conteúdo entrega o divisor efetivo e o `sim` o aplica; a escala por nível fica fora do crate. /` |
| 197 | `wyd-sim/docs/proposta-decisoes-sim.md:286` | (b) | referência/histórico neutro | `**As quatro perguntas respondidas em 2026-11-23.** `LSIM-01`–`LSIM-04` fecharam na opção A. As respostas` |
| 198 | `wyd-sim/docs/proposta-decisoes-sim.md:287` | (b) | referência/histórico neutro | ``Q-SIM-2` e `Q-SIM-3` fecharam decisões documentais — versão da fórmula e local/formato dos vetores —, não` |
| 199 | `wyd-sim/docs/proposta-decisoes-sim.md:288` | (b) | pendência de execução/captura, não de decisão | `implementaram fórmulas, vetores ou fixtures. O registro de `LSIM-02`/`LSIM-03` está em `../../lacunas.md` e na` |
| 200 | `wyd-sim/docs/proposta-decisoes-sim.md:293` | (b) | referência/histórico neutro | `/ `Q-SIM-1` / `LSIM-01` / A — fatia vertical com vetor por fórmula: dano físico, chance de acerto, drop, uma fórmula de economia e o deslocamento puro do passo 6 (2026-11-23) /` |
| 201 | `wyd-sim/docs/proposta-decisoes-sim.md:294` | (b) | referência/histórico neutro | `/ `Q-SIM-2` / `LSIM-02` / A — versão de fórmula própria (`formula_version`), registrada com o `content_version` usado no cálculo; resposta do dono em 2026-11-23, decisão registrada e lacuna ...` |
| 202 | `wyd-sim/docs/proposta-decisoes-sim.md:295` | (b) | pendência de execução/captura, não de decisão | `/ `Q-SIM-3` / `LSIM-03` / A — fixtures JSON versionadas em `tests/fixtures/sim/<formula>.json`, com entrada, saída esperada e identificador da versão de fórmula; resposta do dono em 2026-11-23...` |
| 203 | `wyd-sim/docs/proposta-decisoes-sim.md:296` | (b) | referência/histórico neutro | `/ `Q-SIM-4` / `LSIM-04` / A — aritmética inteira em estado e economia, percentual em bps, sem escala global (1/1000 dispensada em 2026-11-23), arredondamento meio-para-longe-do-zero uma vez por ...` |
| 204 | `wyd-sim/docs/specs/g-20-rng-de-paridade.md:6` | (b) | referência/histórico neutro | `> Base: `planejamento-0.1.0/wyd-sim/lacunas.md` (`LSIM-07`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3` |
| 205 | `wyd-sim/docs/specs/g-20-rng-de-paridade.md:9` | (b) | referência/histórico neutro | `**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LSIM-07`); sem código. É a` |
| 206 | `wyd-sim/docs/specs/g-20-rng-de-paridade.md:64` | (b) | referência/histórico neutro | `- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-sim/lacunas.md` (`LSIM-07`) e` |
| 207 | `wyd-sim/docs/specs/requisitos.md:7` | (b) | referência/histórico neutro | `**Estado:** proposto (2026-11-25). Requisitos derivados da abertura; `LSIM-01`–`LSIM-04` fechadas e` |
| 208 | `wyd-sim/docs/specs/requisitos.md:9` | (b) | referência/histórico neutro | `forma numérica de `LSIM-08`/`LSIM-09` — a lacuna é de decisão, não de requisito.` |
| 209 | `wyd-sim/docs/specs/requisitos.md:19` | (b) | referência/histórico neutro | `- **Contrato:** `LSIM-01`, `LSIM-04`.` |
| 210 | `wyd-sim/docs/specs/requisitos.md:25` | (b) | referência/histórico neutro | `- **Contrato:** `LSIM-01`, `LSIM-04`.` |
| 211 | `wyd-sim/docs/specs/requisitos.md:31` | (b) | referência/histórico neutro | `- **Contrato:** `LSIM-01`.` |
| 212 | `wyd-sim/docs/specs/requisitos.md:37` | (b) | referência/histórico neutro | `- **Contrato:** `LSIM-01`, `LSIM-04`, `P-07`.` |
| 213 | `wyd-sim/docs/specs/requisitos.md:43` | (b) | referência/histórico neutro | `- **Contrato:** `LSIM-01`, passo 6.` |
| 214 | `wyd-sim/docs/specs/requisitos.md:49` | (b) | referência/histórico neutro | `- **Contrato:** `LSIM-02`, `Q-SIM-2` = A.` |
| 215 | `wyd-sim/docs/specs/requisitos.md:55` | (b) | referência/histórico neutro | `- **Contrato:** `LSIM-03`, `Q-SIM-3` = A.` |
| 216 | `wyd-sim/docs/specs/requisitos.md:69` | (b) | pendência de execução/captura, não de decisão | ``crates/wyd-sim/tests/contrato/fixtures.rs`; `RF-SIM-004` e `RF-SIM-005` seguem sem fórmula: `LSIM-08`` |
| 217 | `wyd-sim/docs/specs/requisitos.md:70` | (a) | decisão registrada, coerente com 2026-12-14 | `foi decidida em 2026-12-14 com parâmetro provisório e `LSIM-09` espera a fonte; `economy` e `movement`` |
| 218 | `wyd-sim/docs/planos/plano-de-testes.md:55` | (a) | decisão registrada, coerente com 2026-12-14 | `Todos os testes de fórmula e fixture verdes; `LSIM-01`–`LSIM-04` implementados; nenhuma lacuna de prova aberta; nenhum número de balanceamento inventado. `LSIM-01`–`LSIM-04` fechadas; **imple...` |
| 219 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:27` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-08`–`LSIM-10` fórmulas / decididas em 2026-12-14: `LSIM-08` com parâmetro provisório; `LSIM-09` espera a fonte; `LSIM-10` na opção B, com o conteúdo entregando o divisor efetivo (`l...` |
| 220 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:33` | (a) | decisão registrada, coerente com 2026-12-14 | `/ Decidido / as 17 perguntas de aceite, as fases `S0`–`S5`, o piso de 90% na `S1`, `LSIM-08`/`LSIM-10` e o destino de `economy`, `movement` e `fixtures` (`A`, 2026-12-14) /` |
| 221 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:34` | (b) | referência/histórico neutro | `/ Em aberto / `LSIM-09` espera a fonte da expressão, que é entrada do dono; nenhuma decisão de desenho segue aberta /` |
| 222 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:35` | (b) | referência/histórico neutro | `/ Depende de / o conteúdo do banco entregar o divisor efetivo (`LSIM-10`) e `wyd-core`/`wyd-bots` como consumidores (§2.2) /` |
| 223 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:111` | (b) | referência/histórico neutro | ``economy` e `movement` “não foram decididas nem provadas”. O `lacunas.md` §5 registra `LSIM-08`` |
| 224 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:112` | (b) | referência/histórico neutro | `decidida com parâmetro provisório e `LSIM-09` esperando a fonte. O plano segue a lacuna; o teste não` |
| 225 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:193` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `economy/mod.rs` (1 linha) / removido; volta como `dominio/economia.rs` + `modelo/dinheiro.rs` na `S3` / sai em 2026-12-14; a regra espera `LSIM-08`/`LSIM-09` /` |
| 226 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:194` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `movement/mod.rs` (1 linha) / removido; volta como `dominio/movimento.rs` na `S3` / sai em 2026-12-14; a expressão espera a fonte (`LSIM-09`) /` |
| 227 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:227` | (b) | referência/histórico neutro | `/ [`lacunas`](../../lacunas.md) / `LSIM-08`–`LSIM-10` e versão do conjunto / toda decisão fechada ou versão nova /` |
| 228 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:274` | (a) | decisão registrada, coerente com 2026-12-14 | `[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1. A decisão dos módulos vazios foi tomada pelo dono em 2026-12-14 e está na §8.1; `LSIM-09` continua` |
| 229 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:287` | (b) | referência/histórico neutro | `/ B — implementar `economy` e `movement` com parâmetro provisório / as duas famílias existem já / contraria `LSIM-09` (esperar a fonte) e cria número sem prova; a `S1` teria vetor provisório /` |
| 230 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:318` | (a) | decisão registrada, coerente com 2026-12-14 | `(`LSIM-08`–`LSIM-10`), não no inventário. O dono decidiu em 2026-12-14:` |
| 231 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:319` | (b) | referência/histórico neutro | ``LSIM-08` com parâmetro provisório; `LSIM-09` espera a fonte antes de implementar; `LSIM-10` na` |
| 232 | `wyd-sim/docs/planos/metricas.md:44` | (a) | decisão registrada, coerente com 2026-12-14 | `  fórmula: `LSIM-08` foi decidida em 2026-12-14 com parâmetro provisório e `LSIM-09` espera a fonte; as` |
| 233 | `wyd-sim/docs/planos/metricas.md:47` | (b) | referência/histórico neutro | `- **Determinismo:** a prova por vetor cobre as três fórmulas decididas; `LSIM-01`–`LSIM-04` estão` |
| 234 | `wyd-sim/docs/questionario-formulas-em-aberto.md:3` | (b) | referência/histórico neutro | `> Pergunta: "quais fórmulas da lista de `LSIM-01` ainda não têm forma numérica decidida nem provada no legado, e qual é a recomendação para cada uma?"` |
| 235 | `wyd-sim/docs/questionario-formulas-em-aberto.md:6` | (b) | referência/histórico neutro | `> Base: `lacunas.md` `LSIM-01`, `LSIM-08`, `LSIM-09`, `LSIM-10`; `docs/proposta-decisoes-sim.md` §4; `deprecated/docs/wyd/economia.md` §4; `deprecated/docs/wyd/sistemas/drops.md` §1; `wyd-server...` |
| 236 | `wyd-sim/docs/questionario-formulas-em-aberto.md:9` | (a) | decisão registrada, coerente com 2026-12-14 | `**Estado:** respondido pelo dono em 2026-12-14. `LSIM-08` segue a recomendação A, com o parâmetro` |
| 237 | `wyd-sim/docs/questionario-formulas-em-aberto.md:10` | (b) | referência/histórico neutro | `declarado provisório e a calibrar; em `LSIM-09`, o dono decidiu esperar a fonte antes de implementar,` |
| 238 | `wyd-sim/docs/questionario-formulas-em-aberto.md:11` | (b) | referência/histórico neutro | `sem delta provisório. Em `LSIM-10`, a resposta "completo, 100% implementado"` |
| 239 | `wyd-sim/docs/questionario-formulas-em-aberto.md:26` | (b) | referência/histórico neutro | `A lista de `LSIM-01` também nomeia **uma fórmula de economia** e o **deslocamento puro** do passo 6. A` |
| 240 | `wyd-sim/docs/questionario-formulas-em-aberto.md:30` | (b) | referência/histórico neutro | `## 2. `Q-SIM-5` — qual é a fórmula de economia? (`LSIM-08`)` |
| 241 | `wyd-sim/docs/questionario-formulas-em-aberto.md:44` | (b) | referência/histórico neutro | `/ C / Deixar economia fora da `0.1.0` / nenhum retrabalho; `LSIM-01` deixa de ser cumprida por inteiro /` |
| 242 | `wyd-sim/docs/questionario-formulas-em-aberto.md:48` | (b) | referência/histórico neutro | `balanceamento nasce no código. `div_round` é o arredondamento único de `LSIM-04`. **Custo:** uma fórmula` |
| 243 | `wyd-sim/docs/questionario-formulas-em-aberto.md:49` | (b) | referência/histórico neutro | `estreita. **Recusa B** por base não provada; **C** por contrariar `LSIM-01` sem decisão do dono.` |
| 244 | `wyd-sim/docs/questionario-formulas-em-aberto.md:51` | (b) | referência/histórico neutro | `## 3. `Q-SIM-6` — qual é a expressão do deslocamento puro? (`LSIM-09`)` |
| 245 | `wyd-sim/docs/questionario-formulas-em-aberto.md:68` | (b) | referência/histórico neutro | `(velocidade, tick, terreno), usa o arredondamento único de `LSIM-04` e não exige dado novo. **Custo:**` |
| 246 | `wyd-sim/docs/questionario-formulas-em-aberto.md:76` | (b) | referência/histórico neutro | `## 4. `Q-SIM-7` — a taxa efetiva de drop (escala e bônus) entra na `0.1.0`? (`LSIM-10`)` |
| 247 | `wyd-sim/docs/questionario-formulas-em-aberto.md:94` | (a) | decisão registrada, coerente com 2026-12-14 | `1. A resposta vira linha fechada em `lacunas.md`, com data e evidência, como em `LSIM-01`–`LSIM-07`.` |
| 248 | `wyd-sim/docs/questionario-formulas-em-aberto.md:95` | (b) | referência/histórico neutro | `2. A fórmula decidida ganha spec em `docs/specs/formulas/`, `formula_version` próprio (`LSIM-02`) e` |
| 249 | `wyd-sim/docs/questionario-formulas-em-aberto.md:96` | (b) | pendência de execução/captura, não de decisão | `   fixture em `crates/wyd-sim/tests/fixtures/sim/<formula>.json` (`LSIM-03`).` |
| 250 | `wyd-sim/lacunas.md:5` | (b) | referência/histórico neutro | `> `LSIM-01` (`Q-SIM-1` = A), `LSIM-04` (`Q-SIM-4` = A), `LSIM-03` (`Q-SIM-3` = A) e `LSIM-02`` |
| 251 | `wyd-sim/lacunas.md:6` | (b) | referência/histórico neutro | `> (`Q-SIM-2` = A). `LSIM-05`–`LSIM-07` abriram em 2026-12-05 para as áreas `G-16`, `G-17` e `G-20` do` |
| 252 | `wyd-sim/lacunas.md:10` | (a) | decisão registrada, coerente com 2026-12-14 | `> alguma. O dono respondeu `LSIM-08` em 2026-12-14, com parâmetro provisório; em `LSIM-09`, decidiu` |
| 253 | `wyd-sim/lacunas.md:12` | (b) | referência/histórico neutro | `> `LSIM-10`, o conteúdo entrega o divisor efetivo e o `sim` só o aplica; o cálculo da escala fica` |
| 254 | `wyd-sim/lacunas.md:31` | (b) | referência/histórico neutro | `/ Forma numérica (`LSIM-08`–`LSIM-10`) / 3 / 1 / 2 /` |
| 255 | `wyd-sim/lacunas.md:38` | (b) | referência/histórico neutro | `/ `LSIM-01` / Quais fórmulas existem na `0.1.0` e qual exemplo numérico prova cada uma? / sem lista, o core inventa cálculo no meio da regra e a cobertura não é medida / produto + arquitetura ...` |
| 256 | `wyd-sim/lacunas.md:39` | (b) | referência/histórico neutro | `/ `LSIM-02` / Como a versão da fórmula acompanha o `content_version` e o que muda quando o dado muda? / `game.character` já carrega `content_version`; cálculo sem versão quebra reprodutibilida...` |
| 257 | `wyd-sim/lacunas.md:40` | (b) | pendência de execução/captura, não de decisão | `/ `LSIM-03` / Onde ficam os vetores de entrada e saída que provam determinismo? / prova de fórmula sem vetor é opinião; o alvo de teste precisa de fixture / QA + `wyd-sim` / fechada (2026-11-23...` |
| 258 | `wyd-sim/lacunas.md:41` | (b) | referência/histórico neutro | `/ `LSIM-04` / Ponto flutuante é permitido, e com que arredondamento? / dano e economia com `f64` divergem entre plataformas; dinheiro é inteiro no `wyd-db` (`P-07`) / arquitetura / fechada (2026-...` |
| 259 | `wyd-sim/lacunas.md:42` | (b) | referência/histórico neutro | `/ `LSIM-05` / **Forja e crafting (`G-16`)**: quais fórmulas existem e como se provam? Decisões: (1) chance de sucesso e perda em caso de falha; (2) custo em item/ouro e tabela de receita; (3) bô...` |
| 260 | `wyd-sim/lacunas.md:43` | (b) | referência/histórico neutro | `/ `LSIM-06` / **Gema e refino (`G-17`)**: qual regra de transformação? Decisões: (1) taxa de sucesso e degradação do item; (2) bônus por gema e limite por peça; (3) custo e item consumido; (...` |
| 261 | `wyd-sim/lacunas.md:44` | (b) | estado de partida/medição | `/ `LSIM-07` / **RNG de paridade (`G-20`)**: o `rand()` do MSVC é reimplementado e onde mora? Decisões: (1) reimplementar byte a byte ou só distribuir igual; (2) ordem de chamadas preservada por ...` |
| 262 | `wyd-sim/lacunas.md:45` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-08` / **Economia (`LSIM-01`)**: qual é a expressão da fórmula de economia? A única regra confirmada no legado é o repasse de 40% do imposto ao dono do castelo; o rateio por cidade não...` |
| 263 | `wyd-sim/lacunas.md:46` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-09` / **Deslocamento puro (`LSIM-01`, passo 6 do esqueleto)**: qual é a expressão do delta de posição? O esqueleto fixa só o contrato (velocidade, tick, terreno; sem colisão, relógio...` |
| 264 | `wyd-sim/lacunas.md:47` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-10` / **Taxa efetiva de drop**: a escala por nível do monstro (`drops.md` §1, item 6) e os bônus de gema/canal/evento (`drops.md` §2) entram na `0.1.0`? Nenhuma das duas tem fórmula pu...` |
| 265 | `wyd-sim/lacunas.md:82` | (a) | decisão registrada, coerente com 2026-12-14 | `Em 2026-12-14 o dono respondeu "completo, 100% implementado" a `LSIM-10`. O sentido não estava no` |
| 266 | `wyd-bots/docs/roadmap/index.md:10` | (b) | referência/histórico neutro | `decidida (`Q-BOT-3` = A) e só fecha com a primeira execução. A fila tem **4 fatias**, uma por página citada abaixo; cada página traz entregável, DoD` |
| 267 | `wyd-bots/docs/proposta-decisoes-bots.md:11` | (b) | referência/histórico neutro | `**Estado:** proposto (2026-11-23). Nenhuma pergunta segue aguardando o dono: `Q-BOT-1`, `Q-BOT-2` e` |
| 268 | `wyd-bots/docs/proposta-decisoes-bots.md:12` | (b) | referência/histórico neutro | ``Q-BOT-3` foram respondidas (= A, §4) e `Q-BOT-4` fechou por **regra vigente** (`Q-BOT-4` = A derivada,` |
| 269 | `wyd-bots/docs/proposta-decisoes-bots.md:21` | (b) | referência/histórico neutro | `sintéticos (`LBOT-02`) fecharam em 2026-11-23 pelas respostas do dono (`Q-BOT-1` e `Q-BOT-2` = A), e o` |
| 270 | `wyd-bots/docs/proposta-decisoes-bots.md:23` | (b) | referência/histórico neutro | `decidida em `Q-BOT-3` = A, mas a lacuna **não fecha** até a primeira medição no CI efêmero.` |
| 271 | `wyd-bots/docs/proposta-decisoes-bots.md:48` | (b) | referência/histórico neutro | `### Q-BOT-1 — Onde o bot roda?` |
| 272 | `wyd-bots/docs/proposta-decisoes-bots.md:92` | (b) | referência/histórico neutro | `/ libera `Q-BOT-2` (onde a fixture mora e como reseta) e `Q-BOT-3` (onde o limiar é medido) / §4 /` |
| 273 | `wyd-bots/docs/proposta-decisoes-bots.md:97` | (b) | referência/histórico neutro | `ficam em `Q-BOT-2` (§4).` |
| 274 | `wyd-bots/docs/proposta-decisoes-bots.md:99` | (b) | referência/histórico neutro | `### Q-BOT-2 — Como nasce a conta e o personagem sintéticos?` |
| 275 | `wyd-bots/docs/proposta-decisoes-bots.md:139` | (b) | referência/histórico neutro | `/ libera `Q-BOT-3`, que mede no ambiente e com o dado já decididos / §4 /` |
| 276 | `wyd-bots/docs/proposta-decisoes-bots.md:146` | (b) | referência/histórico neutro | `### Q-BOT-3 — Qual limiar de carga reprova e o que o bot faz ao atingi-lo?` |
| 277 | `wyd-bots/docs/proposta-decisoes-bots.md:166` | (b) | referência/histórico neutro | ``Q-BOT-1`, com o seed de `Q-BOT-2` e o relatório de `Q-BOT-4`, e mede **P50/P99 de ida e volta**,` |
| 278 | `wyd-bots/docs/proposta-decisoes-bots.md:181` | (b) | referência/histórico neutro | `**6 arquivos novos**, além do seed de `Q-BOT-2`. O gate item 1 (primeiro cenário) e `RF-BOT` continuam` |
| 279 | `wyd-bots/docs/proposta-decisoes-bots.md:182` | (b) | referência/histórico neutro | `pendentes; o `Q-NET-1` continua sendo pré-requisito para interpretar o teto por IP/conexão.` |
| 280 | `wyd-bots/docs/proposta-decisoes-bots.md:190` | (b) | referência/histórico neutro | `/ liberou `Q-NET-1` como próxima pergunta; a medição espera o `wyd-server` e o `Q-NET-1` / §4 /` |
| 281 | `wyd-bots/docs/proposta-decisoes-bots.md:192` | (b) | referência/histórico neutro | `**Não fecha:** `LBOT-03`, o número, o cenário, o runner, o `wyd-server`, o `Q-NET-1`, a telemetria e o` |
| 282 | `wyd-bots/docs/proposta-decisoes-bots.md:195` | (b) | referência/histórico neutro | `### Q-BOT-4 — O que uma execução falha entrega?` |
| 283 | `wyd-bots/docs/proposta-decisoes-bots.md:227` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LBOT-01` / `Q-BOT-1` / fechada em 2026-11-23 (A): ambiente alvo é o job de CI em runner hospedado, com Postgres e servidor descartáveis por execução; B2 passa a `CI efêmero`; homologação ...` |
| 284 | `wyd-bots/docs/proposta-decisoes-bots.md:228` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LBOT-02` / `Q-BOT-2` / fechada em 2026-11-23 (A): seed declarativo em `crates/wyd-db/seeds/dev.sql`, 5 linhas em 5 tabelas, banco recriado por execução; dev-only (`M19`); conta real não é op...` |
| 285 | `wyd-bots/docs/proposta-decisoes-bots.md:229` | (b) | referência/histórico neutro | `/ `LBOT-03` / `Q-BOT-3` / **aberta como medição** (2026-11-23): política A decidida — medir, congelar, parar/drenar/reportar; sem número, sem cenário e sem `Q-NET-1`, a lacuna não fecha. /` |
| 286 | `wyd-bots/docs/proposta-decisoes-bots.md:230` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LBOT-04` / `Q-BOT-4` / fechada em 2026-11-23 (A): **derivada das regras vigentes, sem escolha do usuário** — log estruturado + frame anonimizado no ponto da falha, sem payload/PII; o gate do ...` |
| 287 | `wyd-bots/docs/proposta-decisoes-bots.md:234` | (b) | referência/histórico neutro | `**Nenhuma aguarda o dono; `Q-BOT-1`–`Q-BOT-3` foram respondidas e `Q-BOT-4` derivada em 2026-11-23.**` |
| 288 | `wyd-bots/docs/proposta-decisoes-bots.md:236` | (b) | referência/histórico neutro | `respostas do dono (`Q-BOT-1`/`Q-BOT-2` = A), `LBOT-04` pela regra do próprio gate, sem escolha do` |
| 289 | `wyd-bots/docs/proposta-decisoes-bots.md:237` | (b) | referência/histórico neutro | `usuário, e a política de `LBOT-03` foi fixada por `Q-BOT-3` = A. A pauta em `../../wyd-ops/docs/pauta-de-decisoes-pendentes.md` reúne a ordem das respostas.` |
| 290 | `wyd-bots/docs/proposta-decisoes-bots.md:241` | (b) | referência/histórico neutro | `/ `Q-BOT-1` / `LBOT-01` / A — CI efêmero em runner hospedado, com servidor descartável por execução; resposta do dono em 2026-11-23, decisão registrada e lacuna fechada /` |
| 291 | `wyd-bots/docs/proposta-decisoes-bots.md:242` | (b) | referência/histórico neutro | `/ `Q-BOT-2` / `LBOT-02` / A — seed declarativo em `crates/wyd-db/seeds/dev.sql`, banco recriado por execução; resposta do dono em 2026-11-23, decisão registrada e lacuna fechada /` |
| 292 | `wyd-bots/docs/proposta-decisoes-bots.md:243` | (b) | referência/histórico neutro | `/ `Q-BOT-3` / `LBOT-03` / A — medir e congelar o limiar na primeira execução; ao atingi-lo, parar, drenar e reportar; resposta do dono em 2026-11-23, política registrada e lacuna **aberta como...` |
| 293 | `wyd-bots/docs/proposta-decisoes-bots.md:244` | (b) | referência/histórico neutro | `/ `Q-BOT-4` / `LBOT-04` / A — **derivada das regras vigentes, sem escolha do usuário** (2026-11-23): log estruturado + frame anonimizado no ponto da falha, sem payload/PII /` |
| 294 | `wyd-bots/docs/specs/requisitos.md:47` | (b) | referência/histórico neutro | `- **Contrato:** `LBOT-03`, `Q-BOT-3` = A.` |
| 295 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:32` | (b) | coluna de fase: nenhuma decisão pendente | `/ Em aberto / nenhuma decisão de dono; `environment` está decidido na §8.1 /` |
| 296 | `wyd-bots/wyd-bots-0.1.0.md:46` | (b) | referência/histórico neutro | `/ B2 / ambiente alvo do cenário / bots ← `wyd-ops` / ambiente efêmero ou homologação / nenhum bot em produção sem autorização / **decidido** `LBOT-01` (`Q-BOT-1` = A, 2026-11-23): CI efê...` |
| 297 | `wyd-bots/wyd-bots-0.1.0.md:47` | (b) | referência/histórico neutro | `/ B3 / conta sintética e dado de teste / bots ← `wyd-db` / fixture, não conta real / nenhum dado de jogador / **decidido** `LBOT-02` (`Q-BOT-2` = A, 2026-11-23): seed declarativo em `crates/wyd...` |
| 298 | `wyd-bots/wyd-bots-0.1.0.md:48` | (b) | referência/histórico neutro | `/ B4 / limiar de carga e o que reprova / bots → QA / perfil, duração e limiar medido/congelado; ao atingir, parar, drenar e reportar / número medido, não prometido / **política decidida** `Q...` |
| 299 | `wyd-bots/wyd-bots-0.1.0.md:49` | (b) | referência/histórico neutro | `/ B5 / isolamento entre execuções / bots garante / ambiente descartável por execução / sem estado global entre cenários / **decidido** `LBOT-02` (`Q-BOT-2` = A, 2026-11-23): banco recriado po...` |
| 300 | `wyd-bots/wyd-bots-0.1.0.md:64` | (b) | referência/histórico neutro | ``lacunas.md`: `LBOT-01` (ambiente alvo) fechou em 2026-11-23 por resposta do dono (`Q-BOT-1` = A): CI` |
| 301 | `wyd-bots/wyd-bots-0.1.0.md:66` | (b) | referência/histórico neutro | `(`Q-BOT-2` = A): seed declarativo em `crates/wyd-db/seeds/dev.sql` (planejado), banco recriado por execução. Segue` |
| 302 | `wyd-bots/wyd-bots-0.1.0.md:67` | (b) | referência/histórico neutro | `aberta `LBOT-03` (limiar de carga), mas com a **política** fixada em 2026-11-23 por `Q-BOT-3` = A:` |
| 303 | `wyd-bots/wyd-bots-0.1.0.md:77` | (b) | referência/histórico neutro | `   reprova depois da primeira medição que congela o limiar (`Q-BOT-3` = A).` |
| 304 | `wyd-bots/wyd-bots-0.1.0.md:78` | (b) | referência/histórico neutro | `2. `LBOT-01` decidida em 2026-11-23 (`Q-BOT-1` = A): CI efêmero; nenhum bot roda em produção por` |
| 305 | `wyd-bots/lacunas.md:4` | (b) | referência/histórico neutro | `> impacto e estado. `LBOT-04` fechou em 2026-11-23 por **regra vigente** (`Q-BOT-4` = A derivada),` |
| 306 | `wyd-bots/lacunas.md:6` | (b) | referência/histórico neutro | `> (`Q-BOT-1` = A: CI efêmero; `Q-BOT-2` = A: seed declarativo em `crates/wyd-db/seeds/dev.sql`, planejado).` |
| 307 | `wyd-bots/lacunas.md:7` | (b) | referência/histórico neutro | `> `Q-BOT-3` = A fixou a **política** do limiar em 2026-11-23; `LBOT-03` fechou no **escopo de processo**` |
| 308 | `wyd-bots/lacunas.md:33` | (b) | referência/histórico neutro | `/ `LBOT-01` / Em que ambiente o bot roda: efêmero do CI, homologação ou máquina local? / bot em produção simula jogador real e distorce métrica; bot em CI efêmero precisa de servidor comple...` |
| 309 | `wyd-bots/lacunas.md:34` | (b) | referência/histórico neutro | `/ `LBOT-02` / Como nasce a conta e o personagem sintético de cada cenário? / conta real ou banco compartilhado produz teste não reprodutível e risco de dado pessoal / `wyd-db` + QA / fechada (2...` |
| 310 | `wyd-launcher/docs/proposta-decisoes-launcher.md:11` | (b) | referência/histórico neutro | `**Estado:** proposto (2026-11-23). Nenhuma pergunta segue aberta; `Q-LCH-1`–`Q-LCH-4` foram respondidas` |
| 311 | `wyd-launcher/docs/proposta-decisoes-launcher.md:19` | (b) | referência/histórico neutro | `respostas do dono (`Q-LCH-1`–`Q-LCH-4` = A).` |
| 312 | `wyd-launcher/docs/proposta-decisoes-launcher.md:43` | (b) | referência/histórico neutro | `### Q-LCH-1 — Qual é o formato do manifesto?` |
| 313 | `wyd-launcher/docs/proposta-decisoes-launcher.md:85` | (b) | referência/histórico neutro | `/ libera `Q-LCH-3`, que assina o formato já fixado / §4 /` |
| 314 | `wyd-launcher/docs/proposta-decisoes-launcher.md:89` | (b) | referência/histórico neutro | ``Q-LCH-4`), a implementação do manifesto, `release.yml`/`/admin/launcher` e qualquer `LPRT-*`.` |
| 315 | `wyd-launcher/docs/proposta-decisoes-launcher.md:91` | (b) | referência/histórico neutro | `### Q-LCH-2 — De onde vem a lista de canais e o estado de cada um?` |
| 316 | `wyd-launcher/docs/proposta-decisoes-launcher.md:134` | (b) | referência/histórico neutro | `/ libera `Q-LCH-4`, última pergunta do launcher / §4 /` |
| 317 | `wyd-launcher/docs/proposta-decisoes-launcher.md:136` | (b) | referência/histórico neutro | `**Não fechou:** `LLCH-04` à época (pacote/release, `wyd-ops`; fechada depois por `Q-LCH-4`), a rota/BFF,` |
| 318 | `wyd-launcher/docs/proposta-decisoes-launcher.md:140` | (b) | referência/histórico neutro | `### Q-LCH-3 — O manifesto é assinado e o launcher verifica?` |
| 319 | `wyd-launcher/docs/proposta-decisoes-launcher.md:184` | (b) | referência/histórico neutro | `/ libera `Q-LCH-4`, que assina o pacote com a mesma chave / §4 /` |
| 320 | `wyd-launcher/docs/proposta-decisoes-launcher.md:187` | (b) | referência/histórico neutro | `e release, `wyd-ops`; fechada depois por `Q-LCH-4`), a cerimônia de chave, o assinador, o verificador,` |
| 321 | `wyd-launcher/docs/proposta-decisoes-launcher.md:190` | (b) | referência/histórico neutro | `### Q-LCH-4 — Como o aplicativo é empacotado e distribuído?` |
| 322 | `wyd-launcher/docs/proposta-decisoes-launcher.md:204` | (b) | referência/histórico neutro | `**Recomendação: A.** É o único formato que entrega atualização e verificação; a assinatura de Q-LCH-3` |
| 323 | `wyd-launcher/docs/proposta-decisoes-launcher.md:212` | (b) | referência/histórico neutro | `updater é a mesma família Ed25519 de `Q-LCH-3`. Não é migration nem código.` |
| 324 | `wyd-launcher/docs/proposta-decisoes-launcher.md:236` | (b) | referência/histórico neutro | `### Decisão de estrutura — decodificador `.wyt` (`Q-LCH-WYT`)` |
| 325 | `wyd-launcher/docs/proposta-decisoes-launcher.md:260` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LLCH-01` / `Q-LCH-1` / fechada em 2026-11-23 (A): JSON versionado e canônico, `sha256` por arquivo, `channel`/`version`/`min_version`; casa com `portal.launcher_release`; manifesto não impleme...` |
| 326 | `wyd-launcher/docs/proposta-decisoes-launcher.md:261` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LLCH-02` / `Q-LCH-2` / fechada em 2026-11-23 (A): portal/publicação com cache local, lendo `game.server_channel`; 0 migration; não implementado. /` |
| 327 | `wyd-launcher/docs/proposta-decisoes-launcher.md:262` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LLCH-03` / `Q-LCH-3` / fechada em 2026-11-23 (A): Ed25519 destacado, verificado antes de aplicar; chave pública no launcher, privada no `wyd-ops`, assinatura irmã; não implementado. /` |
| 328 | `wyd-launcher/docs/proposta-decisoes-launcher.md:263` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LLCH-04` / `Q-LCH-4` / fechada em 2026-11-23 (A): instalador Tauri NSIS + updater Ed25519, publicado pelo `wyd-ops`; 0 migration; não implementado. /` |
| 329 | `wyd-launcher/docs/proposta-decisoes-launcher.md:267` | (b) | referência/histórico neutro | `**`Q-LCH-1`–`Q-LCH-4` foram respondidas; nenhuma lacuna continua aberta e nada foi aplicado.** A pauta em `../../wyd-ops/docs/pauta-de-decisoes-pendentes.md` registra a ordem formato → assinatu...` |
| 330 | `wyd-launcher/docs/proposta-decisoes-launcher.md:272` | (b) | referência/histórico neutro | `/ `Q-LCH-1` / `LLCH-01` / A — JSON versionado e canônico, `sha256` por arquivo, `channel`/`version`/`min_version`; resposta do dono em 2026-11-23, decisão registrada e lacuna fechada /` |
| 331 | `wyd-launcher/docs/proposta-decisoes-launcher.md:273` | (b) | referência/histórico neutro | `/ `Q-LCH-2` / `LLCH-02` / A — portal/publicação com cache local, lendo `game.server_channel`; resposta do dono em 2026-11-23, decisão registrada e lacuna fechada /` |
| 332 | `wyd-launcher/docs/proposta-decisoes-launcher.md:274` | (b) | referência/histórico neutro | `/ `Q-LCH-3` / `LLCH-03` / A — Ed25519 destacado, verificado antes de aplicar; chave pública/`key_id` no launcher, privada no `wyd-ops`, assinatura irmã; resposta do dono em 2026-11-23, decisão...` |
| 333 | `wyd-launcher/docs/proposta-decisoes-launcher.md:275` | (b) | referência/histórico neutro | `/ `Q-LCH-4` / `LLCH-04` / A — instalador Tauri NSIS + updater Ed25519, publicado pelo `wyd-ops`; resposta do dono em 2026-11-23, decisão registrada e lacuna fechada /` |
| 334 | `wyd-launcher/docs/specs/manifesto-e-patch.md:9` | (b) | referência/histórico neutro | `**Estado:** proposto (2026-11-25). O formato e a ordem de verificação estão fixados pelo `ADR-LCH-0001`. **Têm código** a leitura de forma, a conferência de hash, a canonização RFC 8785 e, ...` |
| 335 | `wyd-launcher/docs/specs/manifesto-e-patch.md:15` | (b) | referência/histórico neutro | `Este é o descritor que o `ADR-LCH-0001` nomeia. Ele descreve o **envelope**: como o manifesto é escrito, o que é assinado, em que ordem o launcher verifica e onde cada regra mora no código. **O...` |
| 336 | `wyd-launcher/docs/specs/manifesto-e-patch.md:55` | (b) | referência/histórico neutro | `A assinatura cobre **bytes canônicos**, não o arquivo como ele foi editado. O `ADR-LCH-0001` fixa **RFC 8785 (JCS)**: UTF-8 sem BOM, sem espaço insignificante, chaves ordenadas por unidade de c�...` |
| 337 | `wyd-launcher/docs/specs/manifesto-e-patch.md:302` | (b) | referência/histórico neutro | `- Decisão: `ADR-LCH-0001` (`Q-LCH-1` = A e `Q-LCH-3` = A, 2026-11-23).` |
| 338 | `wyd-launcher/docs/specs/lista-de-canais.md:6` | (b) | referência/histórico neutro | `> Base: `docs/proposta-decisoes-launcher.md` (`Q-LCH-2` = A); `lacunas.md` `LLCH-02`; `docs/specs/requisitos.md` `RF-LCH-005`; `docs/roadmap/WYDLCH-F2.md`; `crates/wyd-db/migrations/0007_game_sessi...` |
| 339 | `wyd-launcher/docs/specs/lista-de-canais.md:9` | (b) | referência/histórico neutro | `**Estado:** proposto (2026-12-02; Q-LC-1/2 aguardam captura; Q-LC-3/4 decididas em 2026-12-06) — **proposta de byte do autor desta página, não decisão do dono.**` |
| 340 | `wyd-launcher/docs/specs/lista-de-canais.md:27` | (b) | referência/histórico neutro | `/ F1 / A lista de canais e o estado vêm do **portal/publicação**, com **cache local** no launcher; o launcher gera o `serverlist.bin` a partir da última lista boa / `Q-LCH-2` = A (2026-11-23), ...` |
| 341 | `wyd-launcher/docs/specs/lista-de-canais.md:35` | (b) | referência/histórico neutro | `A decisão `Q-LCH-2` fixou **fonte** e **dimensões**; ela mesma lista a página` |
| 342 | `wyd-launcher/docs/specs/lista-de-canais.md:71` | (b) | referência/histórico neutro | `realmente faz com o byte é **`H`** — ver `Q-LC-1` em §6.` |
| 343 | `wyd-launcher/docs/specs/lista-de-canais.md:81` | (b) | referência/histórico neutro | `Se o cliente exigir porta, é `Q-LC-2` (§6).` |
| 344 | `wyd-launcher/docs/specs/lista-de-canais.md:107` | (b) | referência/histórico neutro | `A política de **quando** atualizar está fixada em `Q-LC-4` (§6): TTL de 300 s; atualização no start,` |
| 345 | `wyd-launcher/docs/specs/lista-de-canais.md:115` | (b) | referência/histórico neutro | `/ `Q-LC-1` / O cliente lê a célula 0 como **código** ou como **texto**? Ele exibe os 10 grupos ou só os que têm host? / [captura do cliente](../../../wyd-client/docs/specs/captura-da-lista-de-...` |
| 346 | `wyd-launcher/docs/specs/lista-de-canais.md:116` | (b) | referência/histórico neutro | `/ `Q-LC-2` / O cliente precisa de **porta** junto do host? Se sim, qual e de onde vem? / [captura do cliente](../../../wyd-client/docs/specs/captura-da-lista-de-servidores.md) (`P1`/`P2`; **decisã...` |
| 347 | `wyd-launcher/docs/specs/lista-de-canais.md:117` | (b) | referência/histórico neutro | `/ `Q-LC-3` / O `status_url` (≤ 32 caracteres, `F3`) vai para o cliente ou é só do launcher/portal? / **decisão de 2026-12-06: A — só launcher/portal** / o cliente **não** recebe `status_ur...` |
| 348 | `wyd-launcher/docs/specs/lista-de-canais.md:118` | (b) | referência/histórico neutro | `/ `Q-LC-4` / Qual é a política de atualização do cache (TTL, gatilho, versão da lista)? / **decisão de 2026-12-06: A** — TTL de 300 s; gatilho no start, no TTL, no botão **Atualizar** e na...` |
| 349 | `wyd-launcher/docs/specs/lista-de-canais.md:120` | (b) | referência/histórico neutro | `**Superação (2026-12-06):** a formulação anterior que deixava Q-LC-1/Q-LC-2 em aberto ("captura **ou**` |
| 350 | `wyd-launcher/docs/specs/lista-de-canais.md:129` | (b) | referência/histórico neutro | `**Regra de aceite com dúvida aberta:** esta página só vira `aceito` quando `Q-LC-1`/`Q-LC-2` fecharem` |
| 351 | `wyd-launcher/docs/specs/lista-de-canais.md:131` | (b) | referência/histórico neutro | `2026-12-06. Sem a ficha, ela fica `proposto` e a fatia F2 não começa. `Q-LC-3` e `Q-LC-4` foram` |
| 352 | `wyd-launcher/docs/specs/lista-de-canais.md:137` | (b) | referência/histórico neutro | `- [ ] `Q-LC-1` e `Q-LC-2` fechadas por [captura](../../../wyd-client/docs/specs/captura-da-lista-de-servidores.md) com ficha datada — **decisão de 2026-12-06: B**; a opção A (legado de 2026-11...` |
| 353 | `wyd-launcher/docs/specs/lista-de-canais.md:138` | (b) | referência/histórico neutro | `- [ ] `Q-LC-3` e `Q-LC-4` respondidas — **decisão de 2026-12-06: A/A** (só launcher/portal; TTL 300 s + gatilho + `list_version`)` |
| 354 | `wyd-launcher/docs/specs/lista-de-canais.md:165` | (b) | referência/histórico neutro | `  (`H`, `Q-LC-1`/`Q-LC-2`).` |
| 355 | `wyd-launcher/docs/specs/lista-de-canais.md:166` | (b) | referência/histórico neutro | `- Fixa TTL, gatilho e versão da lista em `Q-LC-4` (TTL 300 s; `list_version` em sidecar); não fixa o layout além de `E1`–`E9`.` |
| 356 | `wyd-launcher/docs/specs/lista-de-canais.md:172` | (b) | referência/histórico neutro | `- Decisão: `Q-LCH-2` = A (2026-11-23), `docs/proposta-decisoes-launcher.md`.` |
| 357 | `wyd-launcher/docs/specs/lista-de-canais.md:174` | (b) | referência/histórico neutro | `- Captura que fecha `Q-LC-1`/`Q-LC-2`: [`captura-da-lista-de-servidores.md`](../../../wyd-client/docs/specs/captura-da-lista-de-servidores.md).` |
| 358 | `wyd-launcher/wyd-launcher-0.1.0.md:44` | (b) | referência/histórico neutro | `/ L1 / manifesto de release (versão, hashes, URL de cada arquivo) / launcher ← `wyd-ops` / JSON versionado e canônico, com hash por arquivo / um manifesto publicado descreve exatamente o que o ...` |
| 359 | `wyd-launcher/wyd-launcher-0.1.0.md:45` | (b) | referência/histórico neutro | `/ L2 / origem da lista de canais e do estado do servidor / launcher ← portal/publicação / rota/BFF lendo `game.server_channel` + presença, com cache local / canal fora do ar não aparece como ...` |
| 360 | `wyd-launcher/wyd-launcher-0.1.0.md:48` | (b) | referência/histórico neutro | `/ L5 / assinatura do manifesto / launcher verifica / Ed25519 destacado sobre bytes canônicos; chave pública no launcher / manifesto adulterado não aplica patch / **decidido** `LLCH-03` (`Q-LCH-3...` |
| 361 | `wyd-launcher/wyd-launcher-0.1.0.md:49` | (b) | referência/histórico neutro | `/ L6 / entrega do executável ao jogador / `wyd-ops` / instalador Tauri (NSIS) + updater Ed25519 / instalador reproduzível / **decidido** `LLCH-04` (`Q-LCH-4` = A, 2026-11-23): GitHub Releases, up...` |
| 362 | `wyd-launcher/wyd-launcher-0.1.0.md:64` | (b) | referência/histórico neutro | `(`Q-LCH-1` = A: JSON versionado e canônico; `Q-LCH-2` = A: portal/publicação com cache local;` |
| 363 | `wyd-launcher/wyd-launcher-0.1.0.md:65` | (b) | referência/histórico neutro | ``Q-LCH-3` = A: Ed25519 destacado; `Q-LCH-4` = A: instalador NSIS + updater pelo `wyd-ops`).` |
| 364 | `wyd-launcher/wyd-launcher-0.1.0.md:77` | (b) | referência/histórico neutro | `/ Workspace Cargo único (`ADR-OPS-0001`) / `Cargo.toml` da raiz, 11 membros, um lock / `cargo metadata --no-deps` /` |
| 365 | `wyd-launcher/wyd-launcher-0.1.0.md:308` | (b) | referência/histórico neutro | `   (`Q-LCH-1` = A: JSON versionado e canônico).` |
| 366 | `wyd-launcher/wyd-launcher-0.1.0.md:310` | (b) | referência/histórico neutro | `   (`Q-LCH-3` = A: Ed25519 destacado, verificado antes de aplicar).` |
| 367 | `wyd-launcher/lacunas.md:5` | (b) | referência/histórico neutro | `> (`Q-LCH-1`–`Q-LCH-4` = A). `LLCH-05` nasceu em 2026-12-04 com a remoção do `wyd-ops-signer` e` |
| 368 | `wyd-launcher/lacunas.md:29` | (b) | referência/histórico neutro | `/ `LLCH-01` / Qual é o formato do manifesto: campos, hash por arquivo, versão e compatibilidade? / é o contrato do patch; sem ele, launcher e `wyd-client` divergem silenciosamente / arquitetura ...` |
| 369 | `wyd-launcher/lacunas.md:30` | (b) | referência/histórico neutro | `/ `LLCH-02` / De onde vem a lista de canais e o estado de cada um: portal, arquivo publicado ou o próprio servidor? / lista errada manda o jogador para canal morto; o portal já publica a página ...` |
| 370 | `wyd-launcher/lacunas.md:31` | (b) | referência/histórico neutro | `/ `LLCH-03` / O manifesto é assinado, e o launcher verifica a assinatura? / patch adulterado é execução de código arbitrário na máquina do jogador / arquitetura + segurança / fechada (2026-...` |
| 371 | `wyd-launcher/lacunas.md:32` | (b) | referência/histórico neutro | `/ `LLCH-04` / Como o aplicativo é empacotado e distribuído (instalador, atualização do próprio launcher)? / `wyd-ops` publica release; sem formato, a release não tem artefato / `wyd-ops` / fe...` |
| 372 | `GAP_INVENTORY.md:110` | (b) | referência/histórico neutro | `- ADR-ADM-0003 aceito.` |
| 373 | `GAP_INVENTORY.md:224` | (a) | decisão registrada, coerente com 2026-12-14 | `O dono respondeu as oito perguntas em 2026-12-14: `LPRT-03`, `LPRT-06`, `LNET-01`, `LSIM-08`,` |
| 374 | `GAP_INVENTORY.md:225` | (b) | referência/histórico neutro | ``LSIM-09`, `LSIM-10`, o termo do launcher e o rótulo do atalho. As sete perguntas antigas foram` |
| 375 | `GAP_INVENTORY.md:227` | (b) | referência/histórico neutro | `encoding, `LNET-01` espera a medição antes da `N3` e `LSIM-09` espera a fonte. Em `LSIM-10`, o dono` |
| 376 | `checklist-aceite-donos.md:299` | (b) | referência/histórico neutro | `/ `LSIM-08` / `wyd-sim` / parâmetro provisório (recomendação A) /` |
| 377 | `checklist-aceite-donos.md:300` | (b) | referência/histórico neutro | `/ `LSIM-09` / `wyd-sim` / **esperar a fonte antes de implementar**; sem delta provisório /` |
| 378 | `checklist-aceite-donos.md:301` | (b) | referência/histórico neutro | `/ `LSIM-10` / `wyd-sim` / **B** — o conteúdo entrega o divisor efetivo e o `sim` o aplica /` |
| 379 | `checklist-aceite-donos.md:318` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-08` / "`LSIM-08` (economia): que forma numérica o `sim` usa na `0.1.0`?" / A — "Parâmetro provisório, marcado a calibrar (Recommended)"; B — "Esperar a fonte antes de implementar"; C...` |
| 380 | `checklist-aceite-donos.md:319` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-09` / "`LSIM-09` (deslocamento): que forma numérica o `sim` usa na `0.1.0`?" / A — "Delta provisório, marcado a calibrar (Recommended)"; B — "Esperar a fonte antes de implementar"; C ...` |
| 381 | `checklist-aceite-donos.md:322` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `LSIM-10` / "O que \"completo, 100% implementado\" exige para a taxa efetiva de drop (`LSIM-10`) na `0.1.0`?" / A — todo o cálculo no `sim`, com parâmetros provisórios; B — o conteúdo ent...` |
| 382 | `checklist-aceite-donos.md:359` | (b) | referência/histórico neutro | `**7.2.4 `LSIM-08` — forma numérica da economia**` |
| 383 | `checklist-aceite-donos.md:369` | (b) | referência/histórico neutro | `**7.2.5 `LSIM-09` — forma numérica do deslocamento**` |
| 384 | `matriz-de-contratos-entre-os-oito-planos.md:35` | (a) | decisão registrada, coerente com 2026-12-14 | `/ 11 / Vetores dourados de dano e economia / `wyd-sim` (`tests/fixtures/sim/<fórmula>.json`, `LSIM-03`) / `wyd-core` (§4, `combat` e progressão) / sim: cada vetor JSON tem `formula_version`, `co...` |
| 385 | `matriz-de-contratos-entre-os-oito-planos.md:74` | (b) | referência/histórico neutro | `  `S3` com fonte; `LSIM-08` foi decidida com parâmetro provisório. A matriz declara o dono, não o vetor.` |
| 386 | `revisao-dos-oito-planos.md:103` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `wyd-net` / pronto para a fase `N0` após o aceite / `LNET-01` sem medição, com espera pela janela de carga decidida em 2026-12-14 (sem valor provisório); `reconnect`/`routing` removidos em 20...` |
| 387 | `revisao-dos-oito-planos.md:106` | (a) | decisão registrada, coerente com 2026-12-14 | `/ `wyd-sim` / pronto para a fase `S0` após o aceite / `LSIM-08`–`LSIM-10`, decididas em 2026-12-14 (`LSIM-08` com parâmetro provisório; `LSIM-09` espera a fonte, sem delta; `LSIM-10` na opçã...` |
| 388 | `status-planejamento.md:6` | (b) | referência/histórico neutro | `> **fora** da `0.1.0`; o `ADR-OPS-0002` vale a partir da `1.1.0`.` |
| 389 | `status-planejamento.md:48` | (b) | referência/histórico neutro | `/ 22 / Decisões documentadas, justificadas e aprovadas / Feito / 12 decisões respondidas em 2026-11-25; O4/O5 formalizadas em `ADR-OPS-0011`, `ADR-OPS-0007` revisado e `ADR-OPS-0012` criada em 20...` |
| 390 | `status-planejamento.md:175` | (b) | referência/histórico neutro | `- `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0002-hospedagem-producao.md` — ADR da decisão Q-OPS-2 = A, com aplicação ainda pendente` |
| 391 | `status-planejamento.md:185` | (b) | referência/histórico neutro | `**Formalizados em 2026-11-25 por aprovação do dono:** 9 ADRs (`ADR-NET-0001`, `ADR-CORE-0001`,` |
| 392 | `status-planejamento.md:186` | (b) | referência/histórico neutro | ``ADR-SRV-0001`, `ADR-ADM-0001`, `ADR-POR-0001`, `ADR-DOC-0001`, `ADR-CLI-0001`, `ADR-OPS-0001`,` |
| 393 | `status-planejamento.md:187` | (b) | referência/histórico neutro | ``ADR-OPS-0002`) → `aceito`; esta lista é o registro do lote de 2026-11-25, e o total aceito é o do índice global de ADR; as decisões de sistema aprovadas estão em `decisoes-registradas.md` §2.` |
| 394 | `status-planejamento.md:238` | (a) | decisão registrada, coerente com 2026-12-14 | `**Placar do ledger, medido:** lacunas medidas: 147 = 139 fechadas + 8 bloqueadas (`LSIM-08` fechou em 2026-12-14 com forma numérica provisória; `LSIM-09` voltou a bloqueada, por espera da fonte; ...` |
| 395 | `status-planejamento.md:240` | (a) | decisão registrada, coerente com 2026-12-14 | `**O que continua aberto:** `LPRT-03`/`LPRT-06` **bloqueadas por captura não executada** (`ECAP`/`PEER-A1` implementados em 2026-12-03; faltam captura real e segunda leitura), `LNET-01` autorizada ...` |
| 396 | `status-planejamento.md:275` | (b) | referência/histórico neutro | `**Atualização de 2026-11-26:** `D-06`, `Q-SERIE-1`, `Q-SEP-1`, `Q-ALVO-1`–`03`, `OPS-03.1`–`OPS-03.5` e` |
| 397 | `status-planejamento.md:276` | (b) | referência/histórico neutro | ``OPS-05` têm resposta do dono registrada (§11); O4/O5 foram formalizados em `ADR-OPS-0011` e no` |
| 398 | `status-planejamento.md:277` | (b) | referência/histórico neutro | ``ADR-OPS-0007` revisado; `Q-SERIE-1` foi implementada e provada como ciclo SQL,` |
| 399 | `status-planejamento.md:278` | (b) | referência/histórico neutro | ``Q-SEP-1` = A′ renomeou os 28 arquivos para `_`, **`CAP-37` foi fechada por `runner_pg` (7/7 em PG17, 2026-11-27)** e` |
| 400 | `status-planejamento.md:290` | (b) | referência/histórico neutro | `/ `Q-SERIE-1` e `Q-SEP-1` apareciam com opções e recomendação diferentes em três páginas do `wyd-ops` / as três páginas citam o documento dono (`serie-e-regras.md` §9 e §9.1) em vez de re...` |
| 401 | `status-planejamento.md:298` | (b) | referência/histórico neutro | `/ `Q-SERIE-1` / B implementada: 28 `down` e ciclo PG17 via `psql` passaram / `wyd-db/migrations/serie-e-regras.md` §9.2 /` |
| 402 | `status-planejamento.md:299` | (b) | referência/histórico neutro | `/ `Q-SEP-1` / **A′ decidida e aplicada**: 28 arquivos renomeados para `_`; todos parseiam / `wyd-db/migrations/serie-e-regras.md` §9.1 /` |
| 403 | `status-planejamento.md:300` | (b) | referência/histórico neutro | `/ `Q-ALVO-1`–`03` / A1 (porta em `127.0.0.1`), B1 (fixture contígua) e papel de teste; `runner_pg` verde 7/7 / `wyd-db/specs/alvos/runner-pg.md` /` |
| 404 | `status-planejamento.md:302` | (b) | referência/histórico neutro | `/ `OPS-03.4`, `OPS-03.5` / aprovados e formalizados em `ADR-OPS-0011` e `ADR-OPS-0007` revisado / `wyd-ops/docs/lacunas.md` §4 /` |
| 405 | `status-planejamento.md:367` | (b) | referência/histórico neutro | `/ `ADR-OPS-0001` / “execução ainda não ocorreu” / mesma decisão, com a medição de 2026-12-04: sem `Cargo.toml` na raiz e 11 `Cargo.lock` /` |
| 406 | `status-planejamento.md:406` | (b) | referência/histórico neutro | `declara a dependência — é a regressão do `ADR-0029` do legado, que existia justamente para impedir duas` |
| 407 | `status-planejamento.md:416` | (b) | referência/histórico neutro | ``ADR-SRV-0003` e `P0-3` por `ADR-POR-0002`, e `D-1`–`D-5` fecharam por `ADR-PRT-0002`, `ADR-SIM-0002` e` |
| 408 | `status-planejamento.md:417` | (b) | referência/histórico neutro | ``ADR-LCH-0002` (todos `aceito` em 2026-12-06; mapa em` |
| 409 | `caminho-critico-das-decisoes.md:51` | (b) | referência/histórico neutro | `/ 5 / Dono do `routing` / `wyd-net` + `wyd-server` / `N2` / a fronteira net/server e o contrato `3` / decide se o roteamento é transporte ou sessão; o resto do net depende disso /` |
| 410 | `wyd-0.1.0.md:6` | (b) | referência/histórico neutro | `> **fora** da `0.1.0`; o `ADR-OPS-0002` vale a partir da `1.1.0`. O que a `0.1.0` entrega é o loop` |
| 411 | `wyd-0.1.0.md:55` | (b) | referência/histórico neutro | `/ `wyd-net` / aberto em 2026-11-22: fronteira, 7 contratos (6 já decididos) e 4 lacunas no total (**1 aberta como medição, 3 fechadas**; `LNET-02`/`LNET-03` por decisão, `LNET-04` por regra vig...` |
| 412 | `wyd-0.1.0.md:58` | (b) | pendência de execução/captura, não de decisão | `/ `wyd-sim` / aberto em 2026-11-22: fronteira, 4 contratos e 4 lacunas (**0 abertas, 0 propostas, 4 fechadas**; `LSIM-02` e `LSIM-03` fecharam por resposta explícita do dono em 2026-11-23); nenhum...` |
| 413 | `wyd-0.1.0.md:61` | (b) | referência/histórico neutro | `/ `wyd-bots` / aberto em 2026-11-22: fronteira, 5 contratos e 4 lacunas (**1 aberta como medição, 3 fechadas**; `LBOT-01`/`LBOT-02` por decisão do dono, `LBOT-04` por regra vigente e a política...` |
| 414 | `wyd-0.1.0.md:73` | (b) | fora do tema (config/auth de outro produto) | `/ `wyd-portal` / 30 / 33 `RF-POR` + 10 `RNF-POR`, 12 fatias `WYDPOR` entregues (F0 `#160`; F1–F11 `#161`–`#171`) / 9 fechadas, 0 abertas / 19 páginas e 22 rotas de API; domínio em `src/bff/do...` |
| 415 | `wyd-0.1.0.md:93` | (a) | decisão registrada, coerente com 2026-12-14 | `por imagem aplicados; workspace Cargo único não executado), `OPS-05` fechada em 2026-11-26, `Q-SKILL-1`` |
| 416 | `wyd-0.1.0.md:110` | (b) | referência/histórico neutro | `/ `docs/guia-documentacao/` / 5 / **5** / `index`, `estilo-e-linguagem`, `estrutura-e-navegacao`, `revisao-e-publicacao` e `imagens-e-evidencias` (lote C); o teto da pasta caiu de 8 para 5 em 2026-...` |
| 417 | `wyd-0.1.0.md:111` | (b) | referência/histórico neutro | `/ `migrations/` / 28 / 38 / `index` escrito em 2026-11-23 (`Q-M33-4`) + **1** página de seção por escrever (`serie-e-regras`) + 38 arquivos, 38 escritos (os seis seeds em 2026-12-03; o `0037` em...` |
| 418 | `wyd-0.1.0.md:144` | (b) | referência/histórico neutro | `/ Raiz / `Cargo.toml` de workspace (ADR-OPS-0001) com 11 membros e **um** `Cargo.lock`; `rust-toolchain.toml` e `Makefile` versionados / `git ls-files Cargo.toml Cargo.lock rust-toolchain.toml Make...` |
| 419 | `wyd-0.1.0.md:190` | (b) | referência/histórico neutro | `/ `ADR-DB-0001` / provisionamento de papel é fase própria, fora da série / 2026-11-17 /` |
| 420 | `wyd-0.1.0.md:191` | (b) | referência/histórico neutro | `/ `ADR-DB-0002` / runner de migrations próprio, com ledger por versão / 2026-11-18 /` |
| 421 | `wyd-0.1.0.md:220` | (b) | referência/histórico neutro | `/ D6 / O plano diretor declara **144** páginas autorais; 84 estavam bloqueadas em 2026-11-18 e **1 segue** depois das 21 de recorte, das 40 `WYDDB-nnn`, da página de capacidade, dos cinco lotes d...` |
| 422 | `wyd-0.1.0.md:410` | (b) | referência/histórico neutro | `**Foco revisto em 2026-11-23, depois de `Q-SRV-5` e `Q-PRT-1`. A ordem de execução daqui para frente é` |
| 423 | `wyd-0.1.0.md:431` | (b) | pendência de execução/captura, não de decisão | ``LAC-POR-09` = A foi o delta `0 abertas / −1 proposta / +1 fechada`; `Q-NET-1` = A não alterou as` |
| 424 | `wyd-0.1.0.md:441` | (b) | referência/histórico neutro | ``Q-NET-1` = A), com execução autorizada e artefato pendente; **6 não entram numa rodada de decisão` |
| 425 | `wyd-0.1.0.md:446` | (b) | referência/histórico neutro | `**quatorze foram respondidas pelo dono** — `Q-NET-2` = A (`LNET-02`), `Q-SIM-1` = A (`LSIM-01`),` |
| 426 | `wyd-0.1.0.md:447` | (b) | referência/histórico neutro | ``Q-SIM-4` = A (`LSIM-04`), `Q-SIM-3` = A (`LSIM-03`), `Q-SIM-2` = A (`LSIM-02`), `Q-BOT-1` = A` |
| 427 | `wyd-0.1.0.md:448` | (b) | referência/histórico neutro | `(`LBOT-01`), `Q-BOT-2` = A (`LBOT-02`), `Q-BOT-3` = A (política de `LBOT-03`), `Q-NET-1` = A (política de` |
| 428 | `wyd-0.1.0.md:449` | (b) | referência/histórico neutro | ``LNET-01`), `Q-LCH-1` = A (`LLCH-01`), `Q-LCH-2` = A (`LLCH-02`), `Q-LCH-3` = A (`LLCH-03`), `Q-LCH-4` =` |
| 429 | `wyd-0.1.0.md:450` | (b) | referência/histórico neutro | `A (`LLCH-04`) e `LAC-POR-09` = A — e **duas foram derivadas das regras vigentes**: `Q-NET-4` = A` |
| 430 | `wyd-0.1.0.md:451` | (b) | referência/histórico neutro | `(`LNET-04`) e `Q-BOT-4` = A (`LBOT-04`); não resta pergunta sem resposta. A autorização da captura (A1 = A, 2026-11-23) e o estado das respostas estão na` |
| 431 | `wyd-0.1.0.md:454` | (b) | referência/histórico neutro | `**Fora da soma.** `wyd-ops` não tem `lacunas.md`; sua pergunta de hospedagem (`Q-OPS-2`,` |
| 432 | `wyd-0.1.0.md:470` | (b) | pendência de execução/captura, não de decisão | `/ **C1. Decidir o que resta do `wyd-db`** / **0 lacunas** (0 abertas, 0 propostas); `Q-CAP-1`, `Q-CAP-2` e `Q-CAP-3` decididas; `Q-DP-2/artefato` definido em A (2026-11-24), `Q-DP-2/validação` pe...` |
| 433 | `wyd-0.1.0.md:475` | (b) | referência/histórico neutro | ``Q-SIM-2`, `Q-SIM-3`, `Q-BOT-1`, `Q-BOT-2`, `Q-BOT-3`, `Q-NET-1`, `Q-LCH-1`, `Q-LCH-2`, `Q-LCH-3`,` |
| 434 | `wyd-0.1.0.md:476` | (b) | referência/histórico neutro | ``Q-LCH-4` e `LAC-POR-09` já foram respondidas (A), e as lacunas de decisão do portal fecharam. Não resta` |
| 435 | `wyd-0.1.0.md:482` | (b) | referência/histórico neutro | `remove o bloqueio do fio; a autorização já foi dada. **C1 não tem decisão de retenção aberta**: `Q-RET-3`` |
| 436 | `wyd-0.1.0.md:483` | (b) | referência/histórico neutro | `foi resolvida em A (2026-11-24); `Q-CAP-1` foi resolvida e a página já existe como `proposto`, com volume pendente;` |
| 437 | `wyd-0.1.0.md:484` | (b) | referência/histórico neutro | ``Q-CAP-2` foi resolvida em A e aplicada na página; `Q-CAP-3` foi resolvida em A e aplicada;` |
| 438 | `wyd-0.1.0.md:485` | (b) | referência/histórico neutro | ``Q-RET-3` foi respondida em A (2026-11-24), sem parecer, e não é mais decisão aberta; `Q-RET-6` e `Q-RET-7` foram respondidas em A (2026-11-24) e suas aplicações continuam pendentes; o **artef...` |
| 439 | `wyd-0.1.0.md:486` | (b) | referência/histórico neutro | `aceita; os expurgos de `Q-RET-1/2/4` têm decisão, mas continuam pendentes de índice/`DELETE`/job e não` |
| 440 | `wyd-0.1.0.md:491` | (b) | referência/histórico neutro | `**Decisão do dono em 2026-11-23:** a próxima sessão é a captura A1; `Q-CAP-1` fica na sequência. A` |
| 441 | `wyd-0.1.0.md:495` | (b) | referência/histórico neutro | `**Reavaliação de 2026-11-24 — `Q-FOCO-1 = D`:** o responsável priorizou a remoção dos bloqueios das` |
| 442 | `wyd-0.1.0.md:499` | (b) | referência/histórico neutro | `**entrada na cena** (`Q-PAG-1 = A`):` |
| 443 | `wyd-0.1.0.md:504` | (b) | referência/histórico neutro | `**19**. Em seguida, as respostas de 2026-11-24 a `Q-BLK-01`–`Q-BLK-03` retiraram três páginas do teto` |
| 444 | `wyd-0.1.0.md:522` | (b) | referência/histórico neutro | `[`pendencias-de-fechamento.md`](wyd-db/pendencias-de-fechamento.md) §3: `Q-RET-3` foi respondida em A` |
| 445 | `wyd-0.1.0.md:524` | (b) | referência/histórico neutro | ``Q-RET-6` foi respondida em A (2026-11-24): financeiro/custódia sem expurgo e `market_notification` lida` |
| 446 | `wyd-0.1.0.md:525` | (b) | referência/histórico neutro | `com 90 dias; a aplicação (índice, job e preservação legal) continua pendente. `Q-RET-7` foi respondida em` |
| 447 | `wyd-0.1.0.md:527` | (b) | referência/histórico neutro | `fornecedor, RPO/RTO, rotina e ensaio continuam pendentes. `Q-CAP-1`, `Q-CAP-2` e `Q-CAP-3` foram` |
| 448 | `wyd-0.1.0.md:529` | (b) | referência/histórico neutro | `matriz de `Q-CAP-2` está aplicada e o sinal de `Q-CAP-3` também. Elas não são lacunas abertas e não são` |
| 449 | `wyd-0.1.0.md:531` | (b) | referência/histórico neutro | `artefato de validação de `Q-DP-2` (A): parecer jurídico escrito, por finalidade; o parecer não existe e` |
| 450 | `wyd-0.1.0.md:532` | (b) | referência/histórico neutro | ``Q-DP-2/validação` continua pendente como registro separado.**` |
| 451 | `wyd-0.1.0.md:537` | (b) | referência/histórico neutro | `Também decidiu as políticas de `Q-IP-3`–`Q-IP-6`, iniciou o pedido externo de `Q-IP-1`/`Q-IP-2` e fixou` |
| 452 | `wyd-0.1.0.md:538` | (b) | referência/histórico neutro | ``Q-IP-2` no escopo B (árvore inteira); o inventário item a item` |
| 453 | `wyd-0.1.0.md:546` | (b) | referência/histórico neutro | ``Q-NET-2` saiu desta fila: o dono respondeu **A** em 2026-11-23 — impor o build-alvo 7662 no handshake,` |
| 454 | `wyd-0.1.0.md:548` | (b) | referência/histórico neutro | ``wyd-net/docs/proposta-decisoes-net.md` §4 e §6. `Q-SIM-3` também saiu: o dono respondeu **A** em` |
| 455 | `wyd-0.1.0.md:549` | (b) | pendência de execução/captura, não de decisão | `2026-11-23 e `LSIM-03` fechou; local e formato estão definidos, mas as fixtures não foram` |
| 456 | `wyd-0.1.0.md:550` | (b) | referência/histórico neutro | `implementadas. `Q-SIM-2` saiu na mesma data: o dono respondeu **A** e `LSIM-02` fechou, com` |
| 457 | `wyd-0.1.0.md:551` | (b) | referência/histórico neutro | ``formula_version` próprio registrado junto do `content_version` usado. `Q-BOT-1` também saiu: o dono` |
| 458 | `wyd-0.1.0.md:552` | (b) | referência/histórico neutro | `respondeu **A** em 2026-11-23 e `LBOT-01` fechou, com o ambiente alvo em CI efêmero; `Q-BOT-2` foi` |
| 459 | `wyd-0.1.0.md:555` | (b) | referência/histórico neutro | ``Q-BOT-2` saiu nesta data: o dono respondeu **A** — seed declarativo em `crates/wyd-db/seeds/dev.sql`,` |
| 460 | `wyd-0.1.0.md:557` | (b) | referência/histórico neutro | `com B3 e B5 decididos; a próxima pergunta do `bots` era `Q-BOT-3` (política de limiar). O seed não foi` |
| 461 | `wyd-0.1.0.md:560` | (b) | referência/histórico neutro | ``Q-LCH-1` saiu nesta data: o dono respondeu **A** — manifesto JSON versionado e canônico, com `sha256`` |
| 462 | `wyd-0.1.0.md:562` | (b) | referência/histórico neutro | `item 1 do gate cumprido; `Q-LCH-3` era a dependente seguinte. O manifesto não foi implementado.` |
| 463 | `wyd-0.1.0.md:564` | (b) | referência/histórico neutro | ``Q-LCH-3` saiu nesta data: o dono respondeu **A** — assinatura Ed25519 destacada sobre os bytes` |
| 464 | `wyd-0.1.0.md:566` | (b) | referência/histórico neutro | `decidido, item 2 do gate cumprido e `X11` **decidida**; `Q-LCH-2` era a pergunta seguinte. A assinatura` |
| 465 | `wyd-0.1.0.md:569` | (b) | referência/histórico neutro | ``Q-LCH-2` saiu nesta data: o dono respondeu **A** — portal/publicação com cache local, lendo` |
| 466 | `wyd-0.1.0.md:572` | (b) | referência/histórico neutro | ``Q-LCH-4` saiu nesta data: o dono respondeu **A** — instalador Tauri (NSIS) + updater Ed25519,` |
| 467 | `wyd-0.1.0.md:576` | (b) | referência/histórico neutro | ``Q-BOT-3` saiu nesta data: o dono respondeu **A** — medir e congelar o limiar na primeira execução no CI` |
| 468 | `wyd-0.1.0.md:581` | (b) | referência/histórico neutro | ``Q-NET-1` saiu nesta data: o dono respondeu **A** — medir e congelar os valores, com a forma do N6 fechada` |
| 469 | `wyd-0.1.0.md:583` | (b) | referência/histórico neutro | `fixando a política de `LNET-01`, que continua aberta como medição. O cenário de `Q-BOT-3` deve declarar o` |
| 470 | `wyd-0.1.0.md:587` | (b) | referência/histórico neutro | ``Q-SIM-4` saiu desta fila: o dono respondeu **A** em 2026-11-23 — aritmética inteira em estado e` |
| 471 | `wyd-0.1.0.md:591` | (b) | referência/histórico neutro | `dinheiro e taxa em inteiro — `P-07`). `LSIM-04` fechou, com o motivo em` |
| 472 | `wyd-0.1.0.md:594` | (b) | referência/histórico neutro | ``Q-SIM-1` também saiu: o dono respondeu **A** na mesma data — fatia vertical com vetor por fórmula` |
| 473 | `wyd-0.1.0.md:596` | (b) | referência/histórico neutro | ``LSIM-01` fechou, com `X4` passando a `decidido`. Depois, o dono respondeu **Q-SIM-3 = A** e **Q-SIM-2 = A**: `LSIM-03`` |
| 474 | `wyd-0.1.0.md:597` | (b) | referência/histórico neutro | `fechou com local/formato dos vetores definidos e `LSIM-02` fechou com a versão de fórmula própria;` |
| 475 | `wyd-0.1.0.md:601` | (b) | referência/histórico neutro | `C; `LNET-01`/`LBOT-03` esperam medição; e A1, autorizada em 2026-11-23, é implementação que destrava a onda C. `Q-NET-4` e `Q-BOT-4` saíram por regra vigente e não voltam à fila.` |
| 476 | `wyd-0.1.0.md:604` | (b) | referência/histórico neutro | `política e a lacuna só fecha com o número medido. `LBOT-03` já tem a política (`Q-BOT-3` = A) e também só` |
| 477 | `wyd-0.1.0.md:615` | (b) | referência/histórico neutro | `/ `LCLI-02` / depende de `Q-IP-1`/`Q-IP-2` (direitos) e da lista do patch; não é escolha isolada / `LCLI-05`/direitos /` |
| 478 | `wyd-0.1.0.md:627` | (b) | referência/histórico neutro | ``Q-LCH-1` = A, `Q-LCH-2` = A, `Q-LCH-3` = A, `Q-LCH-4` = A, `Q-BOT-1` = A, `Q-BOT-2` = A, `Q-BOT-3` = A,` |
| 479 | `wyd-0.1.0.md:628` | (b) | referência/histórico neutro | ``Q-NET-1` = A, `Q-SIM-2` = A, `Q-SIM-3` = A e `LAC-POR-09` = A já foram registradas. Os passos abaixo` |
| 480 | `wyd-0.1.0.md:641` | (b) | referência/histórico neutro | `4. **`LSIM-01`/`LSIM-02`/`LSIM-04` implementadas** — a lista (com o deslocamento puro), a versão da` |
| 481 | `wyd-0.1.0.md:724` | (b) | referência/histórico neutro | `/ X4 / fórmula determinística / `sim` → `core` / função pura, sem I/O / `wyd-sim` / decidido / `LSIM-01`, `LSIM-02`, `LSIM-04` (2026-11-23) /` |
| 482 | `wyd-0.1.0.md:731` | (b) | referência/histórico neutro | `/ X11 / manifesto e patch / `ops` → `launcher` → `client` / manifesto com hash por arquivo / `wyd-launcher` / **decidido em 2026-11-23:** JSON canônico (`Q-LCH-1`) + Ed25519 (`Q-LCH-3`); imple...` |
| 483 | `wyd-0.1.0.md:733` | (b) | referência/histórico neutro | `/ X13 / ambiente de bot / `ops` → `bots` / ambiente efêmero, conta sintética / `wyd-ops` + QA / decidido em 2026-11-23: ambiente em CI efêmero (`Q-BOT-1` = A) e conta/personagem em `seeds/dev....` |
| 484 | `wyd-0.1.0.md:737` | (b) | referência/histórico neutro | `desde 2026-11-23: a lista (`LSIM-01`/`Q-SIM-1`), a versão da fórmula (`LSIM-02`/`Q-SIM-2`) e a aritmética` |
| 485 | `wyd-0.1.0.md:738` | (b) | referência/histórico neutro | `(`LSIM-04`/`Q-SIM-4`) fecharam; falta escrever a fórmula e o vetor, não escolher contrato.` |
| 486 | `wyd-0.1.0.md:750` | (b) | pendência de execução/captura, não de decisão | `/ `sim` ↔ `core` (X4) / `LSIM-01`, `LSIM-02`, `LSIM-03` e `LSIM-04` decididas em 2026-11-23: lista com vetor por fórmula, versão própria da fórmula, local/formato dos vetores e aritmética fi...` |
| 487 | `wyd-0.1.0.md:757` | (b) | referência/histórico neutro | `/ `bots` ↔ `server` (E2E de fio) / código real (B1), ambiente (`B2`) e conta/personagem (`B3`) decididos em 2026-11-23; `Q-BOT-3` fixou a política de carga / o `server`, o cenário, o `seeds/de...` |
| 488 | `wyd-0.1.0.md:765` | (b) | referência/histórico neutro | `/ handshake do fio / `KeyWord` e encoding de texto dependem de captura; build-alvo fixado em 7662 (`Q-PRT-1`) / `LPRT-03`, `LPRT-06` /` |
| 489 | `wyd-0.1.0.md:772` | (a) | decisão registrada, coerente com 2026-12-14 | `**Decisão registrada em 2026-11-23: `Q-SRV-5` = C, com quarentena.** O peer de A1 seria o servidor legado` |
| 490 | `wyd-0.1.0.md:778` | (b) | referência/histórico neutro | ``Q-SRV-5`, **A1 passa a depender da opção A** — peer no `wyd-server`, passo 0 —; B continua recusada por` |
| 491 | `wyd-0.1.0.md:781` | (b) | referência/histórico neutro | `**Decisão de build registrada em 2026-11-23: `Q-PRT-1` = A.** O build-alvo é o cliente **7662**,` |
| 492 | `wyd-0.1.0.md:785` | (b) | referência/histórico neutro | `foi decidida logo depois, na mesma data, por **`Q-NET-2` = A**: a sessão impõe esse build no handshake,` |
| 493 | `wyd-0.1.0.md:810` | (b) | referência/histórico neutro | `/ `wyd-net` / buffer por conexão, classificação de erro e limites / codec falso + porta falsa / duas conexões sem vazamento de estado; flood contido / `bots` conectando / 2 alvos (`integracao`,...` |
| 494 | `wyd-0.1.0.md:831` | (b) | referência/histórico neutro | `/ **B — cálculo** / `sim` com as fórmulas da `0.1.0` e vetores / lista decidida (`LSIM-01`); versão da fórmula decidida (`LSIM-02` = A); formato/local dos vetores decidido (`LSIM-03` = A); **...` |
| 495 | `wyd-0.1.0.md:884` | (b) | estado de partida/medição | `/ crate Rust / `crates/<sistema>/` / o sistema / membros do workspace único da raiz (`ADR-OPS-0001`, 2026-12-04); `wyd-db`, `wyd-launcher`, `wyd-launcher-ui`, `wyd-admin`, `wyd-server` e `wyd-prot...` |
| 496 | `wyd-0.1.0.md:889` | (b) | referência/histórico neutro | `/ peer de captura A1 / `docs/specs/endpoint-de-captura.md` / `wyd-server` + `wyd-protocol` / `Q-SRV-5`/`LSRV-05` decidida em C, com a condição reprovada em 2026-11-23 (§9.1); A1 depende de A /` |
## 3. (i) nove nomes com `-B3 -A3`

| # | arquivo:linha | classe | justificativa | trecho |
|---|---|---|---|---|
| 1 | `wyd-core/docs/planos/reorganizacao-em-camadas.md:71` | (b) | estado de partida/medição | `| módulos de uma linha | `events`, `observability`, `persistence`, `validation` |` |
| 2 | `wyd-core/docs/planos/reorganizacao-em-camadas.md:87` | (b) | estado de partida/medição | `| eventos | `events` | marcador de uma linha |` |
| 3 | `wyd-core/docs/planos/reorganizacao-em-camadas.md:212` | (b) | estado de partida/medição | `| `events/mod.rs` | `porta/eventos.rs` + `adaptador/memoria/barramento.rs` | vira porta com barra` |
| 4 | `wyd-core/docs/planos/reorganizacao-em-camadas.md:291` | (b) | estado de partida/medição | `- **Pergunta:** o que fazer com `events`, `persistence`, `observability` e `validation`, que têm` |
| 5 | `wyd-core/docs/planos/reorganizacao-em-camadas.md:298` | (b) | estado de partida/medição | `| A — seguir o mapa da §4.1 | `events` e `persistence` viram porta com adaptador em memória; ` |
| 6 | `wyd-core/docs/planos/reorganizacao-em-camadas.md:302` | (a) | decisão registrada | `- **Recomendada: B. Escolhida: A (2026-12-14).** Efeito: `events` e `persistence` viram porta com` |
| 7 | `wyd-core/docs/planos/reorganizacao-em-camadas.md:71` | (b) | estado de partida/medição | `| módulos de uma linha | `events`, `observability`, `persistence`, `validation` |` |
| 8 | `wyd-core/docs/planos/reorganizacao-em-camadas.md:88` | (b) | estado de partida/medição | `| persistência | `persistence` | marcador de uma linha |` |
| 9 | `wyd-core/docs/planos/reorganizacao-em-camadas.md:213` | (b) | estado de partida/medição | `| `persistence/mod.rs` | `porta/persistencia.rs` + `adaptador/memoria/repositorio.rs` | porta e a` |
| 10 | `wyd-core/docs/planos/reorganizacao-em-camadas.md:291` | (b) | estado de partida/medição | `- **Pergunta:** o que fazer com `events`, `persistence`, `observability` e `validation`, que têm` |
| 11 | `wyd-core/docs/planos/reorganizacao-em-camadas.md:298` | (b) | estado de partida/medição | `| A — seguir o mapa da §4.1 | `events` e `persistence` viram porta com adaptador em memória; ` |
| 12 | `wyd-core/docs/planos/reorganizacao-em-camadas.md:302` | (a) | decisão registrada | `- **Recomendada: B. Escolhida: A (2026-12-14).** Efeito: `events` e `persistence` viram porta com` |
| 13 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:32` | (b) | estado de partida/medição | `| Decidido | as 17 perguntas de aceite, as fases `N0`–`N5`, o teto de 300 linhas, `LNET-01` = esp` |
| 14 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:33` | (b) | estado de partida/medição | `| Em aberto | nenhuma decisão de dono; a remoção de `reconnect`/`routing` está na §8.1 |` |
| 15 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:72` | (b) | estado de partida/medição | `| módulos de uma linha | `reconnect/mod.rs` e `routing/mod.rs` |` |
| 16 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:88` | (b) | estado de partida/medição | `| reconexão | `reconnect` | marcador de uma linha |` |
| 17 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:193` | (a) | decisão registrada | `| `reconnect/mod.rs` | removido (decisão de 2026-12-14) | reconexão volta com a sessão de jogo,` |
| 18 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:201` | (a) | decisão registrada | `| `N0` verdade | aplicar a remoção de `reconnect` e `routing` (2026-12-14); medir concorrência ` |
| 19 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:258` | (b) | estado de partida/medição | `| reintroduzir `reconnect`/`routing` sem contrato | capacidade prometida e inexistente | removidos` |
| 20 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:265` | (b) | estado de partida/medição | `[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1. A decisão de `reconnect`` |
| 21 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:267` | (a) | decisão registrada | `### 8.1 Decisão registrada — `reconnect` e `routing`` |
| 22 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:269` | (b) | estado de partida/medição | `- **Pergunta:** `reconnect/mod.rs` e `routing/mod.rs` têm 1 linha cada. Eles viram contrato com t` |
| 23 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:275` | (b) | estado de partida/medição | `| A — contrato para `reconnect`, remover `routing` | reconexão vira política com prazo e orça` |
| 24 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:309` | (b) | estado de partida/medição | `sessão única é provada sob concorrência e `reconnect`/`routing` têm decisão explícita.` |
| 25 | `GAP_INVENTORY.md:233` | (b) | estado de partida/medição | `em memória), net **B** (remoção de `reconnect`/`routing`), server **A** (remoção de `config`/`auth`),` |
| 26 | `revisao-dos-oito-planos.md:103` | (b) | estado de partida/medição | `| `wyd-net` | pronto para a fase `N0` após o aceite | `LNET-01` sem medição, com espera pela janela de carga decidid` |
| 27 | `revisao-dos-oito-planos.md:112` | (b) | estado de partida/medição | `com adaptador em memória), `wyd-net` = B (remoção de `reconnect`/`routing`), `wyd-server` = A (remoção` |
| 28 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:32` | (b) | estado de partida/medição | `| Decidido | as 17 perguntas de aceite, as fases `N0`–`N5`, o teto de 300 linhas, `LNET-01` = esp` |
| 29 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:33` | (b) | estado de partida/medição | `| Em aberto | nenhuma decisão de dono; a remoção de `reconnect`/`routing` está na §8.1 |` |
| 30 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:72` | (b) | estado de partida/medição | `| módulos de uma linha | `reconnect/mod.rs` e `routing/mod.rs` |` |
| 31 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:89` | (b) | estado de partida/medição | `| roteamento | `routing` | marcador de uma linha |` |
| 32 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:194` | (a) | decisão registrada | `| `routing/mod.rs` | removido (decisão de 2026-12-14) | rota pertence ao servidor |` |
| 33 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:201` | (a) | decisão registrada | `| `N0` verdade | aplicar a remoção de `reconnect` e `routing` (2026-12-14); medir concorrência ` |
| 34 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:258` | (b) | estado de partida/medição | `| reintroduzir `reconnect`/`routing` sem contrato | capacidade prometida e inexistente | removidos` |
| 35 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:265` | (b) | estado de partida/medição | `[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1. A decisão de `reconnect`` |
| 36 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:267` | (a) | decisão registrada | `### 8.1 Decisão registrada — `reconnect` e `routing`` |
| 37 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:269` | (b) | estado de partida/medição | `- **Pergunta:** `reconnect/mod.rs` e `routing/mod.rs` têm 1 linha cada. Eles viram contrato com t` |
| 38 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:275` | (b) | estado de partida/medição | `| A — contrato para `reconnect`, remover `routing` | reconexão vira política com prazo e orça` |
| 39 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:280` | (b) | estado de partida/medição | `  volta com a sessão de jogo, na `N4`, e `routing` fica no servidor. Custo aceito: a política de` |
| 40 | `wyd-net/docs/planos/reorganizacao-em-camadas.md:309` | (b) | estado de partida/medição | `sessão única é provada sob concorrência e `reconnect`/`routing` têm decisão explícita.` |
| 41 | `GAP_INVENTORY.md:233` | (b) | estado de partida/medição | `em memória), net **B** (remoção de `reconnect`/`routing`), server **A** (remoção de `config`/`auth`),` |
| 42 | `checklist-aceite-donos.md:47` | (b) | estado de partida/medição | `| [`WYD-NET`](wyd-net/docs/planos/reorganizacao-em-camadas.md) | camadas §4 · fases `N0`–`N5` §5 · testes **85/80**` |
| 43 | `checklist-aceite-donos.md:74` | (b) | estado de partida/medição | `| `wyd-net` | Dono do `routing` | A: fica no net com contrato; B: vai para o server; C: sai do escopo | muda a §4 e a fa` |
| 44 | `checklist-aceite-donos.md:112` | (b) | estado de partida/medição | `| `wyd-net` | Dono do `routing` | **A** — fica no net, com contrato | o server não roteia; a §4 ganha a porta |` |
| 45 | `checklist-aceite-donos.md:181` | (b) | estado de partida/medição | `| F3 | Cada uma das 25 decisões tem estado: a opção escolhida, ou `sem resposta` com a data | §6, na célula de deci` |
| 46 | `checklist-aceite-donos.md:236` | (a) | decisão registrada | `| `wyd-net` | dono do `wyd-net` | 2026-12-14 | limite (A), reconexão (A), `routing` (A) | aceito com ressalva | `Q2`, `` |
| 47 | `matriz-de-contratos-entre-os-oito-planos.md:61` | (b) | estado de partida/medição | `As demais decisões de contrato já estavam no checklist: dono do `routing` (`wyd-net`), política de` |
| 48 | `revisao-dos-oito-planos.md:103` | (b) | estado de partida/medição | `| `wyd-net` | pronto para a fase `N0` após o aceite | `LNET-01` sem medição, com espera pela janela de carga decidid` |
| 49 | `revisao-dos-oito-planos.md:112` | (b) | estado de partida/medição | `com adaptador em memória), `wyd-net` = B (remoção de `reconnect`/`routing`), `wyd-server` = A (remoção` |
| 50 | `caminho-critico-das-decisoes.md:27` | (b) | estado de partida/medição | `  1 captura -> 2 perfil -> 5 routing -> 9 prioridade -> 15 composição -> 22 carga -> 23 primeiro sistema` |
| 51 | `caminho-critico-das-decisoes.md:51` | (b) | estado de partida/medição | `| 5 | Dono do `routing` | `wyd-net` + `wyd-server` | `N2` | a fronteira net/server e o contrato `3` | decide se o r` |
| 52 | `caminho-critico-das-decisoes.md:58` | (b) | estado de partida/medição | `| 12 | Política de reconexão | `wyd-net` | `N2` | o teste de concorrência em `session/` | é interna ao net e po` |
| 53 | `caminho-critico-das-decisoes.md:128` | (b) | estado de partida/medição | `| 5 e 12 | `routing` e reconexão mudam a mesma fase `N2` e a mesma pasta `session/` |` |
| 54 | `wyd-server/docs/planos/plano-de-testes.md:13` | (b) | estado de partida/medição | `| Unitário | `src/**` (`#[cfg(test)]`) | config, token, health e validação | memória |` |
| 55 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:32` | (b) | estado de partida/medição | `| Decidido | as 17 perguntas de aceite, as fases `R0`–`R7`, a ligação do core na `R4` (opç�` |
| 56 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:33` | (b) | estado de partida/medição | `| Em aberto | nenhuma decisão de dono; a remoção de `config`/`auth` está na §8.1 |` |
| 57 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:86` | (b) | estado de partida/medição | `| configuração e sondas | `config`, `bootstrap`, `status` | implementado; `config` é marcador` |
| 58 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:98` | (b) | estado de partida/medição | ``config` e `auth` de uma linha são dívidas: a configuração real está em `bootstrap/sondas`,` |
| 59 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:99` | (a) | decisão registrada | `autenticação de controle está em `control`. A decisão de 2026-12-14 removeu as duas: `config` |
| 60 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:213` | (b) | estado de partida/medição | `| `config/mod.rs` (1 linha), `status.rs` | `bootstrap/configuracao.rs` | `config` sai (decisão` |
| 61 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:228` | (a) | decisão registrada | `| `R0` verdade | medir módulos; aplicar a remoção de `config`/`auth` (2026-12-14); mapear ca` |
| 62 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:235` | (b) | estado de partida/medição | `| `R7` guarda e documentação | teste de importação; guarda de 300 linhas que reprova por no` |
| 63 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:325` | (b) | estado de partida/medição | `[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1. A decisão de `config`` |
| 64 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:327` | (a) | decisão registrada | `### 8.1 Decisão registrada — `config` e `auth`` |
| 65 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:329` | (b) | estado de partida/medição | `- **Pergunta:** `config/mod.rs` e `auth/mod.rs` têm 1 linha cada. Eles viram contrato ou saem?` |
| 66 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:336` | (b) | estado de partida/medição | `| B — `config` tipado, remover `auth` | as 18 chaves ganham um tipo único; `auth` sai | cria` |
| 67 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:340` | (b) | estado de partida/medição | `  configuração fica em `bootstrap/sondas` e o token em `control`. Custo aceito: `config` nasc` |
| 68 | `wyd-bots/docs/planos/plano-de-testes.md:13` | (b) | estado de partida/medição | `| Contrato | `tests/contrato.rs` | config, relatório e executor pela API pública | frames sintéticos |` |
| 69 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:82` | (b) | estado de partida/medição | `| configuração | `config` | lê parâmetros |` |
| 70 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:88` | (a) | decisão registrada | `2026-12-14, registrada na §8.1. Hoje o ambiente real está espalhado entre `config` e `scenario_r` |
| 71 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:154` | (b) | estado de partida/medição | `└── bootstrap/                 config, CLI e composição` |
| 72 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:166` | (b) | estado de partida/medição | `| `bootstrap` | config, CLI e composição | não contém regra de cenário |` |
| 73 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:183` | (b) | estado de partida/medição | `| `config/mod.rs` | `bootstrap/configuracao.rs` | configuração no bootstrap |` |
| 74 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:239` | (b) | estado de partida/medição | `nunca escondida em `config`.` |
| 75 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:267` | (b) | estado de partida/medição | `| B — remover | ambiente fica em `config` e `scenario_runner` | menos código; a `B3` cria o du` |
| 76 | `wyd-launcher/docs/planos/plano-de-testes.md:73` | (b) | estado de partida/medição | `- `.pre-commit-config.yaml`: `trailing-whitespace` e `end-of-file-fixer` excluem o mesmo caminho.` |
| 77 | `wyd-launcher/docs/planos/reorganizacao-em-camadas.md:200` | (b) | estado de partida/medição | `| `L1` testes primeiro | fixar vetores de canonização, assinatura, hash, patch, serverlist ` |
| 78 | `GAP_INVENTORY.md:199` | (b) | estado de partida/medição | `- next.config ganhou headers X-Robots-Tag para /personagem/*.` |
| 79 | `GAP_INVENTORY.md:233` | (b) | estado de partida/medição | `em memória), net **B** (remoção de `reconnect`/`routing`), server **A** (remoção de `config`/`auth`),` |
| 80 | `GAP_INVENTORY.md:284` | (b) | estado de partida/medição | `  monta `WYD_ADMIN_TEST_URL` (superusuário, a partir do `docker compose config`, sem imprimir valor) e` |
| 81 | `GAP_INVENTORY.md:338` | (b) | estado de partida/medição | `- next.config ganhou headers X-Robots-Tag para /personagem/*.` |
| 82 | `matriz-de-contratos-entre-os-oito-planos.md:28` | (b) | estado de partida/medição | `| 4 | Portas e transporte | `wyd-server` (§7) | `wyd-bots` (§7); `wyd-launcher` e a UI não usam CPSo` |
| 83 | `revisao-dos-oito-planos.md:113` | (b) | estado de partida/medição | `de `config`/`auth`), `wyd-sim` = A (remoção de `economy`/`movement` e `fixtures` em `tests/comum/`) e` |
| 84 | `wyd-0.1.0.md:251` | (b) | estado de partida/medição | `- [x] Criar `.github/ISSUE_TEMPLATE/` com `bug`, `planejamento`, `decisao`, `tarefa` e `config.yml`,` |
| 85 | `wyd-0.1.0.md:928` | (b) | estado de partida/medição | `dos três arquivos duplica o Dockerfile. Medido: `docker compose config` sem` |
| 86 | `wyd-0.1.0.md:943` | (b) | estado de partida/medição | ``docker compose config` sem `--profile gate` não o lista. Medido em 2026-11-23: exit 0,` |
| 87 | `wyd-0.1.0.md:1051` | (b) | estado de partida/medição | `│   └── bin/<sistema>.rs       # composição: lê config, monta adapter e chama aplicação` |
| 88 | `wyd-protocol/docs/planos/reorganizacao-em-camadas.md:78` | (b) | estado de partida/medição | ``payload/` separa por assunto (`auth`, `character`, `combat`, `commerce`, `inventory`, `moveme` |
| 89 | `wyd-protocol/docs/planos/reorganizacao-em-camadas.md:180` | (b) | estado de partida/medição | `| `payload/auth.rs` | `payload/autenticacao.rs` | um payload por assunto, nome em português ` |
| 90 | `wyd-protocol/docs/planos/reorganizacao-em-camadas.md:267` | (b) | estado de partida/medição | `| login e seleção | `auth`, `character` | autenticação e sessão são do `wyd-server` |` |
| 91 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:32` | (b) | estado de partida/medição | `| Decidido | as 17 perguntas de aceite, as fases `R0`–`R7`, a ligação do core na `R4` (opç�` |
| 92 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:33` | (b) | estado de partida/medição | `| Em aberto | nenhuma decisão de dono; a remoção de `config`/`auth` está na §8.1 |` |
| 93 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:96` | (b) | estado de partida/medição | `| autenticação | `auth` | marcador de uma linha |` |
| 94 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:98` | (b) | estado de partida/medição | ``config` e `auth` de uma linha são dívidas: a configuração real está em `bootstrap/sondas`,` |
| 95 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:100` | (b) | estado de partida/medição | ``bootstrap/configuracao.rs` e `auth` para `dominio/controle.rs` (registro na §8.1).` |
| 96 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:215` | (a) | decisão registrada | `| `auth/mod.rs` (1 linha) | `dominio/controle.rs` | `auth` sai (decisão de 2026-12-14); a aute` |
| 97 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:228` | (a) | decisão registrada | `| `R0` verdade | medir módulos; aplicar a remoção de `config`/`auth` (2026-12-14); mapear ca` |
| 98 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:325` | (b) | estado de partida/medição | `[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1. A decisão de `config`` |
| 99 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:327` | (a) | decisão registrada | `### 8.1 Decisão registrada — `config` e `auth`` |
| 100 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:329` | (b) | estado de partida/medição | `- **Pergunta:** `config/mod.rs` e `auth/mod.rs` têm 1 linha cada. Eles viram contrato ou saem?` |
| 101 | `wyd-server/docs/planos/reorganizacao-em-camadas.md:336` | (b) | estado de partida/medição | `| B — `config` tipado, remover `auth` | as 18 chaves ganham um tipo único; `auth` sai | cria` |
| 102 | `GAP_INVENTORY.md:203` | (b) | estado de partida/medição | `2. **P5 (limpeza e documentos) — CONCLUÍDO (2026-12-13).** O alias `assert` virou `afirmar` (17 arquivos de `src/`); `componen` |
| 103 | `GAP_INVENTORY.md:233` | (b) | estado de partida/medição | `em memória), net **B** (remoção de `reconnect`/`routing`), server **A** (remoção de `config`/`auth`),` |
| 104 | `GAP_INVENTORY.md:355` | (b) | estado de partida/medição | `  encontrando `auth/auth.ts`, `aplicacao/caso_de_uso/{conta,cms,admin}.ts`, `aplicacao/caso_de_uso/mercado/*`` |
| 105 | `GAP_INVENTORY.md:377` | (b) | estado de partida/medição | `- **Guarda do `wyd-db` estava vermelha.** `adaptador/postgres/portal/auth.rs` tinha 306 linhas e` |
| 106 | `GAP_INVENTORY.md:379` | (b) | estado de partida/medição | `  `portal/login.rs`; `auth.rs` ficou com 199 linhas e a guarda passou.` |
| 107 | `GAP_INVENTORY.md:399` | (b) | estado de partida/medição | `  `monitoramento.md`, `consumo-do-banco.md`, `adr-por-0002` (quatro pontos), `threat-model-auth-portal.md`,` |
| 108 | `matriz-de-contratos-entre-os-oito-planos.md:44` | (b) | estado de partida/medição | `| 9 | `wyd-protocol` §9 | tabela de payloads só com os nomes de hoje | cabeçalho diz que o nome é d` |
| 109 | `revisao-dos-oito-planos.md:113` | (b) | estado de partida/medição | `de `config`/`auth`), `wyd-sim` = A (remoção de `economy`/`movement` e `fixtures` em `tests/comum/`) e` |
| 110 | `wyd-0.1.0.md:73` | (b) | estado de partida/medição | `| `wyd-portal` | 30 | 33 `RF-POR` + 10 `RNF-POR`, 12 fatias `WYDPOR` entregues (F0 `#160`; F1–F11 `#161`–`#171`) | 9 fechadas, 0 a` |
| 111 | `wyd-0.1.0.md:1073` | (b) | estado de partida/medição | `├── src/<módulo>/              # auth, banco, bff, admin, cache, monitoramento, observabilidade` |
| 112 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:33` | (b) | estado de partida/medição | `| Decidido | as 17 perguntas de aceite, as fases `S0`–`S5`, o piso de 90% na `S1`, `LSIM-08`/`LSI` |
| 113 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:77` | (b) | estado de partida/medição | `O crate já tem uma separação inicial por domínio (`damage`, `accuracy`, `drop`, `economy`,` |
| 114 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:79` | (b) | estado de partida/medição | `fixtures no mesmo arquivo. `fixtures` e `economy`/`movement` têm módulos de uma linha, o que` |
| 115 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:89` | (b) | estado de partida/medição | `| economia e arredondamento | `economy` | módulo mínimo; conferir antes de ampliar |` |
| 116 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:111` | (b) | estado de partida/medição | ``economy` e `movement` “não foram decididas nem provadas”. O `lacunas.md` §5 registra `LSIM-` |
| 117 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:172` | (a) | decisão registrada | `A decisão de 2026-12-14 tira `economy` e `movement` do crate até a `S3`; as duas linhas da árvo` |
| 118 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:193` | (b) | estado de partida/medição | `| `economy/mod.rs` (1 linha) | removido; volta como `dominio/economia.rs` + `modelo/dinheiro.rs` n` |
| 119 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:277` | (a) | decisão registrada | `### 8.1 Decisão registrada — `economy`, `movement` e `fixtures`` |
| 120 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:279` | (b) | estado de partida/medição | `- **Pergunta:** `economy/mod.rs`, `movement/mod.rs` e `fixtures/mod.rs` têm 1 linha cada. O que f` |
| 121 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:285` | (b) | estado de partida/medição | `| A — remover `economy` e `movement`, mover `fixtures` para `tests/comum/` | o crate só expõe ` |
| 122 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:286` | (b) | estado de partida/medição | `| B — implementar `economy` e `movement` com parâmetro provisório | as duas famílias existem ` |
| 123 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:289` | (a) | decisão registrada | `- **Recomendada: A. Escolhida: A (2026-12-14).** Efeito: `economy` e `movement` saem do crate e` |
| 124 | `GAP_INVENTORY.md:234` | (b) | estado de partida/medição | `sim **A** (remoção de `economy`/`movement` e `fixtures` em `tests/comum/`) e bots **A** (`environment`` |
| 125 | `matriz-de-contratos-entre-os-oito-planos.md:73` | (a) | decisão registrada | `- Os vetores de economia não existem: `economy` saiu do crate em 2026-12-14 (decisão A) e volta na` |
| 126 | `revisao-dos-oito-planos.md:113` | (b) | estado de partida/medição | `de `config`/`auth`), `wyd-sim` = A (remoção de `economy`/`movement` e `fixtures` em `tests/comum/`) e` |
| 127 | `wyd-protocol/docs/planos/reorganizacao-em-camadas.md:78` | (b) | estado de partida/medição | ``payload/` separa por assunto (`auth`, `character`, `combat`, `commerce`, `inventory`, `moveme` |
| 128 | `wyd-protocol/docs/planos/reorganizacao-em-camadas.md:181` | (b) | estado de partida/medição | `| `payload/{character,combat,commerce,inventory,movement,quest,scene,ui}.rs` | `payload/{pers` |
| 129 | `wyd-protocol/docs/planos/reorganizacao-em-camadas.md:270` | (b) | estado de partida/medição | `| movimento e cena | `movement`, `scene` | colisão e pathfinding são do `wyd-core` |` |
| 130 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:33` | (b) | estado de partida/medição | `| Decidido | as 17 perguntas de aceite, as fases `S0`–`S5`, o piso de 90% na `S1`, `LSIM-08`/`LSI` |
| 131 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:78` | (b) | estado de partida/medição | ``movement`, `regen`, `xp`, `arithmetic`), mas `scenario` junta entrada, execução e comparação d` |
| 132 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:79` | (b) | estado de partida/medição | `fixtures no mesmo arquivo. `fixtures` e `economy`/`movement` têm módulos de uma linha, o que` |
| 133 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:90` | (b) | estado de partida/medição | `| movimento e distância | `movement` | módulo mínimo; conferir antes de ampliar |` |
| 134 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:111` | (b) | estado de partida/medição | ``economy` e `movement` “não foram decididas nem provadas”. O `lacunas.md` §5 registra `LSIM-` |
| 135 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:172` | (a) | decisão registrada | `A decisão de 2026-12-14 tira `economy` e `movement` do crate até a `S3`; as duas linhas da árvo` |
| 136 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:194` | (b) | estado de partida/medição | `| `movement/mod.rs` (1 linha) | removido; volta como `dominio/movimento.rs` na `S3` | sai em 2026-` |
| 137 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:277` | (a) | decisão registrada | `### 8.1 Decisão registrada — `economy`, `movement` e `fixtures`` |
| 138 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:279` | (b) | estado de partida/medição | `- **Pergunta:** `economy/mod.rs`, `movement/mod.rs` e `fixtures/mod.rs` têm 1 linha cada. O que f` |
| 139 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:285` | (b) | estado de partida/medição | `| A — remover `economy` e `movement`, mover `fixtures` para `tests/comum/` | o crate só expõe ` |
| 140 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:286` | (b) | estado de partida/medição | `| B — implementar `economy` e `movement` com parâmetro provisório | as duas famílias existem ` |
| 141 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md:289` | (a) | decisão registrada | `- **Recomendada: A. Escolhida: A (2026-12-14).** Efeito: `economy` e `movement` saem do crate e` |
| 142 | `GAP_INVENTORY.md:234` | (b) | estado de partida/medição | `sim **A** (remoção de `economy`/`movement` e `fixtures` em `tests/comum/`) e bots **A** (`environment`` |
| 143 | `revisao-dos-oito-planos.md:113` | (b) | estado de partida/medição | `de `config`/`auth`), `wyd-sim` = A (remoção de `economy`/`movement` e `fixtures` em `tests/comum/`) e` |
| 144 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:31` | (b) | estado de partida/medição | `| Decidido | as 17 perguntas de aceite, as fases `B0`–`B6`, o perfil de 100 bots por runner, o j` |
| 145 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:32` | (b) | estado de partida/medição | `| Em aberto | nenhuma decisão de dono; `environment` está decidido na §8.1 |` |
| 146 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:70` | (b) | estado de partida/medição | `| módulo de uma linha | `environment/mod.rs` |` |
| 147 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:83` | (b) | estado de partida/medição | `| ambiente | `environment` | marcador de uma linha |` |
| 148 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:87` | (b) | estado de partida/medição | `O marcador `environment` virou porta de ambiente (servidor, relógio, endereço) na decisão de` |
| 149 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:184` | (b) | estado de partida/medição | `| `environment/mod.rs` (1 linha) | `porta/ambiente.rs` + `adaptador/ambiente/local.rs` | vira por` |
| 150 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:191` | (a) | decisão registrada | `| `B0` verdade | aplicar a decisão de `environment` como porta (2026-12-14); mapear cenários ex` |
| 151 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:256` | (b) | estado de partida/medição | `[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1. A decisão de `environme` |
| 152 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:258` | (a) | decisão registrada | `### 8.1 Decisão registrada — `environment`` |
| 153 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:260` | (b) | estado de partida/medição | `- **Pergunta:** `environment/mod.rs` tem 1 linha. Ele vira porta de ambiente ou sai do crate? A f` |
| 154 | `wyd-bots/docs/planos/reorganizacao-em-camadas.md:270` | (a) | decisão registrada | `- **Recomendada: A. Escolhida: A (2026-12-14).** Efeito: `environment` vira `porta/ambiente.rs` c` |
| 155 | `GAP_INVENTORY.md:234` | (b) | estado de partida/medição | `sim **A** (remoção de `economy`/`movement` e `fixtures` em `tests/comum/`) e bots **A** (`environment`` |
| 156 | `revisao-dos-oito-planos.md:114` | (b) | estado de partida/medição | ``wyd-bots` = A (`environment` vira porta). Cada página dona registra a resposta na §8.1, e nenhum` |

Restantes agrupadas por motivo (34 linhas):
- cabeçalhos `### <módulo>` do próprio grep: 9
- estado já decidido em 2026-12-14 (specs e dashboards): 9
- medição/estado de partida: 2
- referência a outro produto (`auth/` do portal, `config` do launcher): 7
- registros de lacuna fechada e outras referências: 7

## 4. Trechos alterados nesta passada

Uma tabela, uma linha por mudança. Ela funde os antigos trechos 3 a 10, 11 a 14 e 15 a 19 e a §4.1,
sem perder documento, seção ou linha. A listagem acima não revelou linha (c).

| # | Documento, seção e linha | Antes (literal) | Depois (literal) |
|---|---|---|---|
| 1 | `checklist-aceite-donos.md` §9, linhas 439-440 (fim) | “As cinco decisões sobre módulos de uma linha estão na §8.1 da página dona de cada sistema … não mudam a contagem nem o aceite.” | o parágrafo não existe; a §9 termina em “Nenhum valor, porta, data de captura ou número de limite foi inventado.” |
| 2 | `checklist-aceite-donos.md` §9.1, linhas 442-451 | a §9 terminava na linha 440, sem §9.1 | “### 9.1 Entradas do dono decididas em 2026-12-14 (segunda rodada)”, com quatro linhas A: captura do 7662 (448), `LNET-01` (449), `LSIM-09` (450) e marcação das 96 caixas (451) |
| 3 | `checklist-aceite-donos.md` §9, linhas 422-424 e 434-435 | “Dois deles seguem com **entrada pendente do dono**”; “entrada pendente do dono: operador, cliente 7662 e janela”; “entrada pendente do dono: server no Compose e janela de carga” | “tinham **entrada pendente do dono**; a §9.1 registra a execução decidida na segunda rodada”; “execução decidida na §9.1: o dono opera `ECAP` e o peer A1…” |
| 4 | `wyd-protocol/lacunas.md` §2.3, linha 122 | “**decisão de escopo do dono (2026-12-14): assumir pronto e seguir** — a string é bytes de tamanho fixo declarado e `P0`–`P3` avançam; encoding e terminador continuam `H` até as capturas B/C.” | “**decisão do dono (2026-12-14, reposta): esperar a captura antes de implementar o encoding** — … A captura é a opção A da §9.1 do checklist (o dono opera `ECAP` e o peer A1 com o cliente 7662) e `LPRT-06` fecha com ela.” |
| 5 | `wyd-protocol/lacunas.md` §7, linha 244 | “**Entrada pendente do dono:** operador nomeado, cliente 7662 e janela de captura.” | “**Execução decidida em 2026-12-14 (segunda rodada, opção A, checklist §9.1):** o dono opera `ECAP` e o peer A1 com o cliente 7662…” |
| 6 | `wyd-protocol/lacunas.md` §7, linha 216 | “§7.1” | “§7” |
| 7 | `wyd-protocol/docs/planos/reorganizacao-em-camadas.md` linhas 16, 27, 34 | “o que falta é entrada externa (captura do cliente 7662…)”; “entrada pendente do dono” | “a captura do cliente 7662 é a opção A da §9.1”; “o operador e a janela são do dono, que executa a captura”; “destrava `P3`/`P4`” |
| 8 | `wyd-net/lacunas.md` §2, linha 36 | “**decisão do dono (2026-12-14, reposta): esperar a medição antes da `N3`** — não existe valor provisório nem número fixado; a `N3` só começa com o valor medido, como a §6 registra.” | “**decidida (2026-12-14, opção A, checklist §9.1): esperar a medição antes da `N3`** — o dono agenda a janela com o server no Compose e os bots em loopback (dono `wyd-bots` + `wyd-ops`); … Destrava a `N3` com valor medido.” |
| 9 | `wyd-net/lacunas.md` §6, linha 96 | “**Entrada pendente do dono:** `wyd-server` no Compose e janela de carga.” | “**Execução decidida em 2026-12-14 (segunda rodada, opção A, checklist §9.1):** o dono agenda a janela…” |
| 10 | `wyd-net/lacunas.md` §6, linha 94 | “§7.1” | “§7” |
| 11 | `wyd-net/docs/planos/reorganizacao-em-camadas.md` linhas 16, 28, 36, 307 | “segue com **entrada pendente do dono**” | “na segunda rodada escolheu a opção A da §9.1 do checklist: a janela de carga é dele”; “destrava a `N3` com valor medido” |
| 12 | `wyd-sim/lacunas.md` §2, linha 46 | “**aguardando a fonte (decisão do dono de 2026-12-14, reposta):** o `sim` não implementa o delta antes da fonte, e nenhum valor provisório foi adotado.” | “**decidida (2026-12-14, opção A, checklist §9.1):** o dono entrega a fonte antes da `S3`, e a `S3` entra com `economy` e `movement`; a lacuna segue bloqueada por fonte até a entrega.” |
| 13 | `wyd-sim/lacunas.md` §6, linha 96 | a §6 não existia | “## 6. Decisão registrada — a fonte da expressão (`LSIM-09`)” |
| 14 | `wyd-sim/docs/planos/reorganizacao-em-camadas.md` linhas 16, 29, 36, 113-115, 278, 322-325 | “`LSIM-09` espera a fonte”; “O histórico da pergunta está no `lacunas.md` §5.” | “`LSIM-09` espera a fonte, que o dono entrega antes da `S3` (opção A da §9.1 do checklist)”; “O histórico das perguntas está no `lacunas.md` §2, §5 e §6.”; “destrava a `S3`” |
| 15 | `GAP_INVENTORY.md` linhas 229-230 | “§7.1” do checklist | “§7” (cabeçalho real na linha 288 do checklist), mais o parágrafo das oito decisões |
| 16 | os oito planos, §início, linha 16 | “A marcação é por sistema (opção A da §9.1 do checklist): a fase `0` abre quando a linha deste sistema na §1 estiver marcada.” | “A marcação é por sistema (opção A da §9.1 do checklist): o dono lê e marca cada sistema, e a fase `0` abre quando a linha deste sistema na §1 estiver marcada.” |

Linha 16 nos oito planos: `wyd-core`, `wyd-net`, `wyd-protocol`, `wyd-server`, `wyd-sim`, `wyd-bots`,
`wyd-launcher` e `wyd-launcher/reorganizacao-da-ui-em-camadas.md`.

Motivo da remoção da linha 1: a introdução da §9 já diz que o detalhe da quinta linha está na §8.1 de
cada página dona. Nenhuma das quatro entradas da §9.1 muda a contagem da §3.1 nem o estado `aceito
com ressalva`.

Prova: `checklist-aceite-donos.md` e este relatório não estão rastreados, então a conferência é por
`grep` com número de linha nos arquivos citados, mais o diff desta consolidação mostrado no chat.
`git diff --check` = 0.

As 4 correções de §8.1 (net, server, sim, bots) foram feitas na passada anterior e seguem no arquivo.

## 5. Confirmação das correções anteriores

Nove correções (cinco da primeira passada, quatro da segunda): bots §2.1, sim questionário §5, sim
plano-de-testes, sim proposta LSIM, sim métricas, core §8.1, server §2.1, sim requisitos e core g-15.
Cada uma traz arquivo, linha e o texto no lugar; `git diff --check` = 0.

1. `wyd-bots/docs/planos/reorganizacao-em-camadas.md:89-91` (arquivo sem rastreio):
   “O marcador `environment` virou porta de ambiente (servidor, relógio, endereço) na decisão de
   2026-12-14, registrada na §8.1. Hoje o ambiente real está espalhado entre `config` e
   `scenario_runner`; a `B0` aplica a porta.”
2. `wyd-sim/docs/questionario-formulas-em-aberto.md:97-98`:
   “`economy` e `movement` ficam fora do crate (decisão A de 2026-12-14, §8.1 do plano de camadas) e
   voltam na `S3`”.
3. `wyd-sim/docs/planos/plano-de-testes.md:55`:
   “`LSIM-08` foi decidida em 2026-12-14 com parâmetro provisório e `LSIM-09` espera a fonte”.
4. `wyd-sim/docs/proposta-decisoes-sim.md:278-280`: três linhas “**decidida em 2026-12-14**”
   (`LSIM-08` A, `LSIM-09` B, `LSIM-10` B).
5. `wyd-sim/docs/planos/metricas.md:44-46`:
   “`LSIM-08` foi decidida em 2026-12-14 com parâmetro provisório e `LSIM-09` espera a fonte; as duas
   famílias ficam fora do crate até a `S3`”.
6. `wyd-core/docs/planos/reorganizacao-em-camadas.md:294-295`:
   “A §4.1 propõe destino; o dono decidiu em 2026-12-14 pela opção A, registrada abaixo e aplicada na
   `C0`.”
7. `wyd-server/docs/planos/reorganizacao-em-camadas.md:101-102`:
   “A decisão de 2026-12-14 removeu as duas: `config` vai para `bootstrap/configuracao.rs` e `auth`
   para `dominio/controle.rs` (registro na §8.1).”
8. `wyd-sim/docs/specs/requisitos.md:69-71`:
   “`LSIM-08` foi decidida em 2026-12-14 com parâmetro provisório e `LSIM-09` espera a fonte;
   `economy` e `movement` ficam fora do crate até a `S3` (decisão A, §8.1 do plano de camadas).”
9. `wyd-core/docs/specs/funcionalidades/g-15-eventos-sazonais.md:10-11`:
   “O módulo `events` vira porta com barramento em memória (decisão de 2026-12-14, §8.1 do plano de
   camadas) e recebe a regra de eventos depois desta página.”

Quatro perguntas de §8.1 corrigidas na passada anterior (net, server, sim, bots): todas agora dizem
“o dono decidiu em 2026-12-14 pela opção B/A, registrada abaixo e aplicada na `N0`/`R0`/`S0`/`B0`”.

## 6. Verificação

- `git diff --check` = 0.
- Arquivos sem rastreio no git, então sem `git diff`: `wyd-bots/.../reorganizacao-em-camadas.md`,
  `wyd-core/.../reorganizacao-em-camadas.md`, `wyd-server/.../reorganizacao-em-camadas.md`,
  `wyd-net/.../reorganizacao-em-camadas.md`.
- Nenhum arquivo de `wyd-db`, `wyd-admin` ou `wyd-portal` foi lido ou alterado.
- Nenhum gate, teste ou build rodou.
