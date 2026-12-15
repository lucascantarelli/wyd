# Plano do `wyd-net`: camadas, testes e contratos de transporte

> Pergunta: "como o `wyd-net` separa política de sessão, caso de uso de conexão e adaptador Tokio, sem deixar arquivos vazios, sem duplicar protocolo e com testes reais de transporte?"
> Público: desenvolvimento, arquitetura e QA do `wyd-net`
> Dono: equipe do `wyd-net`
> Base: [reorganização do `wyd-protocol`](../../../wyd-protocol/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-server`](../../../wyd-server/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-15

**Estado:** aceito (2026-12-15). As fases `N0`, `N1` e `N2` foram aplicadas em 2026-12-15: `reconnect` e `routing` removidos, limites e erros públicos registrados, a suíte de integração cobre concorrência, timeout, desligamento, fila, taxa e quadro inválido e o domínio puro de sessão, taxa e pressão foi extraído sem Tokio; `N3`–`N5` seguem pendentes.

**Início do planejamento (2026-12-14).** As 17 perguntas de aceite foram respondidas
([`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.2). O plano foi aceito em
2026-12-15 e a fase `N0` foi executada no mesmo dia.

A marcação foi por sistema (opção A da §9.1 do checklist): a linha deste sistema está marcada como aceita desde 2026-12-15.

| Decisão | Como fica neste plano |
|---|---|
| `Q2` camadas | confirmadas como escritas na §3 e na §4 |
| `Q3` fases | `N0`–`N5` e o critério de saída da §5 valem |
| `Q4` matriz | matriz reduzida: a prova é esta página, com a revisão §2 |
| `Q9` ramo | piso de 80% lido do `lcov.info`, em passo novo |
| `Q10` `tests/` | fora do denominador da cobertura, como no `wyd-db` |
| `Q11` teto | 300 linhas com guarda; nenhum arquivo acima hoje |
| `Q13` GAP | citação por seção e item, lida em 2026-12-14 |
| `Q17` verificação | aceite documental; a validação de documento é `make doc-build` (Zensical `--strict`) na fase `N0` e no primeiro PR |
| `LNET-01` limite | decidido em 2026-12-14 (reposto): esperar a medição antes da `N3`; sem valor provisório. A medição é a opção A da §9.1 do checklist: janela com o server no Compose e os bots em loopback, dono `wyd-bots` + `wyd-ops`; destrava a `N3` com valor medido |

**Estado do planejamento (`V`, 2026-12-14)**

| Estado | O que |
|---|---|
| Decidido | as 17 perguntas de aceite, as fases `N0`–`N5`, o teto de 300 linhas, `LNET-01` = esperar a medição antes da `N3`, sem valor provisório, e a remoção de `reconnect`/`routing` (2026-12-14) |
| Em aberto | nenhuma decisão de dono; a remoção de `reconnect`/`routing` está na §8.1 |
| Depende de | a janela de carga do dono, decidida na opção A da §9.1 do checklist, para medir `LNET-01`; `wyd-server` para consumir o transporte (§2.2) |

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | árvore-alvo, fases, critérios de saída | esta página |
| `H` | risco de concorrência e limite ainda não medido | §8, com o ID da lacuna |
| `V` | módulos, tamanhos e testes existentes | comando, caminho e data na §2 |
| sem marca | contrato de rede e de protocolo | páginas citadas em `Base:` |

## 1. Escopo e limites

O `wyd-net` é a camada de transporte e sessão. Ele aceita conexão, aplica limite, valida quadro
básico, mantém uma sessão única por identidade e entrega bytes ao `wyd-protocol` ou ao chamador.
Ele não autentica jogador, não executa regra de mundo e não escreve no banco.

Fronteiras preservadas:

- `wyd-protocol` define bytes; `wyd-net` transporta e enquadra.
- `wyd-server` decide login, canal e sessão de jogo; o net oferece o transporte.
- Nenhum SQL, token ou regra de item entra aqui.
- Backpressure e rate limit são política do net; não são “melhoria opcional”.

## 2. O que existe (`V`, 2026-12-14)

Comandos na raiz:

```bash
find crates/wyd-net/src -name '*.rs' -exec wc -l {} +
find crates/wyd-net/tests -type f
```

| Fato | Medição |
|---|---|
| arquivos em `src/` | 19 arquivos `.rs` (medido em 2026-12-15) |
| maior módulo | `dominio/sessao.rs`, com 223 linhas |
| módulos acima de 300 linhas | nenhum |
| módulos de uma linha | nenhum (`reconnect` e `routing` saíram na `N0`) |
| dependência de produção | `tokio` com net, io-util, sync, rt, rt-multi-thread, time e macros, fora de `dominio/` e `modelo/` |
| testes | `tests/integracao.rs` (12 testes) e `tests/carga.rs` (1); 36 testes verdes no crate, 23 inline (medido em 2026-12-15) |

### 2.1 O que cada módulo já cobre

| Área | Módulo | Estado de partida |
|---|---|---|
| aceitar conexão e ler/escrever | `transport` | implementado |
| sessão única e identidade | `dominio/sessao` + `session` (compatibilidade) | política pura em `dominio`; wrapper async delega sem socket |
| validar quadro | `validacao/quadro` + `modelo/limite` + `validation` (compatibilidade) | harness local e limite puro |
| bridge com protocolo | `protocol_bridge` | implementado |
| backpressure | `dominio/pressao` + `backpressure` (compatibilidade) | política pura |
| limite de taxa | `dominio/taxa` + `rate_limit` (compatibilidade) | política pura |
| observabilidade | `observability` | implementado |
| sonda | `probe` | implementado |
| identidade e limite | `modelo/identidade`, `modelo/limite` | tipos de valor sem IO |

Os dois marcadores foram removidos em 2026-12-15 (`N0`, decisão B da §8.1): `reconnect` volta com
a política de reconexão na `N4`; `routing` pertence ao `wyd-server`. A matriz de limites por conexão,
a concorrência medida e a lista de erros públicos estão em
`wyd-docs/docs/sistemas/wyd-net/arquitetura/componentes.md`.

### 2.2 Pontos de integração (`V`, 2026-12-14)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `net` → `protocol` | `src/protocol_bridge/mod.rs` fixa `BUILD_ALVO = 7662` e **não** importa `wyd-protocol` | a ponte é só verificação de build; byte de fio fica no protocolo |
| `server` → `net` | `crates/wyd-server/src/adaptador/entrada/http/saude.rs` reexporta `wyd_net::probe::{sondar, status_ok}`; `crates/wyd-server/Cargo.toml` declara `wyd-net` | único uso medido no servidor |
| `server` → socket de login | `crates/wyd-server/src/adaptador/entrada/cpsock/servidor.rs` abre `std::net::TcpListener`; `crates/wyd-server/src/adaptador/entrada/cpsock/leitura.rs` lê o quadro | o login **não** usa o transporte do net |
| `net` → Tokio e `std` | `src/transport/mod.rs:11` usa `tokio::net`; `src/probe.rs:9` usa `std::net` | IO confinado nesses dois módulos |

**O que a doc dizia e o código não mostra.** A §7 chama o `wyd-server` de principal consumidor do
crate. Hoje o único uso é a sonda de `health`; o listener do login é `std::net` dentro do servidor. A
§4.1 e a fase `N4` movem esse listener para o adaptador; até lá, a fronteira vale como alvo, não como
fato.

## 3. Regras de organização (`P`)

| Regra | Forma no `wyd-net` |
|---|---|
| uma responsabilidade por arquivo | sessão não abre socket; transporte não decide identidade |
| dependência aponta para dentro | `dominio` não importa `tokio`; `aplicacao` não importa adaptador concreto |
| porta antes do driver | transporte, relógio e métricas são traits; Tokio é adaptador |
| sessão única é invariante | a decisão de sessão pertence ao domínio, com teste de concorrência |
| limite explícito | tamanho, taxa, fila e prazo têm constante nomeada e teste de fronteira |
| sem `sleep` em teste | usar relógio controlado ou canal de sincronização |
| erro por camada | erro de IO não vaza como erro de protocolo; cada camada traduz |
| teto de 300 linhas | `session/mod.rs` é o primeiro candidato a pasta por estado |
| nomes em português | `Sessao`, `Transporte`, `PoliticaDeTaxa`, `FilaDeSaida` |

### 3.1 Teto de arquivo e exceção declarada

Não há exceção ao teto de 300 linhas nesta proposta: o maior módulo tem 223 linhas, abaixo do teto,
e a divisão de `sessao` é por estado, não por conveniência. O alvo de leitura é **150 linhas**
(`Q18` = A): passar de 150 não reprova arquivo; reprova só o teto de 300, pela guarda da fase `N5`.

## 4. Árvore-alvo (`P`)

```text
crates/wyd-net/src/
├── lib.rs                     reexports públicos
├── erro.rs                    erro de rede, com origem por camada
├── modelo/                    tipos de valor sem IO
│   ├── identidade.rs
│   ├── limite.rs
│   └── endereco.rs
├── dominio/                   política pura
│   ├── sessao.rs
│   ├── taxa.rs
│   └── pressao.rs
├── porta/                     contratos
│   ├── transporte.rs
│   ├── relogio.rs
│   └── metricas.rs
├── aplicacao/                 coordenação
│   ├── aceitar_conexao.rs
│   ├── manter_sessao.rs
│   └── drenar_saida.rs
├── adaptador/
│   ├── tokio/                 TCP, tarefas e timeout
│   │   ├── servidor.rs
│   │   ├── cliente.rs
│   │   └── relogio.rs
│   ├── protocolo/             ponte de quadro, sem depender do crate
│   │   └── quadro.rs
│   └── observabilidade/       contadores e log
│       └── metricas.rs
└── validacao/                 limites de quadro e de conexão
    └── quadro.rs
```

A ponte `adaptador/protocolo` troca bytes de quadro e **não** importa o crate `wyd-protocol`: o
contrato de bytes é do protocolo, e o net não interpreta payload. O checksum também é do protocolo;
o net recusa quadro grande, curto ou lento.

| Camada | Responsabilidade | Limite |
|---|---|---|
| `modelo` | identidade, endereço e limite | não abre socket |
| `dominio` | sessão única, taxa e pressão | não importa Tokio nem relógio do sistema |
| `porta` | transporte, relógio e métricas | não conhece TCP nem driver |
| `aplicacao` | aceitar, manter e drenar | não abre listener diretamente |
| `adaptador/tokio` | TCP, tasks e timeout | não decide identidade |
| `validacao` | limite de quadro e conexão | não interpreta payload de jogo |

### 4.1 Mapa de migração (`P`)

Uma linha por módulo de hoje. “Origem” é o que existe (`V`, §2); “destino” é arquivo da árvore de §4.

| Origem (hoje) | Destino | O que muda |
|---|---|---|
| `lib.rs` | `lib.rs` | reexports públicos |
| `session/mod.rs` | `dominio/sessao.rs` + `aplicacao/manter_sessao.rs` | política pura e caso de uso |
| `transport/mod.rs` | `porta/transporte.rs` + `adaptador/tokio/{servidor,cliente}.rs` | porta antes do driver |
| `validation/mod.rs` | `modelo/limite.rs` + `validacao/quadro.rs` | limite tipado e validação de quadro |
| `backpressure/mod.rs` | `dominio/pressao.rs` + `aplicacao/drenar_saida.rs` | fila e política separadas |
| `rate_limit/mod.rs` | `dominio/taxa.rs` | política pura |
| `protocol_bridge/mod.rs` | `adaptador/protocolo/quadro.rs` | ponte é adaptador, não domínio |
| `observability/mod.rs` | `adaptador/observabilidade/metricas.rs` | métrica concreta |
| `probe.rs` | `adaptador/tokio/servidor.rs` | sonda é entrada de transporte |
| `reconnect/mod.rs` | removido (decisão de 2026-12-14) | reconexão volta com a sessão de jogo, na `N4` |
| `routing/mod.rs` | removido (decisão de 2026-12-14) | rota pertence ao servidor |
| `error/mod.rs` | `erro.rs` | um erro por camada |

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `N0` verdade — **feito (2026-12-15)** | aplicar a remoção de `reconnect` e `routing` (2026-12-14); medir concorrência e limites atuais; listar erros públicos | nenhum módulo de uma linha; matriz de limite por conexão e erros públicos em `componentes.md` |
| `N1` testes primeiro — **feito (2026-12-15)** | teste de duas conexões com a mesma identidade em `tokio::join!`, fila fechada preservando pendentes, taxa excedida, quadro inválido, timeout tipado com `ler_com_timeout`, desligamento com EOF e escrita/leitura real; 6 testes novos em `tests/integracao.rs` | `cargo test -p wyd-net` verde (34 testes: 21 lib, 12 integração, 1 carga); teste de concorrência sem `sleep` arbitrário |
| `N2` domínio — **feito (2026-12-15)** | extrair `modelo/`, sessão, taxa e pressão pura; remover `tokio` do domínio | `dominio/{sessao,taxa,pressao}` e `modelo/{identidade,limite}` criados; `cargo test -p wyd-net` verde (36 testes: 23 lib, 12 integração, 1 carga); `tokio` fora de `dominio/`/`modelo/`; regra de sessão testada sem socket (2 testes síncronos) |
| `N3` portas e aplicação | criar traits de transporte/relógio/métricas; mover aceitar, manter e drenar para `aplicacao` | adaptador substituível; teste com dublê de transporte |
| `N4` adaptador Tokio | mover TCP, tasks e timeouts para `adaptador/tokio`; manter bridge do protocolo separada | integração real em loopback verde; nenhum `tokio` fora do adaptador |
| `N5` guarda e documentação | teste de importação; guarda de 300 linhas que reprova por nome o módulo acima do teto; atualizar métricas e plano de testes; registrar limites | `cargo test -p wyd-net` e `cargo test -p wyd-server` verdes; nenhum módulo acima de 300 |

### 5.1 Documentação que acompanha o código

A mudança de código e a página dona saem no mesmo PR. Documento desatualizado reprova a entrega; a
fase só fecha com o dono do número refletindo o crate.

| Documento | O que registra | Quando atualizar |
|---|---|---|
| [`métricas`](../../../wyd-ops/docs/planos/metricas.md) e o §6 deste plano | módulos, linhas e testes medidos; níveis, alvos e piso de cobertura | toda fase que mover, dividir ou criar teste |
| [`componentes`](../../../../wyd-docs/docs/sistemas/wyd-net/arquitetura/componentes.md) | fronteira e mapa de módulos | toda fase que mudar camada ou nome público |
| [`requisitos`](../specs/requisitos.md) | RF/RNF do transporte e da sessão | toda mudança de contrato público |
| [`lacunas`](../../lacunas.md) | `LNET-01` e decisões do dono | toda decisão fechada ou medição nova |

## 6. Testes e cobertura

| Nível | Onde | O que prova |
|---|---|---|
| unidade | `#[cfg(test)]` no domínio | sessão única, taxa e fila cheia sem socket |
| contrato | `tests/integracao/` | transporte aceita, lê, escreve e fecha com erro tipado |
| integração | `tests/integracao/` | transporte real em loopback mantém a sessão e a fila |
| concorrência | `tests/integracao/` | duas conexões com a mesma identidade não coexistem |
| carga | `tests/carga.rs` | limite de conexões e fila não travam o processo |
| negativa | validação | quadro grande, curto e lento são recusados; checksum é do `wyd-protocol` |
| desligamento | integração | drenar a fila e fechar sem perder mensagem aceita |
| e2e (não se aplica) | — | não há processo próprio; a prova real é o e2e de login do `wyd-server` |

Não usar `sleep` para sincronizar. Preferir canal, `Notify` ou relógio de teste.

Metas de cobertura: **85% de linha** e **80% de ramo** no crate; **100% das funções públicas de
política** (sessão, taxa, fila e reconexão) e **100% dos caminhos de erro** do transporte. Medir
com `cargo llvm-cov -p wyd-net`; o teste de carga tem alvo próprio e não substitui cobertura de
regra. O piso aplicado no CI, o recorte e o que fica fora da conta
estão em [`medicao-de-cobertura-dos-oito.md`](../../../medicao-de-cobertura-dos-oito.md) §2 e §3.

## 7. Variáveis de ambiente e contratos

**Variáveis de ambiente:** nenhuma. O `wyd-net` não lê `.env` nem `std::env`; recebe configuração
por struct no bootstrap do chamador. Porta, limite de conexão, fila e prazo são campos tipados, e
não variáveis escondidas no adaptador. O limite é por canal e entra no campo tipado, mas o **valor** espera a medição (`LNET-01`, decisão de
2026-12-14); não existe número provisório no código. O dono das variáveis é o `wyd-server`, que as documenta no
`.env.example` com propósito, formato e uso.

- Nenhuma porta, tamanho de fila ou prazo fica hardcoded no adaptador; valores vêm de configuração.
- O `wyd-server` é o principal consumidor. Mudança de trait pública exige teste de composição.
- Logs não incluem payload de jogador, token ou endereço pessoal; usar identificador de sessão.

## 8. Riscos e decisões abertas (`H`/`P`)

| Risco/decisão | Efeito | Mitigação |
|---|---|---|
| reintroduzir `reconnect`/`routing` sem contrato | capacidade prometida e inexistente | removidos em 2026-12-14 (§8.1); só voltam com consumidor e teste |
| mover sessão para adaptador | regra presa ao Tokio | `N2` antes de `N4` |
| teste de concorrência com `sleep` | falha intermitente | sincronização por canal e prazo |
| fila sem limite | memória cresce com cliente lento | limite de fila e métrica de descarte |
| timeout global | fechar conexão saudável | prazo por operação e teste de borda |

Decisões do dono: as 17 perguntas foram respondidas em 2026-12-14 — o registro está em
[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1. A decisão de `reconnect`/`routing` foi tomada pelo dono em 2026-12-14 e está na §8.1.

### 8.1 Decisão registrada — `reconnect` e `routing`

- **Pergunta:** `reconnect/mod.rs` e `routing/mod.rs` têm 1 linha cada. Eles viram contrato com teste
  ou saem do crate? A fase `N0` pede a decisão; o dono decidiu em 2026-12-14 pela opção B, registrada
  abaixo e aplicada na `N0`.
- **Opções:**

| Opção | O que muda | Custo e risco |
|---|---|---|
| A — contrato para `reconnect`, remover `routing` | reconexão vira política com prazo e orçamento, testada sem socket; rota fica no servidor | cria contrato para um consumidor que ainda não existe; `routing` sai agora |
| B — remover os dois | some a promessa; reconexão nasce quando o servidor tiver sessão de jogo | menos código hoje; política de reconexão chega na `N4`/`R4`, com mais escopo lá |
| C — manter os dois com contrato | as duas capacidades passam a existir e a ser testadas | dois contratos sem consumidor medido; risco de regra que ninguém usa |

- **Recomendada: B. Escolhida: B (2026-12-14).** Efeito: os dois arquivos saem do crate; a reconexão
  volta com a sessão de jogo, na `N4`, e `routing` fica no servidor. Custo aceito: a política de
  reconexão entra mais tarde, com mais escopo lá.
- **Aplicada em 2026-12-15 (`N0`):** `src/reconnect/` e `src/routing/` removidos de `lib.rs` e do crate.

## 9. Alinhamento com o jogo

- `canais-e-cidadania.md` define servidor × canal; o net não escolhe canal, só entrega a sessão
  ao servidor.
- Login, personagem, cena e combate são payloads do protocolo; o net não interpreta regra.
- Mapas, NPCs, mobs e itens não entram no net; apenas tráfego de bytes.
- Sessão única precisa respeitar a identidade de conta/personagem definida pelo servidor.
- Classes, skills, quests, itens, economia e progressão não são interpretados pelo net; mapas,
  NPCs e mobs entram só como identificadores de sessão. Não há raça jogável. As regras ficam no
  `wyd-core`/`wyd-sim`/`wyd-db`.

**Herança dos três pilotos:** camadas e fronteira (§3/§4), mapa de migração (§4.1) e citação de GAP
por seção e item (`Q13` = A) são exigência deste plano. A auditoria de organização de `wyd-db`,
`wyd-admin` e `wyd-portal` é referência de leitura, não cópia.

**GAPs do inventário aplicáveis (`GAP_INVENTORY`, lido em 2026-12-14):** o `GAP_INVENTORY` cobre DB/admin/portal, não este crate. Valem
como dívida transversal: `wyd-portal`, “Próximos passos medidos” item 3 (cobertura de 85% e testes
de integração pendentes); `wyd-admin`, “Gaps / pendências” 5; `wyd-portal`, “Gaps / pendências” 5;
e `wyd-db`, “Gaps / pendências” 10 (teto de 300 linhas). O débito próprio é `LNET-01` (medição de
limites de fio), que não pode ser substituído por número inventado. O dono decidiu em 2026-12-14
(reposto) esperar a medição antes da `N3`, com `wyd-bots` em loopback contra o server no Compose, e na
segunda rodada escolheu a opção A da §9.1 do checklist: a janela de carga é dele, com `wyd-bots` +
`wyd-ops`; não há valor provisório. Destrava a `N3` com valor medido.

## 10. Definição de pronto e o que não entra

Pronto quando: domínio não depende de Tokio, adaptador é substituível, limites têm teste,
sessão única é provada sob concorrência e `reconnect`/`routing` têm decisão explícita.

Não entra: autenticação, banco, regra de combate, mundo, item, chat ou protocolo novo.
