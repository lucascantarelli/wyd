# Plano do `wyd-core`: camadas, testes e regras de mundo

> Pergunta: "como o `wyd-core` separa entidades, regras de classe/skill/quest/combate, orquestração do tick e portas de persistência sem duplicar a fórmula do `wyd-sim` nem esconder regra em `mod.rs` gigante?"
> Público: desenvolvimento, arquitetura e QA do `wyd-core`
> Dono: equipe do `wyd-core`
> Base: [plano de testes](plano-de-testes.md); [métricas](metricas.md); [manual de domínio](../../../wyd/README.md); [classes](../../../wyd/classes.md); [progressão](../../../wyd/progressao.md); [economia](../../../wyd/economia.md); [itens](../../../wyd/itens.md); [reorganização do `wyd-sim`](../../../wyd-sim/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-protocol`](../../../wyd-protocol/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-server`](../../../wyd-server/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-15

**Estado:** aceito (2026-12-15). As fases `C0`, `C1` e `C2` foram aplicadas em 2026-12-15: portas de eventos e persistência com adaptadores em memória, remoção de `observability`/`validation`, testes de unidade para alvo/alcance, cena, morte/durabilidade/IA, rejeições de skill e quest, e extração de `modelo/` e `dominio/` por assunto (classe separada de habilidade, domínio sem porta/adaptador); `C3`–`C6` seguem pendentes.

**Início do planejamento (2026-12-14).** As 17 perguntas de aceite foram respondidas
([`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.2). O plano foi aceito em
2026-12-15 e a fase `C0` foi executada no mesmo dia.

A marcação foi por sistema (opção A da §9.1 do checklist): a linha deste sistema está marcada como aceita desde 2026-12-15.

| Decisão | Como fica neste plano |
|---|---|
| `Q2` camadas | confirmadas como escritas na §3 e na §4 |
| `Q3` fases | `C0`–`C6` e o critério de saída da §5 valem |
| `Q4` matriz | matriz reduzida: a prova é esta página, com a revisão §2 |
| `Q9` ramo | piso de 80% lido do `lcov.info`, em passo novo |
| `Q10` `tests/` | fora do denominador da cobertura, como no `wyd-db` |
| `Q11` teto | 300 linhas com guarda; nenhum arquivo acima hoje |
| `Q13` GAP | citação por seção e item, lida em 2026-12-14 |
| `Q17` verificação | aceite documental; a validação de documento é `make doc-build` (Zensical `--strict`) na fase `C0` e no primeiro PR |

**Estado do planejamento (`V`, 2026-12-14)**

| Estado | O que |
|---|---|
| Decidido | as 17 perguntas de aceite, as fases `C0`–`C6`, as regras da §3 e o destino dos quatro marcadores de uma linha (`A`, 2026-12-14); registro em [`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.2 |
| Em aberto | nenhuma decisão de dono; a decisão dos quatro marcadores está na §8.1 |
| Depende de | `wyd-sim` para a fórmula (ligado, §2.2) e `wyd-server`/`wyd-db` para a fase `C5` (ainda não ligados) |

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | árvore-alvo, fases, critérios de saída | esta página |
| `H` | regra de jogo ainda sem fonte ou sem teste | §8, com o ID da lacuna |
| `V` | módulos, tamanhos e testes existentes | comando, caminho e data na §2 |
| sem marca | contrato de domínio do manual | documentos citados em `Base:` |

## 1. Escopo e limites

O `wyd-core` é o núcleo autoritativo do mundo: tick, ECS, cena, entidades, combate, classes,
IA, skills e quests. Ele consome fórmulas do `wyd-sim`, mas não transporta bytes, não abre socket
e não escreve SQL.

Fronteiras preservadas:

- `wyd-sim` calcula dano, acerto, drop, economia, movimento, regeneração e XP.
- `wyd-core` decide **quando** aplicar a fórmula e **qual** estado muda.
- `wyd-db` persiste o estado; `wyd-core` depende de porta, não de `sqlx`.
- `wyd-server` compõe o processo e o canal; o core não conhece HTTP.

## 2. O que existe (`V`, 2026-12-14)

Comandos na raiz:

```bash
find crates/wyd-core/src -name '*.rs' -exec wc -l {} +
find crates/wyd-core/tests -type f
```

| Fato | Medição |
|---|---|
| arquivos em `src/` | 41 arquivos `.rs` (medido em 2026-12-15) |
| maior módulo | `dominio/habilidade/mod.rs`, com 209 linhas |
| módulos acima de 300 linhas | nenhum |
| módulos de uma linha | nenhum (os quatro marcadores foram resolvidos na `C0`) |
| dependência de produção | `wyd-sim` |
| testes | `tests/unidade.rs` com `classes`, `combate`, `portas`, `skills_quests` e `tick`; 40 testes verdes (20 lib, 20 unidade em 6 arquivos) (medido em 2026-12-15) |

### 2.1 Cobertura funcional visível

| Área | Módulo | Estado de partida |
|---|---|---|
| tick e ordem de sistemas | `tick` | implementado e testado; orquestração fica para `C3` |
| entidades e componentes | `modelo/{id,atributos,posicao,mundo}` + `entities` (compatibilidade) | tipos de valor sem regra |
| cena e espaço | `dominio/cena` + `scene` (compatibilidade) | regra pura de limites |
| combate | `dominio/combate` + `combat` (compatibilidade) | regra separada; fórmula vem do `wyd-sim` |
| classes e linhagens | `dominio/personagem` + `classes` (compatibilidade) | classe, linhagem e progressão separadas |
| skills | `dominio/habilidade` + `skills` (compatibilidade) | classe separada de habilidade |
| quests | `dominio/missao` + `quests` (compatibilidade) | estado da missão |
| IA | `dominio/ia` + `ai` (compatibilidade) | percepção e decisão separadas |
| eventos | `porta/eventos` + `adaptador/memoria/barramento` | porta e adaptador em memória (`C0`) |
| persistência | `porta/persistencia` + `adaptador/memoria/repositorio` | porta e adaptador em memória (`C0`) |
| observabilidade | removido | métrica é do `wyd-server` (`C0`) |
| validação | removido | erro tipado na borda; sem marcador (`C0`) |

Os quatro marcadores foram resolvidos em 2026-12-15 (`C0`): as portas têm adaptador em memória e
teste em `tests/unidade/portas.rs`; `observability` e `validation` saíram do core. A matriz regra →
módulo → teste → fonte está em `wyd-docs/docs/sistemas/wyd-core/arquitetura/componentes.md`.

### 2.2 Pontos de integração (`V`, 2026-12-14)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `core` → `sim` | `crates/wyd-core/Cargo.toml` declara `wyd-sim` como dependência única; `src/combat/mod.rs:11-12` reexporta `damage_chain`, `attack_power`, `DamageInput` e `Bps` | ligado; `combat` não tem cópia da fórmula |
| `core` → banco, rede ou ambiente | nenhum `sqlx`, `tokio`, `std::net` ou `std::env` em `src/` | sem IO, como a §3 exige |
| `server` → `core` | `crates/wyd-server/Cargo.toml` declara `wyd-core`; `crates/wyd-server/src/bootstrap/composicao.rs` usa `wyd_core::tick::Simulacao` | **ligado** na `R4` (decisão A de 2026-12-14) |
| consumidor de teste | `tests/unidade/{classes,combate,portas,skills_quests,tick}.rs` importam `wyd_core::…` | prova a API pública, não o processo |

O crate é consumido pelo `wyd-server` em `bootstrap/composicao` desde a `R4`; a prova de ponta a ponta
do mundo ainda é teste de unidade e a cobertura de `C5` depende do catálogo e do fio.

## 3. Regras de organização (`P`)

| Regra | Forma no `wyd-core` |
|---|---|
| uma responsabilidade por arquivo | classe não calcula dano; skill não move personagem; cena não persiste |
| dependência aponta para dentro | `dominio` não importa `aplicacao`, porta concreta, `sqlx` ou `tokio` |
| fórmula tem um dono | dano, acerto, drop, economia, movimento, regen e XP vêm do `wyd-sim` |
| estado explícito | entidade e componente são tipos; não usar `HashMap<String, Value>` como mundo |
| sistema pequeno | cada sistema do tick tem função e arquivo próprios |
| teto de 300 linhas | módulo maior vira pasta por operação, sem novo `match` |
| nomes em português | `Personagem`, `Cena`, `Habilidade`, `Missao`, `SistemaDeCombate` |
| erro na borda | ação inválida retorna erro de domínio; não derruba o tick |
| determinismo | tick, IA e sorteio recebem semente/relógio; teste repete a mesma ordem |

### 3.1 Teto de arquivo e exceção declarada

Não há exceção ao teto de 300 linhas nesta proposta: o maior módulo de hoje tem 235 linhas, abaixo do teto,
e a árvore-alvo não cria arquivo que justifique exceção. O alvo de leitura é **150 linhas** (`Q18` = A):
passar de 150 não reprova arquivo; reprova só o teto de 300, pela guarda da fase `C6`.

## 4. Árvore-alvo (`P`)

```text
crates/wyd-core/src/
├── lib.rs                     reexports e versão do mundo
├── erro.rs                    erro de domínio e de sistema
├── modelo/                    tipos de valor, sem regra
│   ├── id.rs
│   ├── atributos.rs
│   ├── posicao.rs
│   └── tempo.rs
├── dominio/                   regra pura por assunto
│   ├── personagem/
│   │   ├── classe.rs
│   │   ├── linhagem.rs
│   │   └── progressao.rs
│   ├── combate/
│   │   ├── ataque.rs
│   │   ├── defesa.rs
│   │   └── morte.rs
│   ├── habilidade/
│   │   ├── custo.rs
│   │   ├── alvo.rs
│   │   └── efeito.rs
│   ├── missao/
│   │   ├── estado.rs
│   │   └── recompensa.rs
│   ├── cena/
│   │   ├── colisao.rs
│   │   └── area.rs
│   └── ia/
│       ├── percepcao.rs
│       └── decisao.rs
├── aplicacao/                 orquestração por caso
│   ├── tick.rs
│   ├── executar_ataque.rs
│   ├── usar_habilidade.rs
│   ├── atualizar_missao.rs
│   └── mover_personagem.rs
├── porta/                     contratos para o servidor
│   ├── persistencia.rs
│   ├── eventos.rs
│   └── relogio.rs
├── adaptador/
│   └── memoria/               mundo em memória para teste e simulação
│       ├── repositorio.rs
│       └── barramento.rs
└── sistema/                   sistemas do tick, um por arquivo
    ├── entrada.rs
    ├── movimento.rs
    ├── combate.rs
    ├── habilidade.rs
    ├── ia.rs
    └── saida.rs
```

O `adaptador/memoria` não é produção de rede. Ele existe para teste e para o simulador; a
persistência real é adaptador do `wyd-db` no `wyd-server`.

| Camada | Responsabilidade | Limite |
|---|---|---|
| `modelo` | id, atributo, posição e tempo | não contém regra de classe ou combate |
| `dominio` | regra de classe, skill, missão, cena, IA e combate | não importa porta, adaptador, `tokio` ou `sqlx` |
| `aplicacao` | ordem do tick e casos de ataque, skill, missão e movimento | não abre socket nem SQL |
| `porta` | persistência, eventos e relógio | não expõe driver de banco |
| `adaptador/memoria` | mundo em memória para teste | não vira produção de rede |
| `sistema` | execução de um passo do tick | não contém regra duplicada |

### 4.1 Mapa de migração (`P`)

Uma linha por módulo de hoje. “Origem” é o que existe (`V`, §2); “destino” é arquivo da árvore de §4.

| Origem (hoje) | Destino | O que muda |
|---|---|---|
| `lib.rs` | `lib.rs` | reexports; não vira ponto de regra |
| `tick/mod.rs` | `aplicacao/tick.rs` + `sistema/*.rs` | orquestração e um sistema por arquivo |
| `entities/mod.rs` | `modelo/{id,atributos,posicao}.rs` | tipos de valor sem regra |
| `scene/mod.rs` | `dominio/cena/{colisao,area}.rs` | regra pura de espaço |
| `combat/mod.rs` | `dominio/combate/{ataque,defesa,morte}.rs` + `aplicacao/executar_ataque.rs` | regra separada do caso de uso |
| `classes/mod.rs` | `dominio/personagem/{classe,linhagem,progressao}.rs` | uma regra por arquivo |
| `skills/mod.rs` | `dominio/habilidade/{custo,alvo,efeito}.rs` + `aplicacao/usar_habilidade.rs` | custo, alvo e efeito separados |
| `quests/mod.rs` | `dominio/missao/{estado,recompensa}.rs` + `aplicacao/atualizar_missao.rs` | estado e recompensa separados |
| `ai/mod.rs` | `dominio/ia/{percepcao,decisao}.rs` | percepção separada da decisão |
| `events/mod.rs` | `porta/eventos.rs` + `adaptador/memoria/barramento.rs` | vira porta com barramento em memória (decisão de 2026-12-14) |
| `persistence/mod.rs` | `porta/persistencia.rs` + `adaptador/memoria/repositorio.rs` | porta e adaptador de teste (decisão de 2026-12-14) |
| `observability/mod.rs` | nenhum destino próprio; métrica é do `wyd-server` | sai do core (decisão de 2026-12-14); não nasce métrica aqui |
| `validation/mod.rs` | `erro.rs` + validação na borda de cada regra | sai do core (decisão de 2026-12-14); erro tipado na borda |

**Aplicado na `C2` (2026-12-15):** `modelo/` e `dominio/{personagem,combate,habilidade,missao,cena,ia}` existem; os caminhos `entities`, `scene`, `combat`, `classes`, `skills`, `quests` e `ai` são compatibilidade por `pub use`. `tick`, `aplicacao/` e `sistema/` permanecem como estão até `C3`; a colisão de tiles continua `H`.

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `C0` verdade — **feito (2026-12-15)** | aplicar a decisão dos quatro marcadores (2026-12-14, `A`); listar classes, linhagens, skills, quests e sistemas cobertos; marcar cada regra com fonte do manual ou `H` | matriz regra → módulo → teste → fonte em `componentes.md`; nenhum módulo de uma linha |
| `C1` testes primeiro — **feito (2026-12-15)** | cobrir ordem do tick, alvo/alcance Chebyshev, limites da cena, custo e rejeições de skill, estado de quest, morte/durabilidade/IA e cenário repetível com semente zero; colisão de tiles segue `H` (depende do catálogo de mapas no `wyd-db`) | `cargo test -p wyd-core` verde (38 testes: 18 lib, 20 unidade em 6 arquivos); nenhum `sleep` |
| `C2` modelo e domínio — **feito (2026-12-15)** | extrair modelo e regras por assunto; remover cálculo duplicado do sim; separar classe de skill | `cargo test -p wyd-core` verde (40 testes: 20 lib, 20 unidade em 6 arquivos); `dominio/` sem porta, adaptador, Tokio ou SQL; 41 `.rs` em `src/`, maior com 209 linhas |
| `C3` aplicação e sistemas | mover a orquestração do tick para `aplicacao/tick.rs`; um sistema por arquivo; erro não interrompe o lote | teste de tick com ordem e resultado estáveis |
| `C4` portas | criar portas de persistência, eventos e relógio; adaptador em memória para teste | servidor injeta adaptador sem o core conhecer SQL |
| `C5` cobertura do loop | completar só os G do loop da `0.1.0`, na ordem do fio: login → cena → combate → quest. Guilda, guerra, party, baú, loja, teleporte, clima, affects, montaria, fadas, eventos, craft e gema saem deste plano e vão para o roadmap da versão da família (`0.3.0`–`0.6.0`) | cada G do loop tem regra, teste e página de origem |
| `C6` guarda e documentação | teste de importação; guarda de 300 linhas que reprova por nome o módulo acima do teto; atualizar plano de testes, métricas e páginas de sistema | `cargo doc --no-deps` e `cargo test -p wyd-core` verdes; nenhum módulo acima de 300 |

`C5` é um mapa de cobertura, não uma autorização para implementar todos os G no mesmo PR. A ordem é
a do fio (decisão do dono de 2026-12-14, opção B), e a fatia depende do servidor e do banco. Os treze
sistemas fora do loop ficam no roadmap da versão da família, não nesta fase.

### 5.1 Documentação que acompanha o código

A mudança de código e a página dona saem no mesmo PR. Documento desatualizado reprova a entrega; a
fase só fecha com o dono do número refletindo o crate.

| Documento | O que registra | Quando atualizar |
|---|---|---|
| [`métricas`](metricas.md) | módulos, linhas e testes medidos | toda fase que mover ou dividir arquivo |
| [`plano de testes`](plano-de-testes.md) | níveis, alvos e piso de cobertura | toda fase que criar alvo, teste ou meta |
| [`componentes`](../../../../wyd-docs/docs/sistemas/wyd-core/arquitetura/componentes.md) | fronteira e mapa de módulos | toda fase que mudar camada ou nome público |
| [`catálogo funcional`](../specs/catalogo-funcional.md) | G01–G17 e regra de jogo coberta | toda fatia de `C5` entregue |
| [`lacunas`](../../lacunas.md) | decisão datada, dono e estado | toda decisão nova ou GAP aberto |

## 6. Testes e cobertura

| Nível | Onde | O que prova |
|---|---|---|
| unidade | `#[cfg(test)]` no domínio | classe, linhagem, custo, alvo, colisão, estado de missão |
| integração | `tests/sistema/` | tick com entrada, movimento, combate, skill e saída na ordem |
| cenário | `tests/cenario/` | mesma semente e mesma entrada produzem o mesmo estado |
| contrato | `tests/contrato/` | API pública para o servidor e o simulador |
| regressão | fixture do manual | número/regra confirmada não muda sem página nova |
| e2e (não se aplica) | — | o crate não abre socket; a prova ponta a ponta é o e2e do `wyd-server` |

Não duplicar teste do `wyd-sim`: o core testa a **decisão** e a **ordem**, não recalcula a curva.

Metas de cobertura: **85% de linha** e **80% de ramo** no `wyd-core`, com `cargo llvm-cov -p
wyd-core`; **100% dos sistemas do tick** com teste de ordem e de erro; **100% dos G entregues**
com caso feliz e caso de recusa. Teste de regra sem fonte do manual não entra na meta. O piso aplicado no CI, o recorte e o que fica
fora da conta estão em [`medicao-de-cobertura-dos-oito.md`](../../../medicao-de-cobertura-dos-oito.md)
§2 e §3.

## 7. Variáveis de ambiente e contratos

**Variáveis de ambiente:** nenhuma. O `wyd-core` é biblioteca de domínio e recebe mundo,
configuração, relógio e semente por argumento; não lê `.env` nem `std::env`. O `wyd-server` é o
dono das variáveis de processo e documenta cada uma no `.env.example`. Isso impede que uma regra
de jogo mude por ambiente de máquina.

- Nenhuma constante de balanceamento dentro do core; parâmetro vem do catálogo do banco ou do sim.
- A porta de persistência não expõe `sqlx`; o adaptador concreto fica no servidor/banco.
- IDs e estados usam tipos fortes; não usar string mágica para classe, camada ou quest.

## 8. Riscos e decisões abertas (`H`/`P`)

| Risco/decisão | Efeito | Mitigação |
|---|---|---|
| implementar G01–G17 de uma vez | regra sem teste e conflito de escopo | `C5` por fatia, com página e aceite |
| duplicar fórmula do sim | dois números para o mesmo dano | importar do `wyd-sim`; guarda de dependência |
| tick com ordem implícita | resultado muda entre execuções | ordem explícita e teste de cenário |
| estado global | teste vaza entre casos | mundo injetado e semente explícita |
| `HashMap` como entidade | regra sem tipo e erro tardio | modelo tipado e validação na borda |

Decisões do dono: as 17 perguntas foram respondidas em 2026-12-14 — o registro está em
[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1. A decisão dos quatro marcadores foi tomada pelo dono em 2026-12-14 e está na §8.1.

### 8.1 Decisão registrada — os quatro módulos de uma linha

- **Pergunta:** o que fazer com `events`, `persistence`, `observability` e `validation`, que têm 1
  linha cada? A §4.1 propõe destino; o dono decidiu em 2026-12-14 pela opção A, registrada abaixo e
  aplicada na `C0`.
- **Opções:**

| Opção | O que muda | Custo e risco |
|---|---|---|
| A — seguir o mapa da §4.1 | `events` e `persistence` viram porta com adaptador em memória; `observability` e `validation` saem e viram erro na borda | cria contrato para quem ainda não consome; quatro arquivos passam a ter teste |
| B — remover os quatro agora | some a promessa; a porta nasce no primeiro consumidor, na fase `C4` | menos código hoje; a `C4` fica maior e o adaptador de memória chega depois |
| C — manter os quatro como estão | nada muda hoje | o plano continua prometendo capacidade inexistente e a `C0` não fecha o item “nenhum módulo vazio” |

- **Recomendada: B. Escolhida: A (2026-12-14).** Efeito: `events` e `persistence` viram porta com
  adaptador em memória; `observability` e `validation` saem, e a validação vira erro na borda. A `C0`
  fecha o item “nenhum módulo vazio”. Custo aceito: dois contratos e um adaptador antes do consumidor
  do servidor; a `C4` já os encontra prontos.

## 9. Alinhamento com o jogo

| Domínio | Regra que o core precisa respeitar | Fonte |
|---|---|---|
| classes e linhagens | 4 classes, 12 linhagens, skills 9ª–12ª | `classes.md` |
| progressão | Mortal, God, Arch, Subcelestial, God2, Nightmare | `progressao.md` |
| skills | 24 skills, maestria, custo, fama e nível | `classes.md`, `skills.md` |
| quests | story line, Kefra, Pista de Runas, Arch | manual de sistemas/quests |
| economia | ouro, safira, fama, imposto e trade | `economia.md` |
| itens | item de catálogo × instância, pilha, refino | `itens.md` |
| mundo | 52 regiões, NPCs, teleportes, dungeons | manual de sistemas/mundo |
| combate e IA | dano, alvo, morte, comportamento de mob | manual e `wyd-sim` |

O core não lê arquivo de jogo em runtime. Catálogo e configuração vêm do banco; o manual é
referência de planejamento. **Não há raças jogáveis**: a identidade vem da classe e da linhagem,
conforme `classes.md`; raça não é campo de personagem.

**Herança dos três pilotos:** camadas e fronteira (§3/§4), mapa de migração (§4.1) e citação de GAP
por seção e item (`Q13` = A) são exigência deste plano. A auditoria de organização de `wyd-db`,
`wyd-admin` e `wyd-portal` é referência de leitura, não cópia.

**GAPs do inventário aplicáveis (`GAP_INVENTORY`, lido em 2026-12-14):** o `GAP_INVENTORY` cobre DB/admin/portal, não este crate. Valem
como dívida transversal: `wyd-portal`, “Próximos passos medidos” item 3 (cobertura de 85% e testes
de integração pendentes); `wyd-admin`, “Gaps / pendências” 5; `wyd-portal`, “Gaps / pendências” 5;
e `wyd-db`, “Gaps / pendências” 10 (teto de 300 linhas). O débito próprio de fórmula duplicada
(`LCORE-05`) foi fechado; a prioridade de G01–G17 continua decisão do dono e não é GAP do
inventário.

## 10. Definição de pronto e o que não entra

Pronto quando: não há módulo vazio sem decisão, regra pura está no domínio, tick é orquestração,
portas isolam persistência, fórmulas vêm do sim e cada G entregue tem teste e fonte.

Não entra: rede, SQL, login, protocolo, launcher, portal, balanceamento novo ou implementação em
massa de G01–G17.
