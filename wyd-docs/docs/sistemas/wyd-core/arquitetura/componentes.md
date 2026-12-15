> Pergunta: "quais unidades de código o `wyd-core` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-core`
> Dono: equipe do wyd-core

**Estado:** implementado em 2026-12-15 (`C0`, `C1` e `C2` aplicadas; nenhum marcador vazio; `modelo/` e `dominio/` por assunto com wrappers de compatibilidade; 40 testes verdes).

## `modelo` e `dominio` (`C2`)

- **Responsabilidade:** tipos de valor em `modelo/{id,atributos,posicao,mundo}.rs` e regra pura por assunto em `dominio/{personagem,combate,habilidade,missao,cena,ia}`.
- **Invariantes:** `modelo` não contém regra; `dominio` não importa `porta`, `adaptador`, `tokio` ou `sqlx`; a fórmula de dano continua vindo do `wyd-sim`.
- **Depende de:** `wyd-sim` (somente no reexport de dano), `modelo`.
- **Testes:** inline nos módulos de domínio e em `tests/unidade/`.
- **Risco:** alto — é a regra de jogo pura.

## `tick`

- **Responsabilidade:** avançar a simulação em passos discretos, determinísticos, com semente fixa.
- **API:** `Sorteio::novo/proximo/estado`; `Simulacao::nova/cena/mundo/mundo_mut/tick/avancar/resumo`.
- **Invariantes:** sem `sleep`, relógio ou I/O; mesma semente → mesma sequência; ordem por `BTreeMap` de `EntityId`.
- **Depende de:** `modelo` e `dominio/cena` (os caminhos `entities`/`scene` reexportam); as portas de eventos e persistência existem desde a `C0`; a ligação no tick fica para `C3`/`C4`.
- **Testes:** `tests/unidade/tick.rs` (determinismo, semente, limites, regressão, cena vazia e semente zero).
- **Risco:** alto — tick é a espinha dorsal.

## `entities` (compatibilidade) e `modelo`

- **Responsabilidade:** ECS mínimo em memória; criação, remoção, leitura e iteração determinística; os tipos de valor moram em `modelo/` e `entities` mantém o caminho histórico.
- **API:** `EntityId::get`; `Ponto::novo`; `Mundo::new/spawn/despawn/get/get_mut/len/is_empty/iter/ids/resumo`.
- **Invariantes:** sem I/O; ordem de iteração é a dos identificadores; componentes da fatia: posição, deslocamento e vida.
- **Depende de:** nenhum.
- **Testes:** `tests/unidade/tick.rs::mundo_faz_crud_e_a_ordem_e_a_dos_identificadores`.
- **Risco:** médio.

## `scene` (compatibilidade) e `dominio/cena`

- **Responsabilidade:** contêiner de limites retangulares da cena; limitar posição ao plano; a regra pura mora em `dominio/cena/area.rs`.
- **API:** `Cena::nova/contem/limitar`.
- **Invariantes:** mapa, colisão e tiles não existem nesta fatia (dependem do catálogo de mapas no `wyd-db`); a ausência é declarada.
- **Depende de:** `modelo`.
- **Testes:** `tests/unidade/tick.rs::posicao_e_limitada_a_cena` e `tests/unidade/combate.rs::cena_limita_bordas_e_dimensao_zero`; a regra pura fica em `dominio/cena/area.rs`.
- **Risco:** médio.

## `combat` (compatibilidade) e `dominio/combate`

- **Responsabilidade:** alcance Chebyshev, desgaste, morte e reexportação da cadeia de dano do `wyd-sim`; ataque, defesa e morte moram em `dominio/combate/`.
- **API:** `AttackRules::new/distance/in_range`; `Durability::new/current/wear/usable`; `sem_vida`; reexports de `damage_chain`, `attack_power`, `effective_defense`, `damage_after_absorb`, `DamageInput`, `STAT_SOURCE`, `Bps`, `mul_bps`.
- **Invariantes:** fórmula vem do `wyd-sim` (não recalcula); sem `f32`/`f64`, relógio ou aleatório; alcance zero é recusado.
- **Depende de:** `wyd-sim`, `modelo`.
- **Testes:** inline (`dominio::combate::tests`, `ataque` e `defesa`), `formula_reexportada_e_a_do_sim`, `morte_so_em_vida_zero` e `tests/unidade/combate.rs` (alvo/alcance Chebyshev na fronteira, morte e durabilidade zeradas).
- **Risco:** alto — combate é regra.

## `ai` (compatibilidade) e `dominio/ia`

- **Responsabilidade:** política determinística de mob: perseguir, atacar, ocioso ou morto; percepção em `dominio/ia/percepcao.rs` e decisão em `dominio/ia/decisao.rs`.
- **API:** `EstadoMob`, `Percepcao`, `passo`, `trajetoria`.
- **Invariantes:** sem relógio nem aleatório; vida zero encerra; recebe distância e alcance por entrada.
- **Depende de:** `dominio/combate` (`sem_vida`).
- **Testes:** inline (`dominio::ia::decisao::tests`) e `tests/unidade/combate.rs::morte_zera_durabilidade_e_encerra_ia`.
- **Risco:** médio.

## `classes` (compatibilidade) e `dominio/personagem`

- **Responsabilidade:** catálogo fechado das quatro classes, ficha do nível 1, estilo, HP/MP máximos, linhagem e progressão; a classe é separada da habilidade.
- **API:** `Classe::{TODAS, nome, ficha, estilo, max_hp, max_mp}`; `Estilo`; `Ficha`.
- **Invariantes:** somente as quatro classes do cliente (`TK`, `FM`, `BM`, `HT`); sem raça; `ClassMaster`/Arch fora desta fatia.
- **Depende de:** nenhum.
- **Testes:** inline (`dominio::personagem::{classe,progressao,linhagem}`) e `tests/unidade/classes.rs`.
- **Fonte:** `deprecated/docs/wyd/classes.md` §1.1 (`Basedef.cpp` e `BaseMob` do 7662).
- **Risco:** médio.

## `skills` (compatibilidade) e `dominio/habilidade`

- **Responsabilidade:** aquisição de skill, degraus e rejeições tipadas; alvo, custo e efeito separados em `dominio/habilidade/`.
- **API:** `Degrau`, `Skill`, `ErroSkill`, `Personagem::novo`, `aprender`.
- **Invariantes:** classe e linhagem; máximo de 24 skills; 9ª exige a 8ª da mesma linhagem; custo, nível mínimo e fama mínima vêm da ficha de entrada; catálogo de conteúdo é do `wyd-db`.
- **Depende de:** `dominio/personagem`.
- **Testes:** inline (`dominio::habilidade::tests`) e `tests/unidade/skills_quests.rs` (rejeições `JaAprendida` e `Prerequisito`).
- **Fonte:** `deprecated/docs/wyd/skills.md` §1–§2. O catálogo das 12 linhagens e os limiares das 10ª–12ª ficam `H` até o conteúdo do `wyd-db`.
- **Risco:** alto — skill é regra.

## `quests` (compatibilidade) e `dominio/missao`

- **Responsabilidade:** objetivos contáveis, progresso monotônico e estado da quest em `dominio/missao/estado.rs`.
- **API:** `Objetivo::novo/progredir/concluido`; `EstadoQuest`; `Quest::nova/aceitar/progredir`.
- **Invariantes:** progresso satura no alvo; quest sem objetivo não ativa; objetivo desconhecido não muda estado; recompensa e texto não são inventados.
- **Depende de:** nenhum.
- **Testes:** inline (`dominio::missao::estado::tests`) e `tests/unidade/skills_quests.rs` (aceite único, progresso antes/depois do aceite e conclusão).
- **Fonte:** modelo de quest do manual de sistemas/quests; catálogo, recompensa e conteúdo ficam `H` no `wyd-db`.
- **Risco:** médio.

## `porta/eventos` e `adaptador/memoria/barramento`

- **Responsabilidade:** porta de eventos internos e barramento em memória determinístico (`C0`).
- **API:** `Evento { assunto, origem }`; `PortaDeEventos::{publicar, drenar}`; `BarramentoEmMemoria::novo`.
- **Invariantes:** FIFO; sem payload pessoal; sem paralelismo de despacho.
- **Depende de:** `modelo` apenas para `EntityId` (compatibilidade em `entities`).
- **Testes:** `tests/unidade/portas.rs::barramento_preserva_ordem_e_drena`.
- **Fonte:** decisão do dono de 2026-12-14 (`checklist-aceite-donos.md` §3.2; plano §8.1, opção A). Não é regra de manual.
- **Risco:** baixo.

## `porta/persistencia` e `adaptador/memoria/repositorio`

- **Responsabilidade:** porta de persistência de entidades e repositório em memória para teste (`C0`).
- **API:** `ErroPersistencia::{Indisponivel, Invalida}`; `PortaDePersistencia::{salvar, carregar}`; `RepositorioEmMemoria::novo`.
- **Invariantes:** sem `sqlx`, SQL ou driver; ausência é `Ok(None)`; salvar o mesmo id substitui; `BTreeMap` determinístico.
- **Depende de:** `modelo` (compatibilidade em `entities`).
- **Testes:** `tests/unidade/portas.rs` (guardar, atualizar, ausente).
- **Fonte:** decisão do dono de 2026-12-14 (`checklist-aceite-donos.md` §3.2; plano §8.1, opção A); adaptador de memória é só de teste/simulação.
- **Risco:** alto — fronteira de persistência.

## Módulos removidos na `C0`

- `observability`: saiu do core; métrica é do `wyd-server` (decisão A de 2026-12-14).
- `validation`: saiu do core; validação vira erro tipado na borda de cada regra.

## Matriz `C0` — regra → módulo → teste → fonte

| Regra | Módulo | Teste | Fonte |
|---|---|---|---|
| Tick determinístico e ordem do ECS | `tick`, `modelo/mundo` (compat. `entities`) | `tests/unidade/tick.rs` + inline | `H` — contrato técnico `RF-CORE-001/002`; manual não define tick |
| Limites da cena | `dominio/cena` (compat. `scene`) | `tests/unidade/tick.rs::posicao_e_limitada_a_cena` + `tests/unidade/combate.rs::cena_limita_bordas_e_dimensao_zero` | `H` — catálogo de mapas/colisão bloqueado (`RF-CORE-003`) |
| Quatro classes, ficha, estilo e HP/MP | `dominio/personagem` (compat. `classes`) | `tests/unidade/classes.rs` + inline | `deprecated/docs/wyd/classes.md` §1.1 |
| Linhagens | `dominio/habilidade` (compat. `skills`) | `tests/unidade/skills_quests.rs::oitava_guarda_a_linhagem_da_nona` + `linhagem_comportamento` | `deprecated/docs/wyd/skills.md` §1–§2; catálogo das 12 linhagens `H` |
| Skills, degraus, custo, fama, nível e limite de 24 | `dominio/habilidade` (compat. `skills`) | `tests/unidade/skills_quests.rs` + inline | `deprecated/docs/wyd/skills.md` §1–§2; limiares 10ª–12ª vêm da ficha de entrada |
| Quests, progresso e conclusão | `dominio/missao` (compat. `quests`) | `tests/unidade/skills_quests.rs` + inline | Manual de sistemas/quests; conteúdo e recompensa `H` no `wyd-db` |
| Cadeia de dano | `dominio/combate` (compat. `combat`, reexporta `wyd-sim`) | inline `formula_reexportada_e_a_do_sim` + fixtures do sim | `deprecated/docs/wyd/skills.md` §5; `deprecated/crates/wyd-sim/src/formula/damage.rs` §3.2.1 |
| Alcance Chebyshev e durabilidade | `dominio/combate` (compat. `combat`) | inline `dominio::combate` + `tests/unidade/combate.rs` | `H` — sem página de manual; `RF-CORE-004` |
| IA de mob | `dominio/ia` (compat. `ai`) | inline `dominio::ia::decisao::tests` + `tests/unidade/combate.rs::morte_zera_durabilidade_e_encerra_ia` | `H` — política mínima sem página de manual |
| Eventos internos | `porta/eventos`, `adaptador/memoria/barramento` | `tests/unidade/portas.rs` | Decisão `C0` de 2026-12-14 (contrato técnico) |
| Persistência de entidades | `porta/persistencia`, `adaptador/memoria/repositorio` | `tests/unidade/portas.rs` | Decisão `C0` de 2026-12-14 (contrato técnico) |

## Árvore de código e de teste

```text
crates/wyd-core/src/
├── lib.rs
├── tick/mod.rs
├── adaptador/memoria/{mod,barramento,repositorio}.rs
├── porta/{mod,eventos,persistencia}.rs
├── modelo/
│   ├── mod.rs
│   ├── id.rs
│   ├── atributos.rs
│   ├── posicao.rs
│   └── mundo.rs
├── dominio/
│   ├── mod.rs
│   ├── personagem/{mod,classe,linhagem,progressao}.rs
│   ├── combate/{mod,ataque,defesa,morte}.rs
│   ├── habilidade/{mod,alvo,custo,efeito}.rs
│   ├── missao/{mod,estado}.rs
│   ├── cena/{mod,area}.rs
│   └── ia/{mod,percepcao,decisao}.rs
├── ai/mod.rs           # compatibilidade
├── classes/mod.rs      # compatibilidade
├── combat/mod.rs       # compatibilidade
├── entities/mod.rs     # compatibilidade
├── quests/mod.rs       # compatibilidade
├── scene/mod.rs        # compatibilidade
└── skills/mod.rs       # compatibilidade
crates/wyd-core/tests/
├── unidade.rs
└── unidade/
    ├── classes.rs
    ├── combate.rs
    ├── portas.rs
    ├── skills_quests.rs
    └── tick.rs
```

*Página de arquitetura. As unidades existem em `crates/wyd-core/src/` (41 `.rs`, 46 funções públicas,
20 blocos `#[test]` em `src/`, 1 alvo `unidade` com 5 assuntos e 6 arquivos de teste, e 40 testes
verdes no crate); a prova de fio continua bloqueada por `LPRT-03`.*
