# `wyd-sim` — lacunas e decisões pendentes (registro único)

> **Estado: registro vivo (2026-12-17).** Único lugar onde uma lacuna do `wyd-sim` tem dono,
> impacto e estado. As quatro lacunas de projeto fecharam em 2026-11-23 pelas decisões do dono:
> `LSIM-01` (`Q-SIM-1` = A), `LSIM-04` (`Q-SIM-4` = A), `LSIM-03` (`Q-SIM-3` = A) e `LSIM-02`
> (`Q-SIM-2` = A). `LSIM-05`–`LSIM-07` abriram em 2026-12-05 para as áreas `G-16`, `G-17` e `G-20` do
> catálogo de gaps e fecharam em 2026-12-06 com as decisões de escopo respondidas pelo dono.
> **Implementação (`V`, 2026-12-07):** dano, chance de acerto e drop têm fórmula, versão própria e
> fixture executada. Economia, deslocamento e taxa efetiva de drop não tinham forma numérica em fonte
> alguma. O dono respondeu `LSIM-08` em 2026-12-14, com parâmetro provisório; em `LSIM-09`, decidiu
> esperar a fonte antes de implementar, e em 2026-12-17 adotou a expressão A do questionário como
> fonte/decisão final. Em
> `LSIM-10`, a decisão de 2026-12-14 (opção B) foi revista em 2026-12-31: o cálculo oficial do
> divisor (`divisor_efetivo`, escala por nível, bônus do matador e `Rsv & 4`, de `MobKilled.cpp:2758-2887`)
> mora em `dominio/drop.rs`; o conteúdo segue entregando `Carry`/`content.item_catalog.grade`. **Fases `S4`, `S5` e `S3` aplicadas em 2026-12-17 (`V`):** `S4` separou o cenário em
> `cenario/{mod,entrada,execucao,relatorio}.rs`, manteve `scenario/mod.rs` como fachada, fixou a
> fixture de paridade em `tests/fixtures/cenario/cenario.json` e o alvo `tests/cenario.rs`;
> `S5` adicionou `tests/qualidade/guardas.rs` e `tests/qualidade/guardas/regras.rs` (7 testes) com
> varredura de IO/dependências em `src/` e teto de 300 em `src/` e `tests/`, reprovando pelo nome
> (300 aceito; 301/302 reprovados) de forma determinística; `S3` fechou com `dominio/economia.rs`
> (`repasse`, `LSIM-08`), `dominio/movimento.rs` (`deslocamento`, `LSIM-09`), `modelo/dinheiro.rs`,
> os casos de uso `aplicacao/{resolver_drop,calcular_progressao}.rs`, as fachadas
> `economy`/`movement`, as fixtures `tests/fixtures/sim/{economy,movement}.json` (7 + 8 vetores) e o
> alvo `tests/aplicacao.rs`. `cargo test -p wyd-sim` soma `70`
> testes verdes (`34` lib, `4` aplicação, `1` cenário, `30` contrato, `1` propriedade), `11`
> arquivos `.rs` de teste (1083 linhas), `36` `.rs` em `src/` (1321 linhas, maior
> `dominio/progressao.rs` 125) e nenhum módulo acima de
> 300; `cargo doc --no-deps -p wyd-sim` verde. O plano de camadas do `wyd-sim` (`S0`–`S5`) está
> concluído e não há item pendente executável no crate; a `N5` do `wyd-net` (guarda de importação/300
> linhas e documentação) fechou em 2026-12-17 com 68 testes na `N5` e 78 no estado atual após as revisões em
> 2026-12-18, cobertura remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções e
> guarda em `tests/qualidade/guardas.rs`/`tests/qualidade/guardas/regras.rs`; o plano `N0`–`N5` do `wyd-net` está
> concluído e não há próximo item executável desbloqueado na fila. O questionário é
> [`docs/questionario-formulas-em-aberto.md`](docs/questionario-formulas-em-aberto.md).

## 0. Como ler

Estados: **fechada** (com evidência citada) e **bloqueada** (falta decisão, execução ou evidência; a
linha nomeia o desbloqueio — dono e documento). `arquitetura` propõe; produto aprova
o que é balanceamento.

## 1. Situação em uma linha

| Grupo | Lacunas | Bloqueadas | Fechadas |
|---|---:|---:|---:|
| Catálogo de fórmulas | 1 | 0 | 1 |
| Rastreabilidade | 1 | 0 | 1 |
| Prova | 1 | 0 | 1 |
| Aritmética | 1 | 0 | 1 |
| Conteúdo ausente (`G-16`, `G-17`, `G-20`) | 3 | 0 | 3 |
| Forma numérica (`LSIM-08`–`LSIM-10`) | 3 | 0 | 3 |
| **Total** | **10** | **0** | **10** |

## 2. Lacunas

| ID | Pergunta | Por que importa | Dono | Estado |
|---|---|---|---|---|
| `LSIM-01` | Quais fórmulas existem na `0.1.0` e qual exemplo numérico prova cada uma? | sem lista, o core inventa cálculo no meio da regra e a cobertura não é medida | produto + arquitetura | fechada (2026-11-23: decisão do dono, `Q-SIM-1` opção **A** — fatia vertical com vetor por fórmula: dano físico, chance de acerto, drop, uma fórmula de economia e o **deslocamento puro** do passo 6 do esqueleto; o coeficiente vem do conteúdo e o exemplo numérico nasce com o vetor em `LSIM-03`; registro em `docs/proposta-decisoes-sim.md` §4 e §6; **implementação em 2026-12-07**: dano, chance de acerto e drop escritos com `formula_version` e fixture executada; economia e deslocamento em `LSIM-08`/`LSIM-09`) |
| `LSIM-02` | Como a versão da fórmula acompanha o `content_version` e o que muda quando o dado muda? | `game.character` já carrega `content_version`; cálculo sem versão quebra reprodutibilidade | `wyd-db` + arquitetura | fechada (2026-11-23: decisão do dono, `Q-SIM-2` opção **A** — cada fórmula carrega versão própria (`formula_version`, inteiro a partir de 1), declarada na spec da fórmula e no cabeçalho do fixture junto do **número** de `content_version` usado no cálculo (`content.content_version.version`, não o `id` da linha única); mudança de código que altere o resultado incrementa a versão da fórmula, mudança de conteúdo mantém a versão e é registrada pelo `content_version`; não cria tabela, coluna, fórmula nem fixture, e persistir o par versão/conteúdo no personagem, se houver consumidor, é decisão do `wyd-db`; registro em `docs/proposta-decisoes-sim.md` §4 e §6) |
| `LSIM-03` | Onde ficam os vetores de entrada e saída que provam determinismo? | prova de fórmula sem vetor é opinião; o alvo de teste precisa de fixture | QA + `wyd-sim` | fechada (2026-11-23: resposta explícita do dono, `Q-SIM-3` = **A** — fixtures JSON versionadas em `tests/fixtures/sim/<formula>.json`, com entrada, saída esperada e identificador da versão de fórmula; registro em `docs/proposta-decisoes-sim.md` §4 e §6. **Fixtures implementadas em 2026-12-07** para `damage`, `accuracy` e `drop`, carregadas pelo alvo `tests/contrato/fixtures.rs`; a `S4` acrescentou a fixture de paridade em `tests/fixtures/cenario/cenario.json` (2026-12-17).) |
| `LSIM-04` | Ponto flutuante é permitido, e com que arredondamento? | dano e economia com `f64` divergem entre plataformas; dinheiro é inteiro no `wyd-db` (`P-07`) | arquitetura | fechada (2026-11-23: decisão do dono, `Q-SIM-4` opção **A** — aritmética **inteira** em estado e economia, em inteiro de 64 bits na unidade do domínio e percentual em **bps**, **sem escala global** (a 1/1000 foi dispensada na mesma data porque nenhuma coluna do schema guarda fração: vida/AC/dano em `INTEGER`/`SMALLINT`, dano de arena `BIGINT`, dinheiro inteiro e taxa em bps), arredondamento **meio-para-longe-do-zero** uma única vez no fim de cada fórmula, divisão inteira pelo denominador da unidade e overflow verificado, dinheiro em unidades menores inteiras (`P-07`) e `f64` só na formatação de exibição; escala local só na spec da fórmula que precisar; registro em `docs/proposta-decisoes-sim.md` §4 e §6; **aritmética exercitada em 2026-12-07** pelas três fórmulas com fixture) |
| `LSIM-05` | **Forja e crafting (`G-16`)**: quais fórmulas existem e como se provam? Decisões: (1) chance de sucesso e perda em caso de falha; (2) custo em item/ouro e tabela de receita; (3) bônus do item forjado e faixa; (4) coeficiente vindo do conteúdo e `formula_version` (`LSIM-02`); (5) fixture com seed fixa. | sem fórmula própria, a regra nasce dentro do `core` — o defeito que `LCORE-03` fechou | produto + `wyd-sim` | **fechada** (2026-12-06: decisão do dono — (1) chance % por nível de forja, falha perde materiais; (2) custo em ouro + itens consumidos, receita no content; (3) bônus por nível (+1 a +10), faixa por item base; (4) coeficiente do conteúdo + `formula_version` (LSIM-02); (5) fixture com seed fixa. Desbloqueio restante = spec da fórmula aceita, vetor de entrada/saída e teste determinístico. Evidência: `planejamento-0.1.0/checklist-aceite-donos.md`) |
| `LSIM-06` | **Gema e refino (`G-17`)**: qual regra de transformação? Decisões: (1) taxa de sucesso e degradação do item; (2) bônus por gema e limite por peça; (3) custo e item consumido; (4) interação com inventário e durabilidade (`G-07`); (5) o que é `H` até captura. | é a regra que o `ADR-0012` de referência fechou e a `0.1.0` não tem | produto + `wyd-sim` | **fechada** (2026-12-06: decisão do dono — (1) taxa % por nível de gema, falha degrada item (nível -1); (2) bônus empilhável até limite por peça (max 3 gemas); (3) custo ouro + gema consumida; (4) gema aplicada no inventário, consome gema, falha pode reduzir durabilidade; (5) offsets de payload H até captura. Desbloqueio restante = spec aceita com fixture ou fora de escopo registrado. Evidência: `planejamento-0.1.0/checklist-aceite-donos.md`) |
| `LSIM-07` | **RNG de paridade (`G-20`)**: o `rand()` do MSVC é reimplementado e onde mora? Decisões: (1) reimplementar byte a byte ou só distribuir igual; (2) ordem de chamadas preservada por fórmula; (3) módulo no `wyd-sim` (a decisão de `LCORE-03` exclui RNG do `sim` hoje — precisa de exceção registrada); (4) vetor de seeds com saída de referência; (5) onde o `core` consome o sorteio. | drop, refino e crítico divergem do cliente sem verificação de paridade | arquitetura + `wyd-sim` | **fechada** (2026-12-06: decisão do dono — (1) reimplementar byte a byte o rand() MSVC; (2) ordem de chamadas preservada por fórmula; (3) módulo no wyd-sim, exceção registrada a LCORE-03; (4) vetor de seeds com saída de referência; (5) core consome via wyd-sim com interface tipada. Desbloqueio restante = módulo com vetor de pelo menos uma seed documentada e teste. Evidência: `planejamento-0.1.0/checklist-aceite-donos.md`) |
| `LSIM-08` | **Economia (`LSIM-01`)**: qual é a expressão da fórmula de economia? A única regra confirmada na referência é o repasse de 40% do imposto ao dono do castelo; o rateio por cidade não está confirmado e a loja de NPC está só parcial. | sem expressão, o repasse nasce dentro do `wyd-core`, o defeito que `LCORE-03` fechou | produto + arquitetura | **fechada por decisão do dono (2026-12-14): parâmetro provisório** — a recomendação A é adotada e marcada a calibrar. Recomendação A em [`docs/questionario-formulas-em-aberto.md`](docs/questionario-formulas-em-aberto.md) §2 — `repasse = div_round(imposto_bruto × share_bps, 10 000)` com `share_bps` do conteúdo e 4 000 (40%) como primeiro valor provado; rateio por cidade e preço de NPC ficam fora; **implementação em 2026-12-17 (`S3`)**: `dominio/economia.rs::repasse` + `modelo/dinheiro.rs::Dinheiro`, `FORMULA_VERSION = 1`, fixture `tests/fixtures/sim/economy.json` (7 vetores) e fachada `economy`; o parâmetro segue provisório e a calibrar) |
| `LSIM-09` | **Deslocamento puro (`LSIM-01`, passo 6 do esqueleto)**: qual é a expressão do delta de posição? O esqueleto fixa só o contrato (velocidade, tick, terreno; sem colisão, relógio ou RNG) e nenhum documento ou módulo de referência publica a expressão. | sem expressão, o passo 6 não tem número, e o `core` não pode chamar o `sim`; a onda C não anda por ele | produto + arquitetura | **fechada em 2026-12-17 (`S3`)**: o dono adotou a expressão A do [`questionario`](docs/questionario-formulas-em-aberto.md) §3 como fonte/decisão final — `delta = div_round(velocidade × ticks × terreno_bps, 10 000)`, uma vez, inteiro, terreno neutro `10 000` (100%), sem colisão/relógio/RNG; implementada em `dominio/movimento.rs::deslocamento`, `FORMULA_VERSION = 1`, fixture `tests/fixtures/sim/movement.json` (8 vetores) e fachada `movement`. Histórico: em 2026-12-14 o dono decidiu esperar a fonte antes da `S3`; a fonte foi formalizada como expressão A em 2026-12-17. Registro na §6 |
| `LSIM-10` | **Taxa efetiva de drop**: a escala por nível do monstro (`drops.md` §1, item 6) e os bônus de gema/canal/evento (`drops.md` §2) entram na `0.1.0`? Nenhuma das duas tem fórmula publicada. | sem decisão, ou o conteúdo entrega o divisor efetivo, ou o `sim` inventa balanceamento | produto + arquitetura | **fechada por decisão do dono (2026-12-14, opção B):** o conteúdo entrega o divisor já efetivo, com escala e bônus aplicados na curadoria, e o `sim` só aplica o número recebido. O cálculo da escala e dos bônus fica fora do crate. Se o cálculo voltar para o `sim`, a fonte da expressão é a captura do cliente 7662 (resposta à pergunta 2, condicionada à opção A ou C da pergunta 1). A recomendação A (fora da `0.1.0`) não foi a escolhida. **Revisada em 2026-12-31 (`V`):** o dono pediu a matemática oficial do 7662; `divisor_efetivo`, `escala_por_nivel` e `confirma_drop` entraram em `crates/wyd-sim/src/dominio/drop.rs` (fonte `MobKilled.cpp:2758-2887`), com testes em `dominio/drop/testes.rs`; `drops.md` §1 e §7 registram a fórmula e a fronteira. |

**Specs aceitas (`V`, 2026-12-07).** `G-16` e `G-17` têm página `aceito` em
`planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/` e `G-20` em
`planejamento-0.1.0/wyd-sim/docs/specs/g-20-rng-de-paridade.md`. O "desbloqueio restante = spec
aceita" dessas linhas passa a ser a fórmula com fixture, o módulo de RNG e o teste.

**Bloqueios vigentes (`V`, 2026-12-17).** Esses três grupos não são fases do plano de camadas
(`escopo-da-0-1-0-nos-oito-planos.md` §4) e seguem sem código: `G-20` depende da captura da saída do
`rand()` do cliente 7662 para as seeds escolhidas e da ordem de chamadas declarada
(`g-20-rng-de-paridade.md` §5); `G-16` e `G-17` dependem de `G-20` e dos valores/payloads de conteúdo
marcados `H` até captura (`g-16-forja-e-crafting.md` §5, `g-17-gema-e-refino.md` §5). O plano de
camadas do `wyd-sim` (`S0`–`S5`) está concluído: `S3` fechou em 2026-12-17 com `economy`,
`movement` e os casos de uso de aplicação; 70 testes verdes. Não há item pendente executável no
`wyd-sim`; a `N5` do `wyd-net` fechou em 2026-12-17 (guarda de importação/300 linhas em `tests/qualidade/guardas.rs`
+ `tests/qualidade/guardas/regras.rs`, 68 testes na `N5` e 78 no estado atual após as revisões em 2026-12-18,
cobertura remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções) e o plano
`N0`–`N5` do `wyd-net` está concluído; não há próximo item executável desbloqueado na fila (evidência em
`wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2/§4.6.3/§4.6.4 e no plano do `wyd-net` §5/§6).

## 3. O que não é lacuna deste sistema

- Quem aplica a fórmula e em que momento: dono é `wyd-core`.
- O valor final de balanceamento: decisão de produto, não de implementação.

## 4. Decisões de aceite do plano (2026-12-14)

Respostas às perguntas de aceite. Nenhuma marca aceite: o plano continua `aceito com ressalva`. O
plano registra as mesmas respostas no bloco **Início do planejamento (2026-12-14)**.

| Pergunta | Resposta | Efeito |
|---|---|---|
| `Q1` leitura | **A** — por sistema | o aceite espera a leitura deste plano |
| `Q2` camadas | **A** — confirmar | camadas e ausência de dependência valem |
| `Q3` fases | **A** — confirmar | `S0`–`S5` e o critério de saída valem |
| `Q4` matriz | **B** — matriz reduzida | a prova cita a revisão §2 por sistema |
| `Q5` D1 | **A** — piso do CI sobe para 90% | a entrada do sim muda na fase `S1` |
| `Q9` ramo | **A** — piso pelo `lcov.info` | a meta de 85% de ramo passa a ter passo |
| `Q10` `tests/` | **A** — fora do denominador | regex de `tests/` no relatório deste crate |
| `Q11` teto | **A** — 300, alvo 150, guarda | nenhum arquivo de `src/` ou `tests/` passa de 300; guarda aplicada na `S5` (2026-12-17) |
| `Q13` GAP | **A** — seção e item | citação mantém seção, número e data |
| `Q14` registro | **A** — `lacunas.md` + §3.2 | esta tabela é o registro da decisão |
| `Q17` verificação | **A** — aceite documental | a verificação roda na fase `S0` e no primeiro PR |
| `Q18` alvo | **A** — meta de leitura | o alvo de 150 está na §3.1 deste plano, sem reprovar arquivo |
| `Q19` guarda | **A** — teste na fase de guarda | guarda aplicada em `tests/qualidade/guardas.rs` + `guardas/regras.rs` na `S5` (2026-12-17), reprovando por nome de módulo |

## 5. Decisão registrada — o que "completo, 100% implementado" significa

Em 2026-12-14 o dono respondeu "completo, 100% implementado" a `LSIM-10`. O sentido não estava no
registro, e a pergunta foi refeita com opções. A resposta escolhida foi a **B**. O histórico das três
opções fica aqui para auditoria.

| Opção | O que entrega | Custo e risco | O que fica de fora |
|---|---|---|---|
| A — todo o cálculo no `sim`, com parâmetros provisórios | escala e bônus dentro do crate | coeficientes sem fonte; cada ajuste muda vetores | a prova da escala |
| B — o conteúdo entrega o divisor efetivo, e o `sim` o aplica | taxa completa no jogo, sem coeficiente no crate | o `sim` não calcula escala; o ajuste fica na curadoria | o cálculo da escala no crate |
| C — o cálculo no `sim`, só depois da captura | regra provada | a `S1` espera a janela de captura | a taxa até a captura |

**Resposta do dono (2026-12-14): B.** A taxa efetiva completa vem do conteúdo, e o `sim` aplica o
divisor recebido. A captura do cliente 7662 fica registrada como fonte da expressão apenas se o
cálculo voltar para o `sim` (opção A ou C), e nada foi fixado além disso.

**Revisão de 2026-12-31 (`V`):** a decisão mudou para a matemática oficial do 7662, pedida pelo
dono no loop da `0.1.0`: `divisor_efetivo`, `escala_por_nivel` e `confirma_drop` vivem em
`crates/wyd-sim/src/dominio/drop.rs`, com `FORMULA_VERSION = 2`, fonte `TMSrv/MobKilled.cpp:2758-2887`
e testes em `dominio/drop/testes.rs`; o conteúdo continua sendo a fonte de `Carry` e do grau do item
(`content.item_catalog.grade`).

## 6. Decisão registrada — a fonte da expressão (`LSIM-09`)

**Resposta do dono (2026-12-14, segunda rodada): opção A.** O dono entrega a fonte da expressão do
deslocamento antes da `S3`. Dono: dono do `wyd-sim`. Artefato: esta seção, com a fonte citada quando
ela chegar.

**O que isso destrava:** a `S3` entra com `economy` e `movement`; sem a fonte, o `sim` não implementa o
delta e nenhum valor provisório entra. A decisão está na §9.1 do
[`checklist`](../checklist-aceite-donos.md).

**Adoção da expressão A (2026-12-17, `S3`):** o dono adotou como fonte/decisão final a expressão
A do [`questionario`](docs/questionario-formulas-em-aberto.md) §3:
`delta = div_round(velocidade × ticks × terreno_bps, 10 000)`, uma única vez, inteiro, terreno
neutro `10 000` (100%). Implementada em `dominio/movimento.rs::deslocamento` (`FORMULA_VERSION = 1`),
com fixture `tests/fixtures/sim/movement.json` (8 vetores), caso de uso em `aplicacao` e fachada
`movement`; `economy` (`LSIM-08`) entrou na mesma fase com `dominio/economia.rs::repasse` e
`tests/fixtures/sim/economy.json` (7 vetores). `cargo test -p wyd-sim --all-targets` = 70 testes
verdes.
