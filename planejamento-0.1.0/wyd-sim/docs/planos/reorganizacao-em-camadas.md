# Plano do `wyd-sim`: camadas, testes e contratos

> Pergunta: "como o `wyd-sim` separa modelo, fórmulas, casos de uso e adaptadores de cenário sem duplicar regra, sem perder paridade numérica e com testes que provam cada fórmula?"
> Público: desenvolvimento, arquitetura e QA do `wyd-sim`
> Dono: equipe do `wyd-sim`
> Base: [`plano de testes`](plano-de-testes.md); [`métricas`](metricas.md); [manual de domínio](../../../wyd/README.md); [classes](../../../wyd/classes.md); [progressão](../../../wyd/progressao.md); [economia](../../../wyd/economia.md); [itens](../../../wyd/itens.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-15

**Estado:** aceito (2026-12-15). As fases `S0`, `S1` e `S2` foram aplicadas em 2026-12-15: `economy` e `movement` saíram do crate até `S3`, `fixtures` virou apoio de teste em `tests/comum/`, os testes de contrato cobrem fronteiras, zero, saturação/overflow, arredondamento, erros e versão/hash fixos, e o modelo/domínio puro foi extraído com acerto separado de dano e `scenario` sem cálculo; `S3`–`S5` seguem pendentes. O piso de 90% no CI não foi alterado nesta fila (CI intacto).

**Início do planejamento (2026-12-14).** As 17 perguntas de aceite foram respondidas
([`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.2). O plano foi aceito em
2026-12-15 e a fase `S0` foi executada no mesmo dia.

A marcação foi por sistema (opção A da §9.1 do checklist): a linha deste sistema está marcada como aceita desde 2026-12-15.

| Decisão | Como fica neste plano |
|---|---|
| `Q2` camadas | confirmadas como escritas na §3 e na §4 |
| `Q3` fases | `S0`–`S5` e o critério de saída da §5 valem |
| `Q4` matriz | matriz reduzida: a prova é esta página, com a revisão §2 |
| `Q5` D1 | piso do CI sobe de 85% para **90%** na fase `S1`; não alterado nesta fila (CI intacto) |
| `Q9` ramo | piso de 85% lido do `lcov.info`, em passo novo |
| `Q10` `tests/` | fora do denominador da cobertura, como no `wyd-db` |
| `Q11` teto | 300 linhas com guarda; nenhum arquivo acima hoje |
| `Q13` GAP | citação por seção e item, lida em 2026-12-14 |
| `Q17` verificação | aceite documental; a validação de documento é `make doc-build` (Zensical `--strict`) na fase `S0` e no primeiro PR |
| `LSIM-08`–`LSIM-10` fórmulas | decididas em 2026-12-14: `LSIM-08` com parâmetro provisório; `LSIM-09` espera a fonte, que o dono entrega antes da `S3` (opção A da §9.1 do checklist), o que destrava a `S3`; `LSIM-10` na opção B, com o conteúdo entregando o divisor efetivo (`lacunas` §5) |

**Estado do planejamento (`V`, 2026-12-14)**

| Estado | O que |
|---|---|
| Decidido | as 17 perguntas de aceite, as fases `S0`–`S5`, o piso de 90% na `S1`, `LSIM-08`/`LSIM-10` e o destino de `economy`, `movement` e `fixtures` (`A`, 2026-12-14) |
| Em aberto | nenhuma decisão de dono; `LSIM-09` espera a fonte, que o dono entrega antes da `S3` (opção A da §9.1 do checklist), o que destrava a `S3` |
| Depende de | o conteúdo do banco entregar o divisor efetivo (`LSIM-10`) e `wyd-core`/`wyd-bots` como consumidores (§2.2) |

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | árvore-alvo, fases, critérios de saída | esta página |
| `H` | risco e decisão ainda não medida | §8, com o ID quando existir |
| `V` | módulos e testes existentes | comando, caminho e data na §2 |
| sem marca | regra de jogo | documentos do manual citados em `Base:` |

## 1. Escopo e limites

O `wyd-sim` é uma biblioteca pura. Ele responde por fórmulas de dano, acerto, drop, economia,
movimento, regeneração, progressão, aritmética em basis points, versão e hash. Ele **não** abre
socket, não lê `.env`, não acessa PostgreSQL e não decide o estado do mundo.

Fronteiras que esta proposta preserva:

- `wyd-core` consome `wyd-sim`; a fórmula não é copiada para o core.
- O banco guarda catálogo e parâmetros; o crate recebe dados por tipos de entrada, sem SQL.
- Nenhuma constante de balanceamento nasce aqui sem uma página do manual ou um dado do banco.
- `UNVERIFIED` no manual não vira número no código.

## 2. O que existe (`V`, 2026-12-14)

Comando na raiz:

```bash
find crates/wyd-sim/src -name '*.rs' -exec wc -l {} +
find crates/wyd-sim/tests -type f
```

| Fato | Medição |
|---|---|
| módulos em `src/` | 25 arquivos `.rs` (medido em 2026-12-15) |
| maior módulo | `scenario/mod.rs`, com 162 linhas |
| módulos acima de 300 linhas | nenhum |
| módulos de uma linha | nenhum (`economy`, `movement` e `fixtures` saíram na `S0`) |
| testes | `tests/contrato.rs`, `tests/propriedade.rs`, auxiliares em `tests/comum/` e fixtures JSON de acurácia, dano e drop; 42 testes verdes (22 lib, 19 contrato, 1 propriedade) (medido em 2026-12-15) |
| dependências de produção | nenhuma dependência externa |
| dependência de teste | `serde_json` |

O crate separa `modelo/` (tipos de valor), `dominio/` (regra pura por família) e
`aplicacao/resolver_ataque` (composição de acerto e dano); `scenario` orquestra e gera relatório,
sem recalcular fórmula, e ainda reúne entrada, execução e relatório até a `S4`. Os módulos
históricos (`damage`, `accuracy`, `drop`, `regen`, `xp`, `arithmetic`) são compatibilidade por
`pub use`. `economy` e `movement` saíram em 2026-12-15 (`S0`) e voltam na `S3` com fonte;
`fixtures` não é mais produção.

### 2.1 Cobertura funcional visível

| Área | Módulo | Estado de partida |
|---|---|---|
| dano e mitigação | `dominio/dano` (`damage` compatibilidade) | fórmula com teste de contrato |
| acerto, esquiva e crítico | `dominio/acerto` (`accuracy` compatibilidade) | contrato com fixture |
| drop e raridade | `dominio/drop` (`drop` compatibilidade) | contrato com fixture |
| economia e arredondamento | removido (`S0`) | fora do crate até `S3` (`LSIM-08`/`LSIM-09`) |
| movimento e distância | removido (`S0`) | fora do crate até `S3` (`LSIM-09`) |
| regeneração | `dominio/regeneracao` (`regen` compatibilidade) | fórmula com teste |
| experiência e progressão | `dominio/progressao` (`xp` compatibilidade) | fórmula com teste |
| aritmética basis points | `dominio/aritmetica`, `modelo/atributos` (`arithmetic` compatibilidade) | base das demais fórmulas |
| versão e hash | `version`, `hash` | versão do conjunto e FNV-1a |
| cenário e paridade | `scenario` + `aplicacao/resolver_ataque` | orquestra sem calcular; composição em `aplicacao` |

### 2.2 Pontos de integração (`V`, 2026-12-14)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `core` → `sim` | `crates/wyd-core/src/combat/mod.rs:11-12` reexporta `damage_chain`, `attack_power`, `DamageInput` e `Bps` | ligado; o core não tem cópia da fórmula |
| `bots` → `sim` | `crates/wyd-bots/src/reporting/mod.rs` importa `wyd_sim::hash::fnv1a` | ligado; só o hash do relatório |
| `sim` → qualquer crate | `crates/wyd-sim/Cargo.toml` sem dependência de produção; `serde_json` só em teste | crate puro |
| vetores | `tests/fixtures/sim/{accuracy,damage,drop}.json`, lidos por `tests/comum/mod.rs` e usados em `tests/contrato/fixtures.rs` | três famílias com vetor dourado |

O sim é folha: nenhum crate o consome fora do core e do hash do relatório de bots. A paridade de
`regen` e `xp` é provada por teste de contrato, sem fixture JSON, como mostra `tests/contrato/formulas.rs`.

**Divergência resolvida em 2026-12-15.** O comentário de `tests/contrato/fixtures.rs` passa a dizer que
`economy` e `movement` ficam fora do crate até a `S3` (`LSIM-08`/`LSIM-09`; decisão A da §8.1). O
`lacunas.md` §2 e §6 seguem registrando `LSIM-08` decidida com parâmetro provisório e `LSIM-09`
esperando a fonte, que o dono entrega antes da `S3` (opção A da §9.1 do checklist).

## 3. Regras de organização (`P`)

| Regra | Forma no `wyd-sim` |
|---|---|
| uma responsabilidade por arquivo | uma família de fórmulas por módulo; cenário não calcula regra |
| dependência aponta para dentro | `modelo` e `dominio` não importam `scenario` nem fixtures |
| sem IO | nenhum `std::fs`, `reqwest`, `sqlx` ou `tokio` em `src/` |
| paridade explícita | cada fórmula declara unidade, arredondamento, faixa e versão do dado |
| sem número mágico | parâmetros vêm de tipo de entrada ou de constante nomeada e documentada |
| teto de 300 linhas | módulo que passar disso vira pasta por operação, não ganha `match` maior |
| nomes em português | `calcular_dano`, `chance_acerto`, `aplicar_arredondamento`; tipos de dados podem manter nomes consagrados (`BasisPoints`) |
| erro na borda | entrada inválida retorna erro tipado; não há `panic!` por dado de jogador |
| determinismo | a mesma entrada e a mesma semente produzem a mesma saída; o hash de cenário é estável |

### 3.1 Teto de arquivo e exceção declarada

Não há exceção ao teto de 300 linhas nesta proposta: o maior módulo tem 162 linhas, abaixo do teto,
e a árvore-alvo divide por fórmula, não por tamanho. O alvo de leitura é **150 linhas** (`Q18` = A):
passar de 150 não reprova arquivo; reprova só o teto de 300, pela guarda da fase `S5`.

## 4. Árvore-alvo (`P`)

```text
crates/wyd-sim/src/
├── lib.rs                 reexports públicos
├── erro.rs                erro de entrada e de faixa
├── modelo/                tipos de valor, sem fórmula
│   ├── atributos.rs
│   ├── dano.rs
│   ├── item.rs
│   ├── nivel.rs
│   ├── rodada.rs
│   └── dinheiro.rs
├── dominio/               regra pura, uma família por arquivo
│   ├── aritmetica.rs
│   ├── dano.rs
│   ├── acerto.rs
│   ├── drop.rs
│   ├── economia.rs
│   ├── movimento.rs
│   ├── regeneracao.rs
│   └── progressao.rs
├── aplicacao/             composição de fórmulas em um caso
│   ├── resolver_ataque.rs
│   ├── resolver_drop.rs
│   └── calcular_progressao.rs
├── cenario/               entrada, execução e relatório de paridade
│   ├── entrada.rs
│   ├── execucao.rs
│   ├── relatorio.rs
│   └── fixture.rs
└── versao.rs              versão do conjunto de fórmulas e hash
```

`cenario` não entra em `dominio`: ele é adaptador de teste e de ferramenta, não regra de jogo.
`fixtures` deixa de ser produção; o módulo fica em `tests/comum/` ou em `src/cenario/fixture.rs`
quando for leitura de fixture, nunca cálculo.

A decisão de 2026-12-14 tira `economy` e `movement` do crate até a `S3`; as duas linhas da árvore
voltam quando a fonte fechar, e `fixtures` fica em `tests/comum/`.

| Camada | Responsabilidade | Limite |
|---|---|---|
| `modelo` | tipos de valor e unidades | não calcula nem lê fixture |
| `dominio` | fórmula pura e faixa | não abre arquivo, socket ou banco |
| `aplicacao` | ordem e composição das fórmulas | não formata relatório nem lê JSON |
| `cenario` | entrada, execução e relatório de paridade | não contém fórmula de jogo |
| `lib.rs` | reexports e versão | não é ponto de regra |

### 4.1 Mapa de migração (`P`)

Uma linha por módulo de hoje. “Origem” é o que existe (`V`, §2); “destino” é arquivo da árvore de §4.

| Origem (hoje) | Destino | O que muda |
|---|---|---|
| `lib.rs` | `lib.rs` | reexports |
| `damage/mod.rs` | `dominio/dano.rs` + `modelo/dano.rs` | fórmula pura e tipo separados |
| `accuracy/mod.rs` | `dominio/acerto.rs` + `modelo/atributos.rs` | idem |
| `drop/mod.rs` | `dominio/drop.rs` + `modelo/item.rs` | idem |
| `economy/mod.rs` (1 linha) | removido; volta como `dominio/economia.rs` + `modelo/dinheiro.rs` na `S3` | sai em 2026-12-14; a regra espera `LSIM-08`/`LSIM-09` |
| `movement/mod.rs` (1 linha) | removido; volta como `dominio/movimento.rs` na `S3` | sai em 2026-12-14; a expressão espera a fonte (`LSIM-09`) |
| `regen/mod.rs` | `dominio/regeneracao.rs` | regra pura |
| `xp/mod.rs` | `dominio/progressao.rs` + `modelo/nivel.rs` | idem |
| `arithmetic/mod.rs` | `dominio/aritmetica.rs` | base das demais fórmulas |
| `scenario/mod.rs` (181) | `cenario/{entrada,execucao,relatorio,fixture}.rs` | orquestra e compara; não calcula |
| `fixtures/mod.rs` (1 linha) | `tests/comum/` (decisão de 2026-12-14) | fixture é teste, não produção |
| `hash.rs` + `version/mod.rs` | `versao.rs` | versão e hash no mesmo dono |

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `S0` verdade e contrato — **feito (2026-12-15)** | medir módulos; listar fórmulas e parâmetros; aplicar a decisão dos módulos vazios (2026-12-14); escrever a tabela de entradas/saídas de cada fórmula | tabela de entradas/saídas em `componentes.md`; nenhum módulo de uma linha |
| `S1` testes primeiro — **feito (2026-12-15)** | transformar fixtures em vetores de contrato; adicionar casos de zero, saturação/overflow, arredondamento, divisor zero e curvas inválidas; fixar `FORMULA_VERSION = 1`, `CONTENT_VERSION = 7` e o hash do cenário de referência. As entradas são inteiros sem sinal; o limite inferior testado é zero | `cargo test -p wyd-sim` verde (41 testes: 21 lib, 19 contrato, 1 propriedade); cada fórmula tem caso feliz e caso de recusa onde há erro; piso de 90% no CI não alterado (CI intacto) |
| `S2` modelo e domínio — **feito (2026-12-15)** | extrair `modelo/` e mover as fórmulas para `dominio/`; remover cálculo de `scenario`; separar `accuracy` de `damage` | `modelo/`, `dominio/` e `aplicacao/resolver_ataque` criados; `scenario` só chama `resolver_ataque`; `cargo test -p wyd-sim` verde (42 testes: 22 lib, 19 contrato, 1 propriedade); 25 `.rs` em `src/`, maior com 162 linhas; sem IO em `src/` |
| `S3` aplicação | criar casos de uso para ataque, drop e progressão que chamam as fórmulas na ordem documentada | testes de cenário provam a composição, não só a fórmula isolada |
| `S4` cenário e paridade | separar entrada, execução e relatório; adicionar hash determinístico e teste de repetição | mesma fixture produz o mesmo relatório e o mesmo hash |
| `S5` guarda e documentação | teste de importação para proibir IO; guarda de 300 linhas que reprova por nome o módulo acima do teto; atualizar métricas, plano de testes e páginas donas das fórmulas | `cargo doc --no-deps` e `cargo test -p wyd-sim` verdes; nenhum módulo acima de 300; documentação cita a mesma versão |

Nenhuma fase altera balanceamento. Ajustar número é outra entrega, com página do sistema e dado
do banco.

### 5.1 Documentação que acompanha o código

A mudança de código e a página dona saem no mesmo PR. Documento desatualizado reprova a entrega; a
fase só fecha com o dono do número refletindo o crate.

| Documento | O que registra | Quando atualizar |
|---|---|---|
| [`métricas`](metricas.md) | módulos, linhas e testes medidos | toda fase que mover ou dividir arquivo |
| [`plano de testes`](plano-de-testes.md) | níveis, alvos e piso de cobertura | toda fase que criar alvo, teste ou meta |
| [`componentes`](../../../../wyd-docs/docs/sistemas/wyd-sim/arquitetura/componentes.md) | fronteira e mapa de módulos | toda fase que mudar camada ou nome público |
| [`requisitos`](../specs/requisitos.md) | RF/RNF das fórmulas | toda fórmula ou unidade nova |
| [`lacunas`](../../lacunas.md) | `LSIM-08`–`LSIM-10` e versão do conjunto | toda decisão fechada ou versão nova |

## 6. Testes e cobertura

| Nível | Onde | O que prova |
|---|---|---|
| unidade | `#[cfg(test)]` no módulo de fórmula | faixa, zero, negativo, overflow e arredondamento |
| contrato | `tests/contrato/` | vetores dourados por fórmula e versão do dado |
| integração | `tests/aplicacao/` | ataque, drop e progressão chamando as fórmulas na ordem documentada |
| propriedade | `tests/propriedade.rs` | invariantes (dano não negativo, chance em 0..=100, soma de pesos) |
| cenário | `tests/cenario/` | ordem das fórmulas, agregação e hash determinístico |
| regressão | fixture versionada | mudar fórmula exige nova versão e novo vetor |
| e2e (não se aplica) | — | crate puro; a prova ponta a ponta é do `wyd-server` e do `wyd-bots` |

Metas de cobertura: **90% de linha** e **85% de ramo** no `wyd-sim`, medidas com
`cargo llvm-cov -p wyd-sim`; **100% das funções públicas** com caso de sucesso e de erro; **100%
dos vetores de contrato** verdes. Cobertura de linha não substitui vetor de paridade. O piso aplicado no CI, o recorte e o que fica
fora da conta estão em [`medicao-de-cobertura-dos-oito.md`](../../../medicao-de-cobertura-dos-oito.md)
§2 e §3. Decidido em 2026-12-14 (`Q5` = A): o piso do CI do sim sobe para 90% na fase `S1`, para
casar com a meta. Não usar
`sleep`, estado global ou número aleatório sem semente injetada.

## 7. Variáveis de ambiente e contratos

**Variáveis de ambiente:** nenhuma. O `wyd-sim` é biblioteca pura e não lê `.env`, arquivo ou
ambiente de processo. Semente, versão do conjunto e parâmetros entram por argumento tipado; isso
evita que o mesmo cálculo mude por máquina e mantém o crate testável sem bootstrap.

- Duas moedas: `gold` (dentro do jogo) e `cash` (comprado com dinheiro real) são inteiros na menor
  unidade. O `wyd-sim` calcula só `gold`; `cash` é crédito do `wyd-portal` e fica fora deste crate
  (decisão do dono de 2026-12-14).
- A API pública continua sem tipos de driver, socket ou banco.
- Entradas inválidas devem devolver erro; não usar `f64` sem regra de arredondamento declarada.
- O `wyd-core` e o `wyd-bots` são consumidores; mudança de assinatura exige atualização dos dois
  no mesmo PR e teste de contrato.

## 8. Riscos e decisões abertas (`H`/`P`)

| Risco/decisão | Efeito | Mitigação |
|---|---|---|
| mover fórmula e “ajustar” número na mesma entrega | paridade some sem prova | fase `S2` é movimento puro; ajuste exige página e versão |
| `f64` em economia | centavo perdido por arredondamento | definir unidade inteira e política de arredondamento na `S0` |
| fixture sem origem | teste prova o teste, não o jogo | cada fixture aponta fonte, data e versão |
| `scenario` continuar calculando | duas cópias da regra | `scenario` só orquestra e compara |
| cobertura de linha virar meta | teste sem valor | meta por fórmula e por vetor de paridade |

Decisões para o dono: respondidas em 2026-12-14 — o registro está em
[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1. A decisão dos módulos vazios foi tomada pelo dono em 2026-12-14 e está na §8.1; `LSIM-09` continua
bloqueada pela fonte, que o dono entrega antes da `S3` (opção A da §9.1 do checklist), como registra o
`lacunas.md` §6.

### 8.1 Decisão registrada — `economy`, `movement` e `fixtures`

- **Pergunta:** `economy/mod.rs`, `movement/mod.rs` e `fixtures/mod.rs` têm 1 linha cada. O que fazer
  com os três antes da fase `S0`? O dono decidiu em 2026-12-14 pela opção A, registrada abaixo e
  aplicada na `S0`.
- **Opções:**

| Opção | O que muda | Custo e risco |
|---|---|---|
| A — remover `economy` e `movement`, mover `fixtures` para `tests/comum/` | o crate só expõe fórmula com fonte e teste; `economy` e `movement` voltam na `S3`, com fonte e página | menos promessa vazia hoje; duas famílias ficam fora até a fonte fechar |
| B — implementar `economy` e `movement` com parâmetro provisório | as duas famílias existem já | contraria `LSIM-09` (esperar a fonte) e cria número sem prova; a `S1` teria vetor provisório |
| C — manter os três como estão até a `S0` | nada muda hoje | a `S0` começa com três pastas vazias e o plano promete capacidade inexistente |

- **Recomendada: A. Escolhida: A (2026-12-14).** Efeito: `economy` e `movement` saem do crate e
  voltam na `S3` com fonte; `fixtures` vai para `tests/comum/`. Custo aceito: a árvore da §4 perde
  duas folhas até a `S3`, e o teto de cobertura não conta família que não existe.
- **Aplicada em 2026-12-15 (`S0`):** `src/economy/`, `src/movement/` e `src/fixtures/` foram removidos;
  os auxiliares de leitura de fixture ficam em `tests/comum/mod.rs`.

## 9. Alinhamento com o jogo

O plano usa o manual como contrato de domínio, não como arquivo de runtime:

- classes e linhagens: `classes.md`;
- progressão, níveis e camadas: `progressao.md`;
- economia, impostos e moedas: `economia.md`;
- itens, grades, refino e pilha: `itens.md`;
- dano, drop, acerto e regeneração: documentos de sistemas e pesquisa citados no manual.

Nenhuma taxa de servidor privado vira regra. Onde o manual diz `UNVERIFIED`, o crate retorna
“não calculado” ou exige parâmetro explícito; não inventa curva. O crate **não** modela raça
(não há raça jogável), quest, mapa, NPC ou mob: ele recebe atributos e parâmetros desses sistemas.
Classe, skill, item, economia e progressão entram apenas como números de entrada.

**Herança dos três pilotos:** camadas e fronteira (§3/§4), mapa de migração (§4.1) e citação de GAP
por seção e item (`Q13` = A) são exigência deste plano. A auditoria de organização de `wyd-db`,
`wyd-admin` e `wyd-portal` é referência de leitura, não cópia.

**GAPs do inventário aplicáveis (`GAP_INVENTORY`, lido em 2026-12-14):** o `GAP_INVENTORY` cobre DB/admin/portal, não este crate. Os
débitos transversais que valem aqui são: `wyd-portal`, “Próximos passos medidos” item 3 (cobertura
de 85% e testes de integração pendentes); `wyd-admin`, “Gaps / pendências” 5; `wyd-portal`, “Gaps /
pendências” 5; e `wyd-db`, “Gaps / pendências” 10 (teto de 300 linhas). O plano adota essas guardas
e a meta de cobertura da §6; GAP próprio de fórmula continua no `lacunas.md` do `wyd-sim`
(`LSIM-08`–`LSIM-10`), não no inventário. O dono decidiu em 2026-12-14:
`LSIM-08` com parâmetro provisório; `LSIM-09` espera a fonte antes de implementar, e a fonte é a
opção A da §9.1 do checklist: o dono a entrega antes da `S3`, o que destrava a `S3`; `LSIM-10` na
opção B, com o conteúdo entregando o divisor efetivo e o `sim` só o aplicando. O histórico das perguntas está no `lacunas.md` §2, §5 e §6.

## 10. Definição de pronto e o que não entra

Pronto quando: fórmulas estão em `dominio/`, cenário só orquestra, todas as entradas têm erro
tipado, vetores de contrato passam, não há IO no crate e a documentação dona cita a versão.

Não entra: balanceamento novo, leitura de banco, cálculo de estado de mundo, rede, persistência
ou qualquer código de `wyd-core`.
