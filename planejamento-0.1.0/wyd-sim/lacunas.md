# `wyd-sim` — lacunas e decisões pendentes (registro único)

> **Estado: registro vivo (2026-11-23).** Único lugar onde uma lacuna do `wyd-sim` tem dono,
> impacto e estado. As quatro lacunas fecharam em 2026-11-23 pelas decisões do dono: `LSIM-01`
> (`Q-SIM-1` = A), `LSIM-04` (`Q-SIM-4` = A), `LSIM-03` (`Q-SIM-3` = A) e `LSIM-02` (`Q-SIM-2` = A).
> O formato dos vetores e a versão da fórmula estão decididos, mas nenhuma fórmula ou fixture foi
> implementada. `LSIM-05`–`LSIM-07` abriram em 2026-12-05 para as áreas `G-16`, `G-17` e `G-20` do
> catálogo de gaps e fecharam em 2026-12-06 com as decisões de escopo respondidas pelo dono.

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
| **Total** | **7** | **0** | **7** |

## 2. Lacunas

| ID | Pergunta | Por que importa | Dono | Estado |
|---|---|---|---|---|
| `LSIM-01` | Quais fórmulas existem na `0.1.0` e qual exemplo numérico prova cada uma? | sem lista, o core inventa cálculo no meio da regra e a cobertura não é medida | produto + arquitetura | fechada (2026-11-23: decisão do dono, `Q-SIM-1` opção **A** — fatia vertical com vetor por fórmula: dano físico, chance de acerto, drop, uma fórmula de economia e o **deslocamento puro** do passo 6 do esqueleto; o coeficiente vem do conteúdo e o exemplo numérico nasce com o vetor em `LSIM-03`; registro em `docs/proposta-decisoes-sim.md` §4 e §6; implementação pendente) |
| `LSIM-02` | Como a versão da fórmula acompanha o `content_version` e o que muda quando o dado muda? | `game.character` já carrega `content_version`; cálculo sem versão quebra reprodutibilidade | `wyd-db` + arquitetura | fechada (2026-11-23: decisão do dono, `Q-SIM-2` opção **A** — cada fórmula carrega versão própria (`formula_version`, inteiro a partir de 1), declarada na spec da fórmula e no cabeçalho do fixture junto do **número** de `content_version` usado no cálculo (`content.content_version.version`, não o `id` da linha única); mudança de código que altere o resultado incrementa a versão da fórmula, mudança de conteúdo mantém a versão e é registrada pelo `content_version`; não cria tabela, coluna, fórmula nem fixture, e persistir o par versão/conteúdo no personagem, se houver consumidor, é decisão do `wyd-db`; registro em `docs/proposta-decisoes-sim.md` §4 e §6) |
| `LSIM-03` | Onde ficam os vetores de entrada e saída que provam determinismo? | prova de fórmula sem vetor é opinião; o alvo de teste precisa de fixture | QA + `wyd-sim` | fechada (2026-11-23: resposta explícita do dono, `Q-SIM-3` = **A** — fixtures JSON versionadas em `tests/fixtures/sim/<formula>.json`, com entrada, saída esperada e identificador da versão de fórmula; registro em `docs/proposta-decisoes-sim.md` §4 e §6. Fixture ainda não implementada.) |
| `LSIM-04` | Ponto flutuante é permitido, e com que arredondamento? | dano e economia com `f64` divergem entre plataformas; dinheiro é inteiro no `wyd-db` (`P-07`) | arquitetura | fechada (2026-11-23: decisão do dono, `Q-SIM-4` opção **A** — aritmética **inteira** em estado e economia, em inteiro de 64 bits na unidade do domínio e percentual em **bps**, **sem escala global** (a 1/1000 foi dispensada na mesma data porque nenhuma coluna do schema guarda fração: vida/AC/dano em `INTEGER`/`SMALLINT`, dano de arena `BIGINT`, dinheiro inteiro e taxa em bps), arredondamento **meio-para-longe-do-zero** uma única vez no fim de cada fórmula, divisão inteira pelo denominador da unidade e overflow verificado, dinheiro em unidades menores inteiras (`P-07`) e `f64` só na formatação de exibição; escala local só na spec da fórmula que precisar; registro em `docs/proposta-decisoes-sim.md` §4 e §6; implementação pendente) |
| `LSIM-05` | **Forja e crafting (`G-16`)**: quais fórmulas existem e como se provam? Decisões: (1) chance de sucesso e perda em caso de falha; (2) custo em item/ouro e tabela de receita; (3) bônus do item forjado e faixa; (4) coeficiente vindo do conteúdo e `formula_version` (`LSIM-02`); (5) fixture com seed fixa. | sem fórmula própria, a regra nasce dentro do `core` — o defeito que `LCORE-03` fechou | produto + `wyd-sim` | **fechada** (2026-12-06: decisão do dono — (1) chance % por nível de forja, falha perde materiais; (2) custo em ouro + itens consumidos, receita no content; (3) bônus por nível (+1 a +10), faixa por item base; (4) coeficiente do conteúdo + `formula_version` (LSIM-02); (5) fixture com seed fixa. Desbloqueio restante = spec da fórmula aceita, vetor de entrada/saída e teste determinístico. Evidência: `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md`) |
| `LSIM-06` | **Gema e refino (`G-17`)**: qual regra de transformação? Decisões: (1) taxa de sucesso e degradação do item; (2) bônus por gema e limite por peça; (3) custo e item consumido; (4) interação com inventário e durabilidade (`G-07`); (5) o que é `H` até captura. | é a regra que o `ADR-0012` do legado fechou e a `0.1.0` não tem | produto + `wyd-sim` | **fechada** (2026-12-06: decisão do dono — (1) taxa % por nível de gema, falha degrada item (nível -1); (2) bônus empilhável até limite por peça (max 3 gemas); (3) custo ouro + gema consumida; (4) gema aplicada no inventário, consome gema, falha pode reduzir durabilidade; (5) offsets de payload H até captura. Desbloqueio restante = spec aceita com fixture ou fora de escopo registrado. Evidência: `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md`) |
| `LSIM-07` | **RNG de paridade (`G-20`)**: o `rand()` do MSVC é reimplementado e onde mora? Decisões: (1) reimplementar byte a byte ou só distribuir igual; (2) ordem de chamadas preservada por fórmula; (3) módulo no `wyd-sim` (a decisão de `LCORE-03` exclui RNG do `sim` hoje — precisa de exceção registrada); (4) vetor de seeds com saída do legado; (5) onde o `core` consome o sorteio. | drop, refino e crítico divergem do cliente sem gate de paridade | arquitetura + `wyd-sim` | **fechada** (2026-12-06: decisão do dono — (1) reimplementar byte a byte o rand() MSVC; (2) ordem de chamadas preservada por fórmula; (3) módulo no wyd-sim, exceção registrada a LCORE-03; (4) vetor de seeds com saída do legado; (5) core consome via wyd-sim com interface tipada. Desbloqueio restante = módulo com vetor de pelo menos uma seed documentada e teste. Evidência: `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md`) |

## 3. O que não é lacuna deste sistema

- Quem aplica a fórmula e em que momento: dono é `wyd-core`.
- O valor final de balanceamento: decisão de produto, não de implementação.
