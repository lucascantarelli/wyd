# Plano do `wyd-core`: camadas, testes e regras de mundo

> Pergunta: "como o `wyd-core` separa entidades, regras de classe/skill/quest/combate, orquestração do tick e portas de persistência sem duplicar a fórmula do `wyd-sim` nem esconder regra em `mod.rs` gigante?"
> Público: desenvolvimento, arquitetura e QA do `wyd-core`
> Dono: equipe do `wyd-core`
> Base: [plano de testes](plano-de-testes.md); [métricas](metricas.md); [manual de domínio](../../../wyd/README.md); [classes](../../../wyd/classes.md); [progressão](../../../wyd/progressao.md); [economia](../../../wyd/economia.md); [itens](../../../wyd/itens.md); [reorganização do `wyd-sim`](../../../wyd-sim/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-protocol`](../../../wyd-protocol/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-server`](../../../wyd-server/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-16

**Estado:** aceito (2026-12-15). As fases `C0`–`C4` e `C6` foram aplicadas entre 2026-12-15 e 2026-12-16; o plano de camadas está concluído e o contrato C4 de sessão/personagem (`CoreRepository`/`UnitOfWork` da §3.2 de `wyd-core-0.1.0.md`) foi implementado em 2026-12-16. A `C6` entregou `tests/qualidade/guardas.rs` (6 testes) com importação entre camadas/domínio, termos proibidos (drivers, I/O e SQL), dependência de produção restrita a `wyd-sim` no `Cargo.toml` e teto de 300 por nome de módulo; o contrato C4 entregou `modelo/sessao.rs`, `porta/core_repository.rs`, `aplicacao/sessao.rs` e `tests/unidade/sessao.rs` (15 testes com repositório falso); `tests/unidade.rs` tem 7 assuntos e 8 arquivos. Os números medidos ficam em [`métricas`](metricas.md) e o histórico por fase na tabela da §5. `C5` segue bloqueada pelo fio/captura (`LPRT-03`) e pelo catálogo/curadoria do `wyd-db`; não há próximo item desbloqueado no `wyd-core`.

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

## 2. O que existe (`V`, 2026-12-16)

Comandos na raiz:

```bash
find crates/wyd-core/src -name '*.rs' -exec wc -l {} +
find crates/wyd-core/tests -type f
```

| Fato | Medição |
|---|---|
| arquivos em `src/` | 56 arquivos `.rs` (medido em 2026-12-16; `C3` acrescentou `aplicacao/` e `sistema/`, separou `modelo/sorteio.rs`, `C4` acrescentou `porta/relogio.rs` e `adaptador/memoria/relogio.rs`, e o contrato C4 acrescentou `modelo/sessao.rs`, `porta/core_repository.rs` e `aplicacao/sessao.rs`) |
| maior módulo | `dominio/habilidade/mod.rs`, com 208 linhas |
| módulos acima de 300 linhas | nenhum |
| módulos de uma linha | nenhum (os quatro marcadores foram resolvidos na `C0`) |
| dependência de produção | `wyd-sim` (verificada pela guarda `C6` no `Cargo.toml`) |
| testes | `tests/unidade.rs` com `classes`, `combate`, `guardas`, `portas`, `sessao`, `skills_quests` e `tick`; 68 testes verdes (20 lib, 48 unidade em 8 arquivos, 2096 linhas; `tick.rs` tem 12, `portas.rs` 4, `guardas.rs` 6 e `sessao.rs` 15) (medido em 2026-12-17) |

### 2.1 Cobertura funcional visível

| Área | Módulo | Estado de partida |
|---|---|---|
| tick e ordem de sistemas | `tick` (fachada), `aplicacao/tick`, `sistema/*` | orquestração e seis sistemas por arquivo desde a `C3`; `entrada` consome o sorteio e lê o relógio (`C4`), `movimento` aplica deslocamento/limite e `saida` publica o evento `tick` sem gravar persistência (`C4`/`LCORE-02`); `combate`, `habilidade` e `ia` são passos explícitos sem regra de jogo nesta fatia (`C5`), sem inventar dado |
| entidades e componentes | `modelo/{id,atributos,posicao,mundo}` + `entities` (compatibilidade) | tipos de valor sem regra |
| cena e espaço | `dominio/cena` + `scene` (compatibilidade) | regra pura de limites |
| combate | `dominio/combate` + `combat` (compatibilidade) | regra separada; fórmula vem do `wyd-sim` |
| classes e linhagens | `dominio/personagem` + `classes` (compatibilidade) | classe, linhagem e progressão separadas |
| skills | `dominio/habilidade` + `skills` (compatibilidade) | classe separada de habilidade |
| quests | `dominio/missao` + `quests` (compatibilidade) | estado da missão |
| IA | `dominio/ia` + `ai` (compatibilidade) | percepção e decisão separadas |
| eventos | `porta/eventos` + `adaptador/memoria/barramento` | porta e adaptador em memória (`C0`); publicados no tick por `saida` (`C4`) |
| persistência | `porta/persistencia` + `adaptador/memoria/repositorio` | porta de entidades (`salvar`) e adaptador em memória (`novo`/`carregar`) (`C0`); injetada em `Simulacao` e gravada no checkpoint explícito `Simulacao::checkpoint` no release (`C4`/`LCORE-02`), sem gravação por tick |
| contrato C4 de sessão/personagem | `modelo/sessao`, `porta/core_repository`, `aplicacao/sessao` | `CoreRepository` (`load_session`, `load_character`, `commit`), `UnitOfWork` (`OpenSession`, `OpenSessionWithHandoff`, `SelectCharacter`, `ReleaseSession`, `SaveCharacterPosition`), snapshots, recibo, `StoreError`/`HandoffAlreadyConsumed` e casos de uso (inclui `abrir_sessao_com_troca`); 15 testes com repositório falso em `tests/unidade/sessao.rs` (2026-12-17); o adaptador PostgreSQL foi entregue no `wyd-db` em 2026-12-16 (`adaptador/postgres/core_repository/`), com handoff atômico em 2026-12-17 |
| relógio | `porta/relogio` + `adaptador/memoria/relogio` | porta e adaptador determinístico em memória (`C4`); ligado à `entrada` do tick |
| guardas de camada e teto | `tests/qualidade/guardas.rs` | varredura real de `src/`/`Cargo.toml` e árvore/manifesto sintéticos (300/301, imports, SQL e dependência proibida) desde a `C6` |
| observabilidade | removido | métrica é do `wyd-server` (`C0`) |
| validação | removido | erro tipado na borda; sem marcador (`C0`) |

Os quatro marcadores foram resolvidos em 2026-12-15 (`C0`): as portas têm adaptador em memória e
teste em `tests/unidade/portas.rs`; `observability` e `validation` saíram do core. A matriz regra →
módulo → teste → fonte está em `wyd-docs/docs/sistemas/wyd-core/arquitetura/componentes.md`.

### 2.2 Pontos de integração (`V`, 2026-12-16)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `core` → `sim` | `crates/wyd-core/Cargo.toml` declara `wyd-sim` como dependência única; `src/dominio/combate/mod.rs` reexporta `damage_chain`, `attack_power`, `DamageInput` e `Bps` (fachada `combat`) | ligado; `combat` não tem cópia da fórmula |
| `core` → banco, rede ou ambiente | a guarda `C6` reprova drivers, SQL, stdout e I/O em `src/` e dependência fora de `wyd-sim` no `Cargo.toml`; portas injetadas por `Simulacao::com_portas` (`C4`) | sem IO de sistema, como a §3 exige |
| `core` → portas (`C4`) | `Simulacao::com_portas` recebe `PortaDeEventos`, `PortaDePersistencia` e `Relogio`; `Simulacao::nova` usa `BarramentoEmMemoria`, `RepositorioEmMemoria` e `RelogioEmMemoria`; eventos/relógio ficam no tick e a persistência em `Simulacao::checkpoint` (`LCORE-02`); `CoreRepository`/`UnitOfWork` vivem em `porta/core_repository.rs` e `modelo/sessao.rs`, usados por `aplicacao/sessao.rs` | ligado; testes com dublês em `tests/unidade/tick.rs` e `tests/unidade/sessao.rs` |
| `server` → `core` | `crates/wyd-server/Cargo.toml` declara `wyd-core`; `crates/wyd-server/src/bootstrap/composicao.rs` usa `wyd_core::tick::Simulacao` | **ligado** na `R4` (decisão A de 2026-12-14) |
| consumidor de teste | `tests/unidade/{classes,combate,portas,sessao,skills_quests,tick}.rs` importam `wyd_core::…`; `guardas.rs` lê `src/` e `Cargo.toml` | prova a API pública, não o processo |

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

Não há exceção ao teto de 300 linhas nesta proposta: o maior módulo de hoje tem 208 linhas, abaixo do teto,
e a árvore-alvo não cria arquivo que justifique exceção. O alvo de leitura é **150 linhas** (`Q18` = A):
passar de 150 não reprova arquivo; reprova só o teto de 300, pela guarda da fase `C6` implementada em `tests/qualidade/guardas.rs`.

## 4. Árvore-alvo (`P`)

```text
crates/wyd-core/src/
├── lib.rs                     reexports e versão do mundo
├── erro.rs                    erro de domínio e de sistema
├── modelo/                    tipos de valor, sem regra
│   ├── id.rs
│   ├── atributos.rs
│   ├── posicao.rs
│   ├── mundo.rs
│   ├── sessao.rs
│   └── sorteio.rs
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
│   ├── mod.rs
│   ├── tick.rs
│   ├── sessao.rs
│   ├── executar_ataque.rs
│   ├── usar_habilidade.rs
│   ├── atualizar_missao.rs
│   └── mover_personagem.rs
├── porta/                     contratos para o servidor
│   ├── persistencia.rs
│   ├── core_repository.rs
│   ├── eventos.rs
│   └── relogio.rs
├── adaptador/
│   └── memoria/               mundo em memória para teste e simulação
│       ├── repositorio.rs
│       ├── barramento.rs
│       └── relogio.rs
└── sistema/                   sistemas do tick, um por arquivo
    ├── mod.rs                 protocolo, ordem fixa e despacho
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

**Aplicado:** `modelo/` e `dominio/{personagem,combate,habilidade,missao,cena,ia}` existem desde a `C2`; os caminhos `entities`, `scene`, `combat`, `classes`, `skills`, `quests` e `ai` são compatibilidade por `pub use`. A `C3` criou `aplicacao/tick.rs` e `sistema/*`; a `C4` criou `porta/relogio.rs`, `adaptador/memoria/relogio.rs` e a injeção em `Simulacao::com_portas`; a `C6` criou `tests/qualidade/guardas.rs`. O detalhe de cada fase (arquivos e linhas) está na §5 e os números atuais em [`métricas`](metricas.md); a colisão de tiles continua `H`.

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `C0` verdade — **feito (2026-12-15)** | aplicar a decisão dos quatro marcadores (2026-12-14, `A`); listar classes, linhagens, skills, quests e sistemas cobertos; marcar cada regra com fonte do manual ou `H` | matriz regra → módulo → teste → fonte em `componentes.md`; nenhum módulo de uma linha |
| `C1` testes primeiro — **feito (2026-12-15)** | cobrir ordem do tick, alvo/alcance Chebyshev, limites da cena, custo e rejeições de skill, estado de quest, morte/durabilidade/IA e cenário repetível com semente zero; colisão de tiles segue `H` (depende do catálogo de mapas no `wyd-db`) | `cargo test -p wyd-core` verde (38 testes: 18 lib, 20 unidade em 6 arquivos); nenhum `sleep` |
| `C2` modelo e domínio — **feito (2026-12-15)** | extrair modelo e regras por assunto; remover cálculo duplicado do sim; separar classe de skill | `cargo test -p wyd-core` verde (40 testes: 20 lib, 20 unidade em 6 arquivos); `dominio/` sem porta, adaptador, Tokio ou SQL; 41 `.rs` em `src/`, maior com 209 linhas |
| `C3` aplicação e sistemas — **feito (2026-12-16)** | mover a orquestração do tick para `aplicacao/tick.rs`; um sistema por arquivo; erro não interrompe o lote | `aplicacao/tick.rs` (102 linhas), `sistema/mod.rs` (136) e seis sistemas por arquivo (107 linhas), `modelo/sorteio.rs` (41), `tick/mod.rs` (7, fachada); 51 `.rs` em `src/` (1740 linhas; maior `dominio/habilidade/mod.rs`, 208); 42 testes verdes (20 lib, 22 unidade em 6 arquivos, `tests/unidade/tick.rs` 8); dois testes novos provam ordem/resultado estáveis (`ORDEM_DOS_SISTEMAS`, sorteio e posição) e que `DeslocamentoInvalido` em uma entidade não interrompe o lote nem os sistemas seguintes; `cargo test -p wyd-core` verde |
| `C4` portas — **feito (2026-12-16)** | criar portas de persistência, eventos e relógio; adaptador em memória para teste; ligar eventos e relógio ao tick e a persistência ao checkpoint explícito do release (`LCORE-02`) | `porta/relogio.rs` (11), `adaptador/memoria/relogio.rs` (47), `FalhaDePersistencia` em `porta/persistencia.rs` e `PortaDePersistencia` restrita a `salvar` (`RepositorioEmMemoria::carregar` é leitura do adaptador de teste); `Simulacao::com_portas` injeta as três portas e `Simulacao::nova` preserva a API com adaptadores em memória; `entrada` lê o relógio, `saida` publica o evento `tick` sem gravar persistência e `Simulacao::checkpoint` grava entidades em ordem determinística no release, devolvendo todas as falhas em ordem sem parar as seguintes; `SaveCharacterPosition` na UoW e `salvar_posicao_personagem` no core; testes com dublês, sem relógio real; `cargo test -p wyd-core` e `clippy -D warnings` verdes |
| `C5` cobertura do loop | completar os G do loop da `0.1.0`, na ordem do fio: login → cena → combate → quest. Revisão de 2026-12-27: o dono moveu `G-01`–`G-17` para o loop da `0.1.0`, em frentes ordenadas (`GAP_INVENTORY.md` §Revisão de 2026-12-27; `wyd-server/lacunas.md` §45); o roadmap `0.3.0`–`0.6.0` fica como referência de captura/golden | cada G do loop tem regra, teste e página de origem |
| `C6` guarda e documentação — **feito (2026-12-16)** | `tests/qualidade/guardas.rs` (6 testes) com importação entre camadas/domínio, termos proibidos (drivers, I/O e SQL), dependência de produção restrita a `wyd-sim` no `Cargo.toml` e teto de 300 que reprova por nome o módulo; árvore/manifesto sintéticos provam 300/301, camadas bloqueadas, SQL e dependência extra; plano de testes, métricas, `componentes.md`, `index.md`, `GAP_INVENTORY` e fila atualizados | `tests/qualidade/guardas.rs` com 6 testes e `tests/unidade.rs` com 6 assuntos/7 arquivos (números em [`métricas`](metricas.md)); na conclusão da C6 (antes do contrato C4): 53 `.rs` em `src/` (1939 linhas, maior 208, nenhum acima de 300); `cargo test -p wyd-core`, `cargo doc --no-deps -p wyd-core`, `cargo fmt --all --check`, `clippy -D warnings`, `cargo check -p wyd-server --lib` e `make doc-build` verdes |

`C5` continua um mapa de cobertura, não uma autorização para implementar todos os G no mesmo PR. A
decisão do dono de 2026-12-27 devolveu `G-01`–`G-17` ao loop da `0.1.0`, em frentes ordenadas
(`GAP_INVENTORY.md` §Revisão de 2026-12-27; `wyd-server/lacunas.md` §45); a ordem de 2026-12-14
(opção B) fica como histórico. Os bloqueios de payload/captura e do catálogo/curadoria do `wyd-db`
continuam: onde a captura 7662 não existir, a regra é portada do OpenWYD e marcada `H`. A `C6` foi
concluída em 2026-12-16 e fecha o plano de camadas; a fila executável do loop segue no `wyd-server`
(§45) e nos crates donos de cada frente. A fila externa segue sem item de camadas desbloqueado: `U5` da UI está bloqueado por Windows/MSVC/WebView2; `N3`/`N4`/`N5` do `wyd-net` e `P3`/`P4`/`P5` do `wyd-protocol` foram concluídos em 2026-12-17; `B4`/`B5`/`B6` do `wyd-bots` foram aplicados em 2026-12-16; `B2`–`B4` do `wyd-db` foram entregues e `B5` não tem pendência executável no repositório; a captura A1 e o catálogo/curadoria seguem dependentes de operador/ambiente e do `wyd-db`. Na `C4`, a
porta `PortaDePersistencia` de entidades (`C0`) fica injetada em `Simulacao` e a gravação ocorre no
checkpoint explícito do release (`LCORE-02`), não no tick.

**Contrato C4 de sessão/personagem — feito (2026-12-16).** O contrato pendente da §3.2 de
`wyd-core-0.1.0.md` foi implementado: `modelo/sessao.rs` (173 linhas; IDs fortes em `modelo/id.rs`,
`ReleaseReason`, `SessionSnapshot`, `CharacterSnapshot`, `CommitReceipt`, `Operacao`, `UnitOfWork`),
`porta/core_repository.rs` (84 linhas; `CoreRepository::{load_session, load_character, commit}`,
`StoreError` e `InvariantViolation`) e `aplicacao/sessao.rs` (210 linhas; `abrir_sessao`,
`selecionar_personagem`, `salvar_posicao_personagem`, `liberar_sessao`), com `tests/unidade/sessao.rs` (15 testes de dublê:
ausência `None`, ordem e atomicidade da UoW, recusa de pré-condição sem `commit`, validação e gravação de
posição, idempotência da liberação, `CommitUncertain` com nova leitura de sessão/personagem sem reenvio e erros tipados). A
porta de entidades e o checkpoint explícito de `LCORE-02` seguem preservados; o adaptador PostgreSQL do
contrato C4 foi entregue no `wyd-db` em 2026-12-16 (`adaptador/postgres/core_repository/`, 13 cenários
PostgreSQL no alvo `sistema`), sem SQL no core e sem alteração de DDL. `C5` continua bloqueada e não há próximo item
desbloqueado no `wyd-core`.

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
| unidade | `#[cfg(test)]` no domínio e `tests/unidade/` | classe, linhagem, custo, alvo, colisão, missão, tick/portas e guardas `C6` (importação, termos, dependência e teto) |
| integração, cenário, contrato | (n/a) | o crate é puro; quem compõe dois módulos é o `wyd-server` (ver [`plano de testes`](plano-de-testes.md)) |
| regressão | `tests/unidade/tick.rs` | resumo fixo do tick não muda sem página nova |
| e2e (não se aplica) | — | o crate não abre socket; a prova ponta a ponta é o e2e do `wyd-server` |

**Medido em 2026-12-17 (`V`):** 68 testes verdes (20 inline em `src/`, 48 no alvo `unidade` em 8 arquivos, 2096 linhas; `tests/unidade/tick.rs` com 12, incluindo múltiplas falhas de checkpoint em ordem; `tests/unidade/sessao.rs` com 15 testes do contrato C4); o painel e os comandos estão em [`métricas`](metricas.md) e o detalhe por fase na §5. A guarda `C6` prova em árvore/manifesto sintéticos 300/301, camadas bloqueadas, SQL e dependência extra. A API `wyd_core::tick::Simulacao` e o resumo de regressão (`tick=3;sorteio=142435135655313518;...`) seguem preservados.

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
| tick com ordem implícita | resultado muda entre execuções | `ORDEM_DOS_SISTEMAS` explícita, `ordem_do_ultimo_tick` e teste de ordem/resultado (`C3`) |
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
