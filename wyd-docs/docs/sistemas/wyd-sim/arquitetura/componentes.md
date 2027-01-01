> Pergunta: "quais unidades de código o `wyd-sim` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-sim`
> Dono: equipe do wyd-sim

**Estado:** implementado em 2026-12-17 (`S0`–`S5` concluídas: `S3` devolveu `economy`/`movement` com `LSIM-08`/`LSIM-09` fechadas e criou os casos de uso de aplicação; `fixtures` em teste; `modelo/`, `dominio/`, `aplicacao` e `cenario/{entrada,execucao,relatorio}` puros; `scenario` é fachada; 36 `.rs` em `src/` (1321 linhas), 29 funções públicas, 11 `.rs` de teste (1083 linhas), 4 alvos e 70 testes verdes; guardas de IO/teto em `tests/qualidade/guardas.rs` + `guardas/regras.rs`; `cargo doc --no-deps -p wyd-sim` verde; plano de camadas concluído e nenhum pendente executável restante no `wyd-sim`).

## `dominio/dano` (`damage` em compatibilidade)

- **Responsabilidade:** cálculo de dano físico/mágico e mitigação a partir de entrada tipada.
- **API:** `DamageInput::new`; `attack_power`; `effective_defense`; `damage_after_absorb`; `damage_chain`; `fixture_250`.
- **Invariantes:** função pura; sem I/O, estado, relógio ou RNG; aritmética inteira; saturação em zero.
- **Fonte e versão:** `deprecated/crates/wyd-sim/src/formula/damage.rs` §3.2.1; `deprecated/docs/wyd/skills.md` §5; `FORMULA_VERSION = 1`.
- **Testes:** inline, fixtures `damage.json` (8 vetores) e `tests/contrato/formulas.rs` (zero, `u32::MAX`, truncamento e resistência total).
- **Risco:** alto — dano é regra de jogo.

## `dominio/acerto` (`accuracy` em compatibilidade)

- **Responsabilidade:** chance de acerto e resolução do golpe.
- **API:** `hit_chance_bps(accuracy: Bps, evasion: Bps) -> Bps`; `hits(roll: u32, chance: Bps) -> bool`.
- **Invariantes:** chance em `0..=10000` bps; metade aberta em cima (`roll < chance`); sem RNG no sim.
- **Fonte e versão:** `deprecated/crates/wyd-sim/src/formula/hit.rs`; `FORMULA_VERSION = 1`.
- **Testes:** inline, fixture `accuracy.json` (7 vetores) e `tests/contrato/formulas.rs` (zero, limite e saturação).
- **Risco:** médio.

## `dominio/drop` (`drop` em compatibilidade)

- **Responsabilidade:** regra de queda por divisor do slot.
- **API:** `SlotDivisor::new/raw` (em `modelo/item`); `drops(divisor: SlotDivisor, roll: u32) -> bool`.
- **Invariantes:** `divisor <= 1` cai sempre; senão `roll % divisor == 0`; não sorteia e não escala por nível.
- **Fonte e versão:** `deprecated/docs/wyd/sistemas/drops.md` §1 (`TMSrv/MobKilled.cpp:2759-2887`, `Basedef.cpp:222-239`); `FORMULA_VERSION = 1`.
- **Testes:** inline, fixture `drop.json` (9 vetores) e `tests/contrato/formulas.rs` (divisor zero, um e maior `roll`).
- **Risco:** médio.

## `dominio/economia` (`economy` em compatibilidade)

- **Responsabilidade:** repasse de imposto ao dono do castelo (`LSIM-08`, `S3`).
- **API:** `repasse(imposto_bruto: Dinheiro, share_bps: Bps) -> Dinheiro`; `SHARE_PADRAO_BPS = 4_000`; `Dinheiro::{new, unidades}` em `modelo/dinheiro`.
- **Invariantes:** `repasse = div_round(imposto_bruto × share_bps, 10 000)` com uma única aplicação de arredondamento meio-para-longe-do-zero (`LSIM-04`); `share_bps` vem do conteúdo (4 000 é o primeiro valor provado, provisório e a calibrar); produto calculado em `u128` e resultado saturado em `u64::MAX`; sem `f64`; não calcula imposto bruto nem rateia por cidade.
- **Fonte e versão:** decisão do dono de 2026-12-14 (`LSIM-08`; `checklist-aceite-donos.md` §7.2.4; `questionario-formulas-em-aberto.md` §2); `FORMULA_VERSION = 1`.
- **Testes:** inline, fixture `economy.json` (7 vetores) e `tests/contrato/formulas.rs` (zero, arredondamento e overflow).
- **Risco:** médio — dinheiro e balanceamento provisório; o `wyd-server` não consome `repasse` porque não há fluxo de imposto/loja no planejamento do servidor (pergunta aberta em `wyd-server/lacunas.md` §19).

## `dominio/movimento` (`movement` em compatibilidade)

- **Responsabilidade:** deslocamento puro por tick (`LSIM-09`, `S3`).
- **API:** `deslocamento(velocidade: u32, ticks: u32, terreno_bps: Bps) -> u64`; `TERRENO_NEUTRO_BPS = 10_000`.
- **Invariantes:** `delta = div_round(velocidade × ticks × terreno_bps, 10 000)`, uma vez, inteiro; terreno neutro `10 000` (100%); produto em `u128` e resultado saturado em `u64::MAX`; sem colisão, direção por eixo, relógio ou RNG; não lê mapa nem sessão.
- **Fonte e versão:** expressão A do `questionario-formulas-em-aberto.md` §3, adotada pelo dono em 2026-12-17 como fonte/decisão final (`lacunas.md` §2/§6); contrato do passo 6 do esqueleto (`wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md` §2); `FORMULA_VERSION = 1`.
- **Testes:** inline, fixture `movement.json` (8 vetores) e `tests/contrato/formulas.rs` (zero, terreno, arredondamento e overflow).
- **Risco:** médio — o passo 6 do `wyd-server` passou a consumir a fórmula em 2026-12-17 (`bootstrap/composicao/mundo.rs`, com velocidade do `Action.speed`, terreno neutro e limite por eixo); o mapa/colisão e o consumo no `wyd-core` seguem fora.

## `dominio/regeneracao` (`regen` em compatibilidade)

- **Responsabilidade:** regeneração por tick sem perder fração e aplicação com teto.
- **API:** `RegenAccumulator::carry`; `per_tick(rate_per_second: u32, tick_hz: u32, &mut RegenAccumulator) -> Result<u32, &'static str>`; `apply_to(current: u32, max: u32, amount: u32) -> u32`.
- **Invariantes:** `tick_hz = 0` é erro; resto carrega entre ticks; taxa-base é entrada.
- **Fonte:** `deprecated/crates/wyd-sim/src/formula/regen.rs`; sem constante `FORMULA_VERSION` própria nesta fatia.
- **Testes:** inline e `tests/contrato/formulas.rs` (zero, `tick_hz = 0`, overflow e teto).
- **Risco:** médio.

## `dominio/progressao` (`xp` em compatibilidade)

- **Responsabilidade:** progressão por tabela de EXP do conteúdo e retenção do excedente no teto.
- **API:** `ExpTable::{exp_for_level, max_level}`; `ExpCurve::new`; `grant_exp(state: LevelState, amount: u64, table: &impl ExpTable) -> LevelState`; `exp_to_next(state, table) -> Option<u64>`; `LevelState` em `modelo/nivel`.
- **Invariantes:** curva começa em zero e não retrocede; sem curva inventada (o build 7662 não publica EXP); nível máximo do Mortal é 400.
- **Fonte:** `deprecated/crates/wyd-sim/src/formula/progression.rs`; `deprecated/docs/wyd/progressao.md` §7; os limiares são conteúdo (`H` para a curva numérica). Sem `FORMULA_VERSION` própria nesta fatia.
- **Testes:** inline e `tests/contrato/formulas.rs` (curva vazia/regressiva, nível máximo e retenção no teto).
- **Risco:** médio.

## `dominio/aritmetica` e `modelo/atributos` (`arithmetic` em compatibilidade)

- **Responsabilidade:** primitivas inteiras compartilhadas (basis points, multiplicação, divisão arredondada).
- **API:** `Bps::{new, from_percent, raw, clamp, apply}`; `mul_bps(value: u32, bps: u32) -> u32`; `div_round(numerador: u64, denominador: u64) -> Option<u64>`.
- **Invariantes:** saturação em `u32::MAX`; divisão por zero devolve `None`; arredondamento meio-para-longe-do-zero; sem `f64`.
- **Fonte:** decisão `LSIM-04` (aritmética inteira); sem constante de versão própria.
- **Testes:** inline e `tests/contrato/formulas.rs` (divisão por zero, arredondamento e saturação).
- **Risco:** alto — base de todas as fórmulas.

## `version` e `hash`

- **Responsabilidade:** versões do conjunto e hash determinístico do relatório.
- **API:** `Versoes::default/cabecalho`; `FORMULA_VERSION = 1`; `CONTENT_VERSION = 7`; `fnv1a(&[u8]) -> u64`.
- **Invariantes:** mudança de código que altere resultado incrementa `formula_version`; conteúdo usa `content_version = 7`.
- **Fonte:** `LSIM-02`; `version/mod.rs`; `hash.rs`.
- **Testes:** inline (`version::tests`), `tests/contrato/formulas.rs` (`FORMULA_VERSION = 1`, `CONTENT_VERSION = 7`, FNV-1a vazio e `hash_hex(0)`) e `tests/propriedade.rs`.
- **Risco:** baixo.

## `aplicacao`

- **Responsabilidade:** compor fórmulas em casos de uso (`S2`/`S3`): `resolver_ataque`, `resolver_drop` e `calcular_progressao`.
- **API:** `resolver_ataque(ataque: u32, defesa: u32, chance_acerto: Bps, roll: u32, vida: u32) -> Round` (`Round` em `modelo/rodada`); `resolver_drop(divisor: SlotDivisor, roll: u32) -> bool`; `calcular_progressao(estado: LevelState, exp_recebida: u64, tabela: &impl ExpTable) -> ResultadoProgressao { estado, exp_para_proximo }`.
- **Invariantes:** chama `dominio::acerto::hits` e `dominio::dano::damage_chain`; `resolver_drop` aplica o divisor via `dominio::drop::drops`; o divisor efetivo (`divisor_efetivo`, revisão de 2026-12-31 de `LSIM-10`) mora em `dominio::drop`; `calcular_progressao` chama `grant_exp` e depois `exp_to_next`; não recalcula regra nem faz IO.
- **Depende de:** `dominio/{acerto,dano,drop,progressao}`, `modelo/{atributos,dano,item,nivel,rodada}`.
- **Testes:** inline (`aplicacao::*::tests`) e `tests/aplicacao.rs` (4 testes pelo crate público).
- **Risco:** médio.

## `cenario` (`scenario` em compatibilidade)

- **Responsabilidade:** duelo determinístico e relatório citável, separado em `entrada`, `execucao` e `relatorio` (`S4`); orquestra `aplicacao/resolver_ataque` sem recalcular fórmula. `scenario/mod.rs` só reexporta a API histórica.
- **API:** `Cenario::referencia`; `executar(&Cenario) -> Relatorio`; `hash_hex(u64) -> String`; tipos `Round` (reexportado de `modelo/rodada`) e `Relatorio`.
- **Invariantes:** mesma semente e entrada → mesmo texto e hash; sem I/O; relatório declara versões; agregação de vida na ordem dos rounds.
- **Fonte:** contrato de cenário do `wyd-sim`; composição via `aplicacao/resolver_ataque`, hash e versão.
- **Testes:** inline (`cenario::{entrada,execucao,relatorio}::tests`), `tests/cenario/paridade.rs` com fixture `tests/fixtures/cenario/cenario.json` (repetição, hash `cf856b3680e44e50`, versão e agregação), `tests/contrato/formulas.rs` (hash de referência e semente zero estável) e `tests/propriedade.rs` (100 seeds).
- **Risco:** médio.

## Guardas da `S5`

- **Responsabilidade:** provar que o caminho de simulação não faz IO e que o teto de 300 linhas vale na biblioteca e nos testes.
- **API:** `tests/qualidade/guardas.rs` (7 testes) e `tests/qualidade/guardas/regras.rs` (funções puras de varredura).
- **Invariantes:** `src/` não usa `std::fs`, `std::io`, `std::net`, `std::process`, `std::env`, `std::time`, clientes externos (`reqwest`, `sqlx`, `tokio` etc.), socket, arquivo, `Command::new` nem `println!`; `Cargo.toml` não declara dependência de produção (`serde_json` só em `dev-dependencies`); `src/` e `tests/` ficam em ≤300 linhas por arquivo.
- **Como prova:** varredura real de `src/`, `tests/` e `Cargo.toml`; comentários e blocos `#[cfg(test)]` ficam fora da guarda de IO; prova sintética reprova pelo nome (`src/dominio/grande.rs (302 linhas)`, `tests/cenario/grande.rs (301 linhas)`) e ignora o módulo com 300 linhas; repetição da guarda devolve o mesmo resultado ordenado.
- **Testes:** `tests/qualidade/guardas.rs` (inclui `simulacao_de_referencia_permanece_deterministica`, hash `cf856b3680e44e50`).
- **Risco:** baixo.

## Removidos na `S0` e devolvidos na `S3`

- `economy`: removido em 2026-12-15 (`S0`); voltou em 2026-12-17 (`S3`) como `dominio/economia.rs` + `modelo/dinheiro.rs`, com `LSIM-08` fechada (parâmetro provisório), fixture `economy.json` e fachada `economy/mod.rs`.
- `movement`: removido em 2026-12-15 (`S0`); voltou em 2026-12-17 (`S3`) como `dominio/movimento.rs` com `LSIM-09` fechada (expressão A adotada pelo dono), fixture `movement.json` e fachada `movement/mod.rs`.
- `fixtures` de produção: saiu de `src/` em 2026-12-15 (`S0`) e segue fora; os auxiliares de leitura moram em `tests/comum/mod.rs` e os JSON em `tests/fixtures/sim/`.

## Tabela `S0` — entradas e saídas das fórmulas

| Módulo | Entrada → saída | Unidade / borda | Fonte | Versão |
|---|---|---|---|---|
| `damage` | `DamageInput` (base, attribute, gear_attack, skill_bps, buff_bps, crit_multiplier_bps, pierce, defense, resist_bps, absorb) → `u32` | inteiro; satura em zero; `Bps` em `10_000 = 100%` | `skills.md` §5; `formula/damage.rs` §3.2.1 | `1` |
| `accuracy` | `(accuracy: Bps, evasion: Bps) → Bps`; `(roll: u32, chance: Bps) → bool` | chance em `0..=10_000`; `roll < chance` | `formula/hit.rs` | `1` |
| `drop` | `(SlotDivisor, roll: u32) → bool` | `divisor <= 1` sempre; resto zero | `drops.md` §1 | `1` |
| `economia` | `(Dinheiro, share_bps: Bps) → Dinheiro` | inteiro em unidades menores; uma aplicação de arredondamento; satura em `u64::MAX` | `LSIM-08` (decisão de 2026-12-14) | `1` |
| `movimento` | `(velocidade: u32, ticks: u32, terreno_bps: Bps) → u64` | inteiro; terreno neutro `10 000`; uma aplicação de arredondamento; satura em `u64::MAX` | `LSIM-09` expressão A (2026-12-17) | `1` |
| `regen` | `(rate_per_second: u32, tick_hz: u32, &mut RegenAccumulator) → Result<u32, &'static str>`; `(current, max, amount) → u32` | `tick_hz = 0` erro; resto carrega; teto satura | `formula/regen.rs` | — |
| `xp` | `(LevelState, amount: u64, &impl ExpTable) → LevelState`; `(LevelState, &impl ExpTable) → Option<u64>` | curva do conteúdo; excedente retido no teto | `progressao.md` §7; `formula/progression.rs` | — |
| `arithmetic` | `Bps` e `(value, bps) → u32`; `(numerador, denominador) → Option<u64>` | trunca bps; divisor zero `None`; meio para longe do zero | `LSIM-04` | — |
| `cenario` (`scenario` compatível) | `Cenario → Relatorio { texto, hash, rounds }` | determinístico pela semente; hash FNV-1a 64 bits | contrato de cenário | `1` / conteúdo `7` |

**Aplicado na `S2` (2026-12-15):** as fórmulas das linhas acima vivem em `dominio/` e os tipos de valor em `modelo/`; `scenario` chama `aplicacao/resolver_ataque` e não recalcula dano nem acerto. **Aplicado na `S3` (2026-12-17):** `economia` (`modelo/dinheiro.rs` + `dominio/economia.rs`) e `movimento` (`dominio/movimento.rs`) voltaram com `FORMULA_VERSION = 1` e fixtures `economy.json`/`movement.json`; `aplicacao/{resolver_drop,calcular_progressao}.rs` compõem drop e progressão; as fachadas `economy/mod.rs` e `movement/mod.rs` mantêm os caminhos históricos. **Aplicado na `S4` (2026-12-17):** `cenario/{entrada,execucao,relatorio}.rs` assumem a entrada, a execução e o relatório; `scenario/mod.rs` vira fachada com `pub use crate::cenario::*`; a fixture de paridade fica em `tests/fixtures/cenario/cenario.json` e é lida no alvo de teste `tests/cenario.rs`. Os módulos históricos (`damage`, `accuracy`, `drop`, `regen`, `xp`, `arithmetic`, `economy`, `movement`) continuam públicos por `pub use`.

## Árvore de código e de teste

```text
crates/wyd-sim/src/
├── lib.rs
├── hash.rs
├── version/mod.rs
├── modelo/
│   ├── mod.rs
│   ├── atributos.rs
│   ├── dano.rs
│   ├── dinheiro.rs
│   ├── item.rs
│   ├── nivel.rs
│   └── rodada.rs
├── dominio/
│   ├── mod.rs
│   ├── acerto.rs
│   ├── aritmetica.rs
│   ├── dano.rs
│   ├── drop.rs
│   ├── economia.rs
│   ├── movimento.rs
│   ├── progressao.rs
│   └── regeneracao.rs
├── aplicacao/
│   ├── mod.rs
│   ├── calcular_progressao.rs
│   ├── resolver_ataque.rs
│   └── resolver_drop.rs
├── cenario/
│   ├── mod.rs
│   ├── entrada.rs
│   ├── execucao.rs
│   └── relatorio.rs
├── scenario/mod.rs    # compatibilidade (reexporta cenario)
├── accuracy/mod.rs    # compatibilidade
├── arithmetic/mod.rs  # compatibilidade
├── damage/mod.rs      # compatibilidade
├── drop/mod.rs        # compatibilidade
├── economy/mod.rs     # compatibilidade
├── movement/mod.rs    # compatibilidade
├── regen/mod.rs       # compatibilidade
└── xp/mod.rs          # compatibilidade
crates/wyd-sim/tests/
├── aplicacao.rs             # casos de uso (S3)
├── aplicacao/composicao.rs
├── cenario.rs
├── cenario/
│   └── paridade.rs          # fixture, repetição, hash e agregação (S4)
├── comum/mod.rs             # auxiliares de fixture (S0)
├── contrato.rs
├── contrato/
│   ├── fixtures.rs
│   ├── formulas.rs
│   ├── guardas.rs           # guarda de IO e teto (S5)
│   └── guardas/regras.rs    # funções puras da guarda (S5)
├── fixtures/
│   ├── cenario/cenario.json # paridade do cenário (S4)
│   └── sim/                 # accuracy.json, damage.json, drop.json, economy.json, movement.json
└── propriedade.rs
```

*Página de arquitetura. As unidades existem em `crates/wyd-sim/src/` (36 `.rs`, 1321 linhas, 29 funções públicas,
34 blocos `#[test]` em `src/`, 11 `.rs` de teste com 1083 linhas, 4 alvos `aplicacao`/`cenario`/`contrato`/`propriedade`
e 70 testes verdes no crate); sem coeficiente inventado, sem curva de EXP inventada e sem fixture dourada de balanceamento.
`S3`/`S4`/`S5` concluídas em 2026-12-17 (IO proibido em `src/`, teto de 300 em `src/` e `tests/`, `economy`/`movement` com
fixtures e casos de uso de aplicação); o plano de camadas do `wyd-sim` está concluído e não há pendente executável.*
