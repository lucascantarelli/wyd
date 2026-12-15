# Plano do `wyd-bots`: camadas, testes e cenários de QA

> Pergunta: "como o `wyd-bots` separa cenário, bot, ambiente, execução e relatório sem acoplar o teste ao processo real, e como os cenários cobrem os sistemas de jogo com resultado determinístico?"
> Público: desenvolvimento, arquitetura e QA do `wyd-bots`
> Dono: equipe do `wyd-bots`
> Base: [manual de domínio](../../../wyd/README.md); [canais e cidadania](../../../wyd/canais-e-cidadania.md); [reorganização do `wyd-server`](../../../wyd-server/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-core`](../../../wyd-core/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-sim`](../../../wyd-sim/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-15

**Estado:** aceito (2026-12-15). As fases `B0`, `B1`, `B2` e `B3` foram aplicadas em 2026-12-15: `environment` virou `porta/ambiente` + `adaptador/ambiente/local`, a matriz de cenários está em `componentes.md`, os testes de contrato/sistema cobrem limites, relatórios fixos, servidor falso, falha isolada e despacho dos três cenários e `modelo/` e `dominio/` foram extraídos puros, sem rede; na `B3` `porta/{ambiente,cliente_jogo,relogio,saida_relatorio}`, `adaptador/cliente/http` e `aplicacao/{executar_cenario,executar_carga,executar_convivencia}` foram criados, `bootstrap/{configuracao,processo}` passou a ler `WYD_BOTS_*` e compor as portas, os módulos antigos (`qa_bot`, `load_bot`, `coexistence_bot`, `scenario_runner`, `config`, `http`) foram removidos e os dublês provam execução isolada e falha de um bot sem derrubar o lote; `B4`–`B6` seguem pendentes.

**Início do planejamento (2026-12-14).** As 17 perguntas de aceite foram respondidas
([`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.2). O plano foi aceito em
2026-12-15 e a fase `B0` foi executada no mesmo dia.

A marcação foi por sistema (opção A da §9.1 do checklist): a linha deste sistema está marcada como aceita desde 2026-12-15.

| Decisão | Como fica neste plano |
|---|---|
| `Q2` camadas | confirmadas como escritas na §3 e na §4 |
| `Q3` fases | `B0`–`B6` e o critério de saída da §5 valem |
| `Q4` matriz | matriz reduzida: a prova é esta página, com a revisão §2 |
| `Q6` D2 | piso do CI desce de 85% para **80%** na fase `B4` |
| `Q9` ramo | piso de 75% lido do `lcov.info`, em passo novo |
| `Q11` teto | 300 linhas com guarda; nenhum arquivo acima hoje |
| `Q13` GAP | citação por seção e item, lida em 2026-12-14 |
| `Q17` verificação | aceite documental; a validação de documento é `make doc-build` (Zensical `--strict`) na fase `B0` e no primeiro PR |

**Estado do planejamento (`V`, 2026-12-14)**

| Estado | O que |
|---|---|
| Decidido | as 17 perguntas de aceite, as fases `B0`–`B6`, o perfil de 100 bots por runner, o job noturno, o login como primeiro cenário e `environment` como porta (`A`, 2026-12-14) |
| Em aberto | nenhuma decisão de dono; `environment` está decidido na §8.1 |
| Depende de | o `wyd-server` no Compose para o cenário real e o EPROD/`LPRT-03` para cenário de fio (§2.2) |

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | árvore-alvo, fases, critérios de saída | esta página |
| `H` | carga, concorrência e cobertura de jogo não medidas | §8, com o ID da lacuna |
| `V` | módulos, tamanhos e testes existentes | comando, caminho e data na §2 |
| sem marca | contrato de cenário e de relatório | páginas citadas em `Base:` |

## 1. Escopo e limites

O `wyd-bots` é a ferramenta de QA: executa cenário, gera carga, simula convivência e produz
relatório. Ele **usa** o servidor; não substitui o servidor nem implementa regra de jogo própria.

Fronteiras preservadas:

- Cenário descreve entrada e expectativa; bot executa ação; relatório compara.
- O bot fala com o servidor real ou com um dublê de contrato, nunca com SQL.
- O resultado é determinístico para a mesma semente e o mesmo ambiente.
- Nenhum relatório carrega token, senha ou dado pessoal.

## 2. O que existe (`V`, 2026-12-14)

Comandos na raiz:

```bash
find crates/wyd-bots/src -name '*.rs' -exec wc -l {} +
find crates/wyd-bots/tests -type f
```

| Fato | Medição |
|---|---|
| arquivos em `src/` | 27 arquivos `.rs` (medido em 2026-12-15) |
| maior módulo | `reporting/mod.rs`, com 163 linhas |
| módulos acima de 300 linhas | nenhum |
| módulos de uma linha | nenhum (`environment` virou porta + adaptador na `B0`) |
| dependência de produção | `wyd-sim` (hash FNV-1a do relatório) |
| testes | `tests/contrato.rs` e `tests/sistema.rs`; 37 testes verdes (19 lib, 7 contrato, 11 sistema) (medido em 2026-12-15) |

### 2.1 O que cada área cobre

| Área | Módulo | Estado |
|---|---|---|
| cenário | `modelo/cenario` + `aplicacao/executar_cenario` | dado puro, despacho e caso de uso separados (`B3`) |
| passo e expectativa | `modelo/{passo,expectativa}` | `Passo`, `PassoQa` e `CENARIO_PROCESSO` sem rede |
| portas | `porta/{ambiente,cliente_jogo,relogio,saida_relatorio}` | contratos de cliente, relógio, saída e composição (`B3`) |
| cliente HTTP | `adaptador/cliente/http` | `ClienteHttp` implementa `PortaDeCliente` com prazo e status (`B3`) |
| aplicação | `aplicacao/{executar_cenario,executar_carga,executar_convivencia}` | QA, carga e convivência recebem portas; falha isolada (`B3`) |
| configuração | `bootstrap/configuracao` + `modelo/cenario` | lê `WYD_BOTS_*`; alvo em `porta/ambiente`; perfil tipado (`B3`) |
| ambiente | `porta/ambiente` + `adaptador/ambiente/local` | porta e adaptador local (`B0`) |
| veredito e invariantes | `dominio/{veredito,invariantes}` | avaliação e validação puras (`B2`) |
| relatório | `reporting` | agrega e formata; aprovação delega ao domínio; adaptador de relatório na `B4` |
| CLI | `main` + `bootstrap/processo` | `main` só delega; comando, ambiente e saída no bootstrap (`B3`) |

O marcador `environment` virou porta de ambiente (alvo, relógio e saída) na decisão de 2026-12-14,
registrada na §8.1, e foi aplicado em 2026-12-15 (`B0`). A `B3` aplicou a separação: `Alvo` mora em
`porta/ambiente`, `aplicacao` recebe `Arc<dyn PortaDeCliente>`/dublê e `Arc<dyn PortaDeRelogio>`, e
`bootstrap` lê `WYD_BOTS_ALVO`, `WYD_BOTS_CONEXOES` e `WYD_BOTS_P95_MS` e compõe as portas. `modelo/` e
`dominio/` seguem puros, sem `TcpStream`, `std::net`, relógio, ambiente ou thread. A matriz cenário → sistema
→ expectativa e a carga atual estão em `wyd-docs/docs/sistemas/wyd-bots/arquitetura/componentes.md`.

### 2.2 Pontos de integração (`V`, 2026-12-14)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `bots` → `sim` | `src/reporting/mod.rs` importa `wyd_sim::hash::fnv1a` | ligado; só o hash do relatório |
| `bots` → `server` | `src/adaptador/cliente/http.rs` abre `TcpStream::connect_timeout`; `aplicacao` usa só `PortaDeCliente::status` | HTTP cru para `/health` e `/ready` |
| `bots` → `protocol` ou `net` | nenhum `use wyd_protocol`/`use wyd_net` em `src/` | **não fala CPSock**; login real depende do EPROD |
| sonda usada | `CENARIO_PROCESSO` em `src/modelo/passo.rs` pede `200` em `/health` e `/ready` | cenário atual é de processo, não de jogo |

O bot não usa o transporte nem o codec do projeto: ele monta a requisição HTTP à mão. Quando o
handshake existir, o cenário de jogo precisará de cliente CPSock; hoje a página não promete isso.

## 3. Regras de organização (`P`)

| Regra | Forma no `wyd-bots` |
|---|---|
| uma responsabilidade por arquivo | cenário não abre socket; bot não formata relatório |
| dependência aponta para dentro | domínio não importa processo, arquivo ou terminal |
| porta antes do ambiente | servidor, relógio e saída de relatório são traits |
| determinismo | semente, ordem e tempo entram por configuração |
| sem regra duplicada | validação de dano/item/quest vem do servidor; bot só compara |
| teto de 300 linhas | relatório vira pasta por seção antes de crescer |
| nomes em português | `Cenario`, `Bot`, `Ambiente`, `Relatorio`, `Passo` |
| dado sensível fora | relatório não inclui senha, token, cookie nem payload bruto |
| erro isolado | falha de um bot não derruba os demais; relatório registra o caso |

### 3.1 Teto de arquivo e exceção declarada

Não há exceção ao teto de 300 linhas nesta proposta: o maior módulo tem 163 linhas, abaixo do teto,
e o relatório vira pasta antes de crescer. O alvo de leitura é **150 linhas** (`Q18` = A): passar de 150
não reprova arquivo; reprova só o teto de 300, pela guarda da fase `B6`.

## 4. Árvore-alvo (`P`)

```text
crates/wyd-bots/src/
├── lib.rs                     reexports
├── main.rs                    CLI fina
├── modelo/                    tipos do cenário
│   ├── cenario.rs
│   ├── passo.rs
│   └── expectativa.rs
├── dominio/                   avaliação pura
│   ├── veredito.rs
│   └── invariantes.rs
├── aplicacao/                 execução
│   ├── executar_cenario.rs
│   ├── executar_carga.rs
│   └── executar_convivencia.rs
├── porta/                     contratos
│   ├── cliente_jogo.rs
│   ├── relogio.rs
│   ├── ambiente.rs
│   └── saida_relatorio.rs
├── adaptador/
│   ├── cliente/               protocolo real ou dublê
│   │   └── cpsock.rs
│   ├── ambiente/              processo e rede
│   │   └── local.rs
│   └── relatorio/             JSON, texto e resumo
│       └── texto.rs
└── bootstrap/                 config, CLI e composição
    ├── configuracao.rs
    └── processo.rs
```

| Camada | Responsabilidade | Limite |
|---|---|---|
| `modelo` | cenário, passo e expectativa | não abre conexão |
| `dominio` | veredito e invariante | não importa cliente, arquivo ou terminal |
| `aplicacao` | executar cenário, carga e convivência | não formata relatório nem lê `.env` |
| `porta` | cliente de jogo, relógio, ambiente e saída | não conhece CPSock nem filesystem |
| `adaptador` | CPSock, ambiente local e relatório | não decide expectativa |
| `bootstrap` | config, CLI e composição | não contém regra de cenário |

O `adaptador/cliente/cpsock` fala bytes de CPSock pelos tipos públicos do `wyd-protocol`; a
dependência entra na fase `B4`, e o bot não monta `HEADER` à mão. Na `B3` ficaram prontos
`porta/{cliente_jogo,relogio,saida_relatorio}` e `adaptador/cliente/http.rs`; `adaptador/cliente/cpsock` e
`adaptador/relatorio/texto` entram na `B4`.

### 4.1 Mapa de migração (`P`)

Uma linha por módulo de origem. “Origem” é o que existia na `B0`; “destino” é arquivo da árvore de §4.

| Origem (B0) | Destino | O que muda |
|---|---|---|
| `lib.rs` | `lib.rs` | reexports |
| `main.rs` | `main.rs` | CLI fina; delega a `bootstrap/processo` (`B3`) |
| `scenario_runner/mod.rs` | `modelo/{cenario,passo,expectativa}.rs` + `aplicacao/executar_cenario.rs` | cenário é dado; execução é caso de uso (`B2`/`B3`) |
| `qa_bot/mod.rs` | `aplicacao/executar_cenario.rs` | comportamento funcional (`B3`) |
| `load_bot/mod.rs` | `aplicacao/executar_carga.rs` | carga separada do cenário (`B3`) |
| `coexistence_bot/mod.rs` | `aplicacao/executar_convivencia.rs` | convivência separada (`B3`) |
| `config/mod.rs` | `bootstrap/configuracao.rs` | configuração no bootstrap (`B3`) |
| `http/mod.rs` | `adaptador/cliente/http.rs` | cliente implementa `PortaDeCliente` (`B3`) |
| `environment/mod.rs` (1 linha) | `porta/ambiente.rs` + `adaptador/ambiente/local.rs` | vira porta (decisão de 2026-12-14, `B0`) |
| `reporting/mod.rs` (163) | `dominio/veredito.rs` + `porta/saida_relatorio.rs` + `adaptador/relatorio/texto.rs` | veredito e porta aplicados (`B2`/`B3`); formato para `adaptador/relatorio/texto` na `B4` |

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `B0` verdade — **feito (2026-12-15)** | aplicar a decisão de `environment` como porta (2026-12-14); mapear cenários existentes, entradas e saídas; medir carga atual | matriz cenário → sistema → expectativa em `componentes.md` |
| `B1` testes primeiro — **feito (2026-12-15)** | transformar cenários em contrato com servidor falso em loopback e status variados; fixar relatórios de texto/JSON e hashes; validar limites de perfil e cenários inválidos antes do socket; cenários de processo não sorteiam, então não há campo de semente | `cargo test -p wyd-bots` verde (29 testes: 14 lib, 7 contrato, 8 sistema); nenhum `sleep` |
| `B2` modelo e domínio — **feito (2026-12-15)** | extrair cenário, passo, expectativa e veredito; separar avaliação de execução | `modelo/{cenario,passo,expectativa}` e `dominio/{veredito,invariantes}` criados; `cargo test -p wyd-bots` verde (37 testes: 22 lib, 7 contrato, 8 sistema); domínio puro compila sem rede e 21 `.rs` em `src/`, maior com 163 linhas |
| `B3` portas e aplicação — **feito (2026-12-15)** | criar `porta/{ambiente,cliente_jogo,relogio,saida_relatorio}`, `adaptador/cliente/http` e `aplicacao/{executar_cenario,executar_carga,executar_convivencia}`; mover a leitura de `WYD_BOTS_*`/CLI para `bootstrap/{configuracao,processo}` | `cargo test -p wyd-bots` verde (37 testes: 19 lib, 7 contrato, 11 sistema); execução com dublês de cliente/relógio e falha de um bot isolada em carga e convivência sem derrubar o lote; 27 `.rs` em `src/`, maior com 163 linhas |
| `B4` adaptadores | cliente CPSock, ambiente local e relatório de texto/JSON | cenário real contra servidor em loopback |
| `B5` cobertura de jogo | cenários por prioridade: login, movimento, combate, skill, item, trade, quest, morte e canal | cada área tem cenário feliz, recusa e isolamento |
| `B6` guarda e documentação | teste de importação; guarda de 300 linhas que reprova por nome o módulo acima do teto; atualizar métricas, plano de testes e manual de uso | `cargo doc --no-deps` e `cargo test -p wyd-bots` verdes; nenhum módulo acima de 300 |

`B5` não implementa sistema de jogo; ele cria cenário para o que o servidor já oferece. Sistema
sem contrato fica `H`, não vira teste inventado.

### 5.1 Documentação que acompanha o código

A mudança de código e a página dona saem no mesmo PR. Documento desatualizado reprova a entrega; a
fase só fecha com o dono do número refletindo o crate.

| Documento | O que registra | Quando atualizar |
|---|---|---|
| §6 deste plano | módulos, linhas e testes medidos; níveis, alvos, carga e convivência | toda fase que mover, dividir ou criar cenário |
| [`componentes`](../../../../wyd-docs/docs/sistemas/wyd-bots/arquitetura/componentes.md) | fronteira e mapa de módulos | toda fase que mudar camada ou nome público |
| [`decisões dos bots`](../proposta-decisoes-bots.md) | perfil de carga e escopo do CI | toda decisão do dono fechada |
| [`lacunas`](../../lacunas.md) | `LBOT-*` e decisões abertas | toda decisão fechada ou medição nova |

## 6. Testes e cobertura

| Nível | Onde | O que prova |
|---|---|---|
| unidade | domínio | veredito, expectativa e invariante |
| contrato | `tests/contrato.rs` | entrada de cenário, portas e formato de relatório |
| integração (sistema) | `tests/sistema.rs` | execução com dublê de cliente/relógio e falha isolada |
| e2e | ambiente local | bot real contra servidor real em loopback |
| carga | `aplicacao/executar_carga` | taxa, conexão e tempo de resposta dentro do limite |
| convivência | `aplicacao/executar_convivencia` | dois bots não corrompem estado um do outro |

Metas de cobertura: **80% de linha** e **75% de ramo** no `wyd-bots`, com `cargo llvm-cov -p
wyd-bots`; **100% dos cenários acordados** com resultado esperado, recusa e relatório reproduzível;
**100% das falhas de um bot** isoladas no relatório. Não usar `sleep` como sincronização; usar
evento ou timeout explícito. Perfil decidido em 2026-12-14: **100 bots por runner**, cenário real em
job **noturno** e o **login** como primeiro sistema de `B5`. O piso aplicado no CI, o recorte e o que fica fora da conta estão em
[`medicao-de-cobertura-dos-oito.md`](../../../medicao-de-cobertura-dos-oito.md) §2 e §3. Decidido em
2026-12-14 (`Q6` = A): o piso do CI do bots desce para 80% na fase `B4`, para casar com a meta.

## 7. Variáveis de ambiente e contratos

**Variáveis de ambiente:** só `bootstrap/configuracao` lê `WYD_BOTS_ALVO`, `WYD_BOTS_CONEXOES` e
`WYD_BOTS_P95_MS` por `std::env`; o crate não lê `.env` e nenhuma outra camada lê ambiente. As chaves
pertencem ao processo que as lê (`wyd-bots`) e a linha no `.env.example` é do `wyd-ops`, com `Uso`,
`Formato` e `Onde`, nunca escondida em `modelo/` ou `porta/`.

- Endereço, usuário e senha de teste vêm de configuração; nunca são impressos no relatório.
- O relatório é artefato de teste; não é fonte de verdade do jogo.
- O cliente real é opcional no CI; o contrato usa dublê.

## 8. Riscos e decisões abertas (`H`/`P`)

| Risco/decisão | Efeito | Mitigação |
|---|---|---|
| bot reproduzir regra do servidor | teste aprova a cópia errada | cliente só envia e compara resposta |
| carga sem limite | derruba a máquina de dev | perfil e limite explícitos |
| `sleep` para esperar resposta | teste lento e instável | evento/timeout com prazo |
| relatório com credencial | vazamento | redigir e testar saída |
| cenário sem fonte | expectativa inventada | matriz sistema → página do manual |

Decisões do dono: as 17 perguntas foram respondidas em 2026-12-14 — o registro está em
[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1. A decisão de `environment` foi tomada pelo dono em 2026-12-14 e está na §8.1.

### 8.1 Decisão registrada — `environment`

- **Pergunta:** `environment/mod.rs` tem 1 linha. Ele vira porta de ambiente ou sai do crate? A fase
  `B0` pede a decisão; o dono decidiu em 2026-12-14 pela opção A, registrada abaixo e aplicada na `B0`.
- **Opções:**

| Opção | O que muda | Custo e risco |
|---|---|---|
| A — porta de ambiente | `porta/ambiente.rs` mais `adaptador/ambiente/local.rs` com servidor, relógio e saída | cria contrato com consumidor real: o dublê da `B3` |
| B — remover | ambiente fica em `config` e `scenario_runner` | menos código; a `B3` cria o dublê de outro jeito e o estado global pode voltar |
| C — manter marcador | nada muda hoje | a `B0` não fecha o item “nenhum módulo de uma linha sem decisão” |

- **Recomendada: A. Escolhida: A (2026-12-14).** Efeito: `environment` vira `porta/ambiente.rs` com
  `adaptador/ambiente/local.rs` para servidor, relógio e saída. Custo aceito: um trait e um adaptador a
  escrever e testar, que a `B3` passa a usar como dublê.
- **Aplicada em 2026-12-15 (`B0`):** `src/environment/` foi removido; `porta/ambiente.rs` e
  `adaptador/ambiente/local.rs` existem com teste de contrato em `tests/contrato.rs`. Usada como dublê na
  `B3`: `ClienteDuble` e `RelogioFixo` em `aplicacao` e `tests/sistema.rs`.

## 9. Alinhamento com o jogo

- Login e canal: `canais-e-cidadania.md`.
- Combate, skill, item, trade e quest: manual e documentos de sistema.
- Progressão e economia: `progressao.md` e `economia.md`.
- Mapas, NPCs e mobs: cenário de cena, sem catálogo embutido.
- O bot nunca “sabe” a fórmula; ele observa a resposta autoritativa do servidor.
- Classes, raças, skills, quests, itens, economia, progressão, mapas, NPCs e mobs entram como
  cenário observável, nunca como regra no bot. Não há raça jogável; a identidade é classe/linhagem.

**Herança dos três pilotos:** camadas e fronteira (§3/§4), mapa de migração (§4.1) e citação de GAP
por seção e item (`Q13` = A) são exigência deste plano. A auditoria de organização de `wyd-db`,
`wyd-admin` e `wyd-portal` é referência de leitura, não cópia.

**GAPs do inventário aplicáveis (`GAP_INVENTORY`, lido em 2026-12-14):** o `GAP_INVENTORY` cobre DB/admin/portal, não este crate. Valem
como dívida transversal: `wyd-portal`, “Próximos passos medidos” item 3 (cobertura de 85% e testes
de integração pendentes); `wyd-admin`, “Gaps / pendências” 5; `wyd-portal`, “Gaps / pendências” 5;
e `wyd-db`, “Gaps / pendências” 10 (teto de 300). O item 5 dos “Próximos passos medidos” —
`wyd-server` no Compose — também bloqueia cenário e2e real; o plano depende dele para o teste de
ambiente local.

## 10. Definição de pronto e o que não entra

Pronto quando: cenário é dado, execução é caso de uso, ambiente é porta, relatório é
determinístico e cada área de jogo acordada tem cenário e recusa.

Não entra: servidor novo, regra de combate, SQL, painel, carga de produção ou teste que dependa de
estado global.
