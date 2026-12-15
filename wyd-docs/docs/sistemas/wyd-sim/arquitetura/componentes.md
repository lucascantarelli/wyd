> Pergunta: "quais unidades de código o `wyd-sim` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-sim`
> Dono: equipe do wyd-sim

**Estado:** implementado em 2026-12-15 (`S0`/`S1`/`S2` aplicadas: `economy`/`movement` fora até `S3`; `fixtures` em teste; `modelo/`, `dominio/` e `aplicacao/resolver_ataque` puros; 42 testes verdes).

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

## `aplicacao/resolver_ataque`

- **Responsabilidade:** compor acerto e dano em um round (`S2`).
- **API:** `resolver_ataque(ataque: u32, defesa: u32, chance_acerto: Bps, roll: u32, vida: u32) -> Round` (`Round` em `modelo/rodada`).
- **Invariantes:** chama `dominio::acerto::hits` e `dominio::dano::damage_chain`; não recalcula regra nem faz IO.
- **Depende de:** `dominio/acerto`, `dominio/dano`, `modelo/{atributos,dano,rodada}`.
- **Testes:** inline (`aplicacao::resolver_ataque::tests`).
- **Risco:** médio.

## `scenario`

- **Responsabilidade:** duelo determinístico e relatório citável; orquestra `aplicacao/resolver_ataque` sem recalcular fórmula e ainda reúne entrada, execução e relatório até a `S4`.
- **API:** `Cenario::referencia`; `executar(&Cenario) -> Relatorio`; `hash_hex(u64) -> String`; tipos `Round` (reexportado de `modelo/rodada`) e `Relatorio`.
- **Invariantes:** mesma semente e entrada → mesmo texto e hash; sem I/O; relatório declara versões.
- **Fonte:** contrato de cenário do `wyd-sim`; composição via `aplicacao/resolver_ataque`, hash e versão.
- **Testes:** inline, `tests/contrato/formulas.rs` (hash de referência `cf856b3680e44e50` e semente zero estável) e `tests/propriedade.rs` (100 seeds).
- **Risco:** médio.

## Removidos na `S0` (decisão A de 2026-12-14)

- `economy`: sai do crate até `S3` (`LSIM-08`/`LSIM-09`); volta como `dominio/economia.rs` + `modelo/dinheiro.rs` com fonte.
- `movement`: sai do crate até `S3`; a expressão espera a fonte (`LSIM-09`).
- `fixtures` de produção: sai de `src/`; os auxiliares de leitura moram em `tests/comum/mod.rs` e os JSON em `tests/fixtures/sim/`.

## Tabela `S0` — entradas e saídas das fórmulas

| Módulo | Entrada → saída | Unidade / borda | Fonte | Versão |
|---|---|---|---|---|
| `damage` | `DamageInput` (base, attribute, gear_attack, skill_bps, buff_bps, crit_multiplier_bps, pierce, defense, resist_bps, absorb) → `u32` | inteiro; satura em zero; `Bps` em `10_000 = 100%` | `skills.md` §5; `formula/damage.rs` §3.2.1 | `1` |
| `accuracy` | `(accuracy: Bps, evasion: Bps) → Bps`; `(roll: u32, chance: Bps) → bool` | chance em `0..=10_000`; `roll < chance` | `formula/hit.rs` | `1` |
| `drop` | `(SlotDivisor, roll: u32) → bool` | `divisor <= 1` sempre; resto zero | `drops.md` §1 | `1` |
| `regen` | `(rate_per_second: u32, tick_hz: u32, &mut RegenAccumulator) → Result<u32, &'static str>`; `(current, max, amount) → u32` | `tick_hz = 0` erro; resto carrega; teto satura | `formula/regen.rs` | — |
| `xp` | `(LevelState, amount: u64, &impl ExpTable) → LevelState`; `(LevelState, &impl ExpTable) → Option<u64>` | curva do conteúdo; excedente retido no teto | `progressao.md` §7; `formula/progression.rs` | — |
| `arithmetic` | `Bps` e `(value, bps) → u32`; `(numerador, denominador) → Option<u64>` | trunca bps; divisor zero `None`; meio para longe do zero | `LSIM-04` | — |
| `scenario` | `Cenario → Relatorio { texto, hash, rounds }` | determinístico pela semente; hash FNV-1a 64 bits | contrato de cenário | `1` / conteúdo `7` |

**Aplicado na `S2` (2026-12-15):** as fórmulas das linhas acima vivem em `dominio/` e os tipos de valor em `modelo/`; `scenario` chama `aplicacao/resolver_ataque` e não recalcula dano nem acerto. Os módulos históricos (`damage`, `accuracy`, `drop`, `regen`, `xp`, `arithmetic`) continuam públicos por `pub use`.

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
│   ├── item.rs
│   ├── nivel.rs
│   └── rodada.rs
├── dominio/
│   ├── mod.rs
│   ├── acerto.rs
│   ├── aritmetica.rs
│   ├── dano.rs
│   ├── drop.rs
│   ├── progressao.rs
│   └── regeneracao.rs
├── aplicacao/
│   ├── mod.rs
│   └── resolver_ataque.rs
├── scenario/mod.rs
├── accuracy/mod.rs    # compatibilidade
├── arithmetic/mod.rs  # compatibilidade
├── damage/mod.rs      # compatibilidade
├── drop/mod.rs        # compatibilidade
├── regen/mod.rs       # compatibilidade
└── xp/mod.rs          # compatibilidade
crates/wyd-sim/tests/
├── comum/mod.rs             # auxiliares de fixture (S0)
├── contrato.rs
├── contrato/
│   ├── fixtures.rs
│   └── formulas.rs
├── fixtures/sim/            # accuracy.json, damage.json, drop.json
└── propriedade.rs
```

*Página de arquitetura. As unidades existem em `crates/wyd-sim/src/` (25 `.rs`, 24 funções públicas,
22 blocos `#[test]` em `src/`, 2 alvos `contrato`/`propriedade` e 42 testes verdes no crate); sem
coeficiente inventado, sem curva de EXP inventada e sem fixture dourada de balanceamento.*
