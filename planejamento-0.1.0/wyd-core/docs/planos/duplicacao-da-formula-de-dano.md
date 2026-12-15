# Fórmula de dano duplicada — `wyd-core` × `wyd-sim`

> Pergunta: "por que a cadeia de dano existe duas vezes, qual correção o dono aprova e o que muda no
> código, nos testes e na documentação quando ela for executada?"
> Público: arquitetura, dono do `wyd-core`, dono do `wyd-sim` e revisores
> Dono: `wyd-core` (código e lacuna `LCORE-05`); a fronteira `core` × `sim` já é decidida em `LCORE-03`
> Base: `lacunas.md` (`LCORE-03`, `LCORE-05`); `docs/specs/requisitos.md` (`RF-CORE-004`);
> `wyd-core-0.1.0.md` §2 (C3) e §3.1; `docs/planos/reorganizacao-em-camadas.md`; `crates/wyd-core/src/combat/mod.rs`;
> `crates/wyd-sim/src/damage/mod.rs`; `crates/wyd-sim/src/arithmetic/mod.rs`; `AGENTS.md` §5 (itens 4, 5, 8 e 10)
> Revisado em: 2026-12-05

**Estado:** aceito (2026-12-05) — o dono aprovou a **opção A** nesta sessão e a execução da §5 foi feita no
mesmo dia. A lacuna `LCORE-05` está fechada com a evidência da §9.

**Níveis de afirmação nesta página**

| Nível | Fonte local |
|---|---|
| `V` | arquivo ou comando, com caminho e data de 2026-12-05 |
| `H` | comportamento do legado ainda não reverificado na árvore nova; a lacuna que fecha é citada |
| `P` | planejado, sem código |

---

## 1. Resposta curta

A cadeia de dano está implementada **duas vezes**, com o mesmo conteúdo: em
`crates/wyd-core/src/combat/mod.rs` e em `crates/wyd-sim/src/damage/mod.rs`. O planejamento **já decidiu**
que a fórmula é do `sim` e que o `core` a consome (`RF-CORE-004`, `LCORE-03` e a linha C3 de
`wyd-core-0.1.0.md` §2); o código contradiz a decisão porque `crates/wyd-core/Cargo.toml` **não declara
dependência nenhuma** (`V`).

Não é uma decisão nova de arquitetura: é a **execução de uma decisão fechada** mais uma escolha de
alcance da correção (opções da §4). A duplicação é o defeito que `RF-CORE-004` nomeia como "duplicação é
defeito" e que o `ADR-0029` do legado fechou (`H`).

---

## 2. Medição (`V`, 2026-12-05)

| Fato | Medição | Comando |
|---|---|---|
| Funções de dano no `core` | **4**: `attack_power`, `effective_defense`, `damage_after_absorb`, `damage_chain` | `grep -n 'pub fn \(attack_power\|effective_defense\|damage_after_absorb\|damage_chain\)' crates/wyd-core/src/combat/mod.rs` |
| As mesmas 4 no `sim` | **4**, com o mesmo corpo | idem em `crates/wyd-sim/src/damage/mod.rs` |
| Tipo de entrada duplicado | `DamageInput` nos dois arquivos, campo por campo idêntico (10 campos) | leitura dos dois arquivos |
| Aritmética duplicada | `Bps` (com `ZERO`, `FULL`, `new`, `from_percent`, `apply`, `clamp`, `raw`) e `mul_bps` também no `core`; o `sim` já tem `arithmetic` (`LSIM-04`) | `crates/wyd-sim/src/arithmetic/mod.rs` |
| Tamanho | `combat/mod.rs` = **265 linhas**; `damage/mod.rs` = **139** | `wc -l` |
| Testes | `core` = **6** `#[test]`, dos quais **4** exercitam a fórmula; `sim` = **4**, já cobrindo os mesmos casos | `grep -c '#\[test\]'` |
| Consumidor externo da fórmula do `core` | **nenhum**; fora do módulo, ninguém usa `combat::` no workspace | `grep -rn 'combat::' crates --include=*.rs` |
| Dependências do `core` | **nenhuma**: `Cargo.toml` não tem `[dependencies]` | `cat crates/wyd-core/Cargo.toml` |
| Dependências do `sim` | **nenhuma** | `cat crates/wyd-sim/Cargo.toml` |
| Equivalência de comportamento | `mul_bps` do `core` trunca e satura em `u32::MAX`; o do `sim` trunca e faz `u32::try_from(..).unwrap_or(u32::MAX)` — **mesmo resultado** | leitura dos dois corpos |

**O que continua sendo do `core`, e não é duplicata:** `AttackRules` (alcance de Chebyshev e cooldown) e
`Durability` (desgaste saturante). Isso é comportamento com estado, não fórmula (`LCORE-03`).

**Prova de que a duplicação já divergiu do dono:** o `sim` tem `fixture_250()`, `div_round` e a
aritmética versionada (`LSIM-04`); o `core` tem uma cópia **sem** `div_round` e sem versão de fórmula.
Uma mudança futura em `wyd-sim` (arredondamento, saturação, nova etapa) deixa o `core` para trás e
nenhum teste cai, porque cada crate prova a própria cópia.

---

## 3. O que já está decidido — o código é que está fora

| Decisão | Texto vigente | Onde |
|---|---|---|
| Requisito do combate | "fórmula do `sim`; sorteio no core; **duplicação é defeito**" | `docs/specs/requisitos.md` — `RF-CORE-004` |
| Fronteira | `sim` = função total, pura e determinística, sem estado/I/O/relógio/RNG; `core` = lê e altera estado, decide alvo/momento, consome sorteio, aplica efeito e persiste | `LCORE-03` (fechada em 2026-11-23) |
| Contrato entre crates | C3: "fórmula de dano, EXP, drop, cooldown — `core` ← `wyd-sim`, **decidido**" | `wyd-core-0.1.0.md` §2 |
| Defeito de revisão | "expressão de dano, EXP, drop ou chance no core é defeito de revisão" | `wyd-core-0.1.0.md` §3.1 |

Consequência direta: a correção **não** reabre `LCORE-03` nem muda a direção `core → sim`. O que a §4
decide é **como** remover a cópia.

---

## 4. Opções

| Opção | O que é | Vantagem | Custo e risco |
|---|---|---|---|
| **A (recomendada)** | `wyd-core` declara `wyd-sim = { path = "../wyd-sim" }` e o módulo `combat` **reexporta** a fórmula (`pub use wyd_sim::damage::{...}`) e a aritmética (`wyd_sim::arithmetic`); as cópias locais de `Bps`, `mul_bps`, `DamageInput` e das 4 funções saem | executa `RF-CORE-004`/C3; uma fonte da regra; o teste de mutação passa a derrubar o outro crate | 1 arquivo de `Cargo.toml` e 1 módulo; testes de fórmula saem do `core` (o `sim` já tem equivalentes) |
| B | crate novo `wyd-formula` (matemática pura) do qual `core` **e** `sim` dependem | separação máxima entre fórmula e cenário | crate, pasta, página de planejamento, censo, CI e uma dependência nova no `sim`, que hoje é puro e sem dependências; resolve o mesmo problema com mais superfície |
| C | mover a fórmula para o `core` e o `sim` passar a consumir o `core` | mantém o `core` sem dependência | **contraria** `LCORE-03`, C3 e `RF-CORE-004`; cria `sim → core`, direção proibida pela decisão vigente |
| D | manter as duas cópias e provar igualdade com um teste que compare os dois crates | nenhuma mudança de dependência | mantém duas fontes; o teste só acusa divergência depois que ela existe, e o `core` continua sem consumir `div_round` nem a versão de fórmula |

**Por que A e não B.** O `sim` já é a "matemática pura" procurada: zero dependências, `#![forbid(unsafe_code)]`,
`#![deny(missing_docs)]`, aritmética própria (`LSIM-04`) e versão de fórmula (`LSIM-02`). Criar um terceiro
crate para conter exatamente o que o `sim` já contém duplicaria a fronteira em vez de reduzi-la. Se um dia
a fórmula precisar ser consumida por um crate que não pode depender do `sim` inteiro, aí sim B se justifica
— hoje não há esse consumidor.

**Por que não manter a assinatura local como fachada.** `pub use` reexporta a função do `sim` sem copiar
corpo: o `core` continua com o caminho `core::combat::damage_chain` para quem já o cita, e a matemática tem
um dono só (`AGENTS.md` §5.5). Escrever `fn attack_power(..) { wyd_sim::damage::attack_power(..) }` também
funcionaria, mas cria uma segunda lista de assinaturas para manter em sincronia — reexportar é mais barato
e não deixa nada para divergir.

---

## 5. Execução, se A for aprovada

| Passo | Arquivo | Mudança |
|---|---|---|
| 1 | `crates/wyd-core/Cargo.toml` | `[dependencies]` com `wyd-sim = { path = "../wyd-sim" }`, no formato dos outros crates |
| 2 | `crates/wyd-core/src/combat/mod.rs` | saem `Bps`, `mul_bps`, `DamageInput`, `attack_power`, `effective_defense`, `damage_after_absorb` e `damage_chain`; entram `pub use wyd_sim::arithmetic::{mul_bps, Bps}` e `pub use wyd_sim::damage::{...}`; `AttackRules` e `Durability` ficam |
| 3 | testes do `core` | os 4 de fórmula saem (o `sim` já prova fixture 250, entrada neutra/absorção e perfuração); fica **um** teste de paridade que chama a fórmula pelo caminho do `core` e compara com `wyd_sim::damage::fixture_250()` = **250**, para que qualquer mudança no `sim` derrube o teste do `core` |
| 4 | critério de pronto da entrega do `wyd-core` (a página `WYDCORE-F2` saiu na poda de 2026-12-14) | a evidência do DoD deixa de citar `crates/wyd-core/src/combat/mod.rs::fixture_derivada_da_cadeia_documentada` e passa a citar o teste de paridade; o texto "cálculo de dano" vira "aplicação do dano do `sim`" |
| 5 | `wyd-core-0.1.0.md` §4 e `docs/specs/requisitos.md` | `RF-CORE-004` ganha a prova (paridade + ausência das 4 funções no `core`); a contagem de arquivos/testes do sistema é reconferida |

**Verificação mínima da execução** (`V`, a rodar no PR):

1. `cargo test -p wyd-core -p wyd-sim` verde, com a fixture 250 nos dois;
2. `grep -n 'fn attack_power\|fn effective_defense\|fn damage_after_absorb\|fn damage_chain' crates/wyd-core/src/combat/mod.rs` **sem saída**;
3. `cargo tree -p wyd-core` mostrando `wyd-sim` e **sem** ciclo (`wyd-sim` não depende de `wyd-core`);
4. **teste de mutação manual:** alterar uma constante de `crates/wyd-sim/src/damage/mod.rs` (por exemplo `absorb` da fixture) e confirmar que o teste de paridade do `core` **falha**; reverter;
5. `make gate-fast` na raiz.

**O que não muda:** o resultado da cadeia de sete etapas, a ordem `attack_power → skill → buff → crítico →
perfuração/defesa → resistência → absorção`, a fixture 250, `STAT_SOURCE`, `AttackRules` e `Durability`.
Nenhum número de balanceamento é inventado ou alterado nesta correção (`AGENTS.md` §5.4).

**Custo estimado:** um `Cargo.toml`, um módulo, quatro testes movidos e duas páginas de planejamento —
sem migration, sem protocolo e sem portal.

---

## 6. Por que isso importa agora

O `core` ainda **não tem consumidor** da fórmula além dos próprios testes (`V`): o `wyd-server` não usa
`combat::`. Ou seja, a correção custa pouco **hoje**; depois que a cena e o combate passarem a chamar a
fórmula pelo `core`, cada mudança de balanceamento no `sim` será uma chance de divergência silenciosa —
exatamente o defeito que o `ADR-0029` do legado já pagou para corrigir (`H`).

O risco de não corrigir não é abstrato: o `sim` é quem carrega `formula_version` (`LSIM-02`) e `div_round`
(`LSIM-04`). Se o `core` for a fonte usada em produção, o jogo roda sem versão de fórmula e com
arredondamento diferente do simulado — e os testes continuam verdes nos dois lados.

---

## 7. Impacto em documentação (só na execução)

| Página | O que muda |
|---|---|
| critério de pronto da entrega do `wyd-core` | evidência do DoD e o texto do entregável |
| `wyd-core-0.1.0.md` §4 | arquivos e contagem de testes do sistema |
| `docs/specs/requisitos.md` | `RF-CORE-004` com prova de "sem duplicata" |
| `lacunas.md` | `LCORE-05` fechada com a evidência |
| `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` | `P0-1` deixa de ser bloqueio e passa a "executado em <data>" |

Tudo isso foi feito em 2026-12-05, junto da correção (`LCORE-05` fechada).

---

## 8. Decisão do dono

O dono **aprovou a opção A** em 2026-12-05, nesta sessão: o `core` passa a depender do `sim` e reexporta a
fórmula. B, C e D foram recusadas.

## 9. Evidência da execução (`V`, 2026-12-05)

| Passo da §5 | Resultado |
|---|---|
| 1. `Cargo.toml` | `wyd-sim = { path = "../wyd-sim" }` em `[dependencies]` |
| 2. `combat/mod.rs` | **265 → 120 linhas**; saíram `Bps`, `mul_bps`, `DamageInput` e as 4 funções; ficaram `pub use wyd_sim::arithmetic::{mul_bps, Bps}`, `pub use wyd_sim::damage::{...}` (inclui `STAT_SOURCE`), `AttackRules` e `Durability` |
| 3. testes do `core` | testes do módulo → 4: `formula_reexportada_e_a_do_sim`, `entrada_neutra_e_absorcao_saturam`, alcance e durabilidade; `cargo test -p wyd-core --lib` = **verdes** |
| 4. critério de pronto da entrega | o DoD aponta `formula_reexportada_e_a_do_sim`; bloco "Evidência de execução (2026-12-05)" acrescentado |
| 5. `wyd-core-0.1.0.md` / `requisitos.md` | `RF-CORE-004` ganhou a linha **Prova** |
| Verificação 2 | `grep -n 'fn attack_power\|fn effective_defense\|fn damage_after_absorb\|fn damage_chain\|struct DamageInput\|struct Bps\|fn mul_bps' crates/wyd-core/src/combat/mod.rs` → **sem saída** |
| Verificação 3 | `cargo tree -p wyd-core` → `wyd-core → wyd-sim`, sem ciclo (`wyd-sim` não depende do `core`) |
| Verificação 4 | mutação em `crates/wyd-sim/src/damage/mod.rs` (`absorb` da `fixture_250`: 19 → 39): `combat::tests::formula_reexportada_e_a_do_sim` **falhou** (230 ≠ 250); revertida, tudo verde |
| Verificação 1 e 5 | `cargo test -p wyd-core -p wyd-sim` verde; `make gate-fast` **PASS** |

**Limite:** a árvore `deprecated/` não foi compilada; a equivalência da cadeia continua provada pela fixture
documentada (250), não por captura do cliente 7662 (`LPRT-03`/`LPRT-06`).
