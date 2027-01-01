# Plano do `wyd-bots`: camadas, testes e cenários de QA

> Pergunta: "como o `wyd-bots` separa cenário, bot, ambiente, execução e relatório sem acoplar o teste ao processo real, e como os cenários cobrem os sistemas de jogo com resultado determinístico?"
> Público: desenvolvimento, arquitetura e QA do `wyd-bots`
> Dono: equipe do `wyd-bots`
> Base: [manual de domínio](../../../wyd/README.md); [canais e cidadania](../../../wyd/canais-e-cidadania.md); [reorganização do `wyd-server`](../../../wyd-server/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-core`](../../../wyd-core/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-sim`](../../../wyd-sim/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-18

**Estado:** aceito (2026-12-15). As fases `B0`, `B1`, `B2` e `B3` foram aplicadas em 2026-12-15: `environment` virou `porta/ambiente` + `adaptador/ambiente/local`, a matriz de cenários está em `componentes.md`, os testes de contrato/sistema cobrem limites, relatórios fixos, servidor falso, falha isolada e despacho dos três cenários e `modelo/` e `dominio/` foram extraídos puros, sem rede; na `B3` `porta/{ambiente,cliente_jogo,relogio,saida_relatorio}`, `adaptador/cliente/http` e `aplicacao/{executar_cenario,executar_carga,executar_convivencia}` foram criados, `bootstrap/{configuracao,processo}` passou a ler `WYD_BOTS_*` e compor as portas, os módulos antigos (`qa_bot`, `load_bot`, `coexistence_bot`, `scenario_runner`, `config`, `http`) foram removidos e os dublês provam execução isolada e falha de um bot sem derrubar o lote. A `B4` foi aplicada em 2026-12-16: `porta/cliente_cpsock` e `adaptador/cliente/cpsock` falam login CPSock com o codec/payloads do `wyd-protocol`, o teste `tests/cpsock.rs` roda o adaptador real do `wyd-server` em loopback (aceite e recusa, sem `sleep`), e o formato texto/JSON e o hash saíram de `reporting` para `adaptador/relatorio/{texto,json}`; o piso de cobertura do CI não foi alterado nesta fila (CI intacto). A `B5` foi aplicada em 2026-12-16 no contrato disponível: `modelo/cenario` ganhou `CenarioLogin`/`CenarioMovimento`, `porta/cliente_cpsock` ganhou `PortaDeClienteCpsock::mover` e `ResultadoMovimento`, `adaptador/cliente/cpsock` fala seleção (`CharacterLogin`) e passo (`Action`), `aplicacao/{executar_login,executar_movimento}` avaliam o desfecho e `bootstrap/jogo` expõe `login` e `movimento`; `tests/jogo.rs` prova feliz, recusa, isolamento e o caminho feliz da CLI `login`/`movimento` contra o adaptador CPSock real do `wyd-server` em loopback, sem `sleep`; combate, skill, item, trade, quest, morte e canal ficam `H` em `LBOT-05`. A `B6` foi aplicada em 2026-12-16: `tests/qualidade.rs` + `tests/qualidade/guardas.rs` (4 testes, alvo `qualidade` separado do `contrato`) guarda importação entre camadas, dependências (`wyd_sim`/`wyd_protocol` só em `adaptador/`), termos proibidos por camada e o teto de 300 linhas, com prova sintética de violação de importação e de 300 aceito/301 reprovado pelo nome (`dominio/grande.rs (301 linhas)`); no marco da B6, `cargo test -p wyd-bots` teve 59 testes verdes (31 lib, 11 contrato, 2 cpsock, 4 jogo, 11 sistema), `cargo doc --no-deps` ficou verde, métricas, plano de testes e manual de uso (`modulos.md`) foram atualizados e o plano `B0`–`B6` está concluído (CI intacto).

**Revisão de 2026-12-18 (`V`):** o cliente HTTP ganhou `ConfiguracaoHttp` (prazos de conexão,
recebimento e total e limite de corpo configuráveis), leitura em streaming e erro tipificado
`ErroHttp` (cabeçalho incompleto e corpo menor que `Content-Length` viram `Leitura`); o cliente CPSock
ganhou prazo total único em `cpsock/prazo.rs` (conta-gotas e atraso entre fases viram `prazo total
esgotado`, com 2 testes novos em `tests/cpsock.rs`); a árvore fechou com 37 `.rs` em `src/` (2719
linhas; maior `adaptador/cliente/cpsock.rs`, 281), 6 `.rs` de teste (2120 linhas) e 79 testes verdes
(33 lib, 11 contrato, 12 cpsock, 5 jogo, 18 sistema). O gateway e os demais clientes HTTP do `wyd-portal` foram endurecidos em 2026-12-18; o cliente TCP de controle
de `wyd-client/tools` (`responder`) também foi endurecido em 2026-12-18 (`src/controle.rs`, prazos
de conexão, escrita, leitura e total, teto de resposta e `ErroControle` tipificado, 51 testes verdes
no CLI), sem próximo candidato registrado da revisão completa.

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

## 2. O que existe (`V`, 2026-12-17)

Comandos na raiz:

```bash
find crates/wyd-bots/src -name '*.rs' -exec wc -l {} +
find crates/wyd-bots/tests -type f
```

| Fato | Medição |
|---|---|
| arquivos em `src/` | 37 arquivos `.rs` (medido em 2026-12-18) |
| maior módulo | `adaptador/cliente/cpsock.rs`, com 281 linhas |
| módulos acima de 300 linhas | nenhum |
| módulos de uma linha | nenhum (`environment` virou porta + adaptador na `B0`) |
| dependências de produção | `wyd-sim` (hash FNV-1a) e `wyd-protocol` (codec e payloads do cliente CPSock na `B4`/`B5`) |
| testes | `tests/contrato.rs`, `tests/qualidade.rs` (`tests/qualidade/guardas.rs`), `tests/sistema.rs`, `tests/cpsock.rs` e `tests/jogo.rs` (fixture `tests/jogo/suporte.rs`); 6 `.rs` de teste (2120 linhas) e 79 testes verdes (33 lib, 11 contrato, 12 cpsock, 5 jogo, 18 sistema) (medido em 2026-12-18) |

### 2.1 O que cada área cobre

| Área | Módulo | Estado |
|---|---|---|
| cenário | `modelo/cenario` + `aplicacao/{executar_cenario,executar_login,executar_movimento}` | dado puro, despacho e casos de uso separados (`B3`/`B5`) |
| passo e expectativa | `modelo/{passo,expectativa}` | `Passo`, `PassoQa` e `CENARIO_PROCESSO` sem rede |
| portas | `porta/{ambiente,cliente_cpsock,cliente_jogo,relogio,saida_relatorio}` | contratos de cliente CPSock/HTTP, relógio, saída e composição (`B3`/`B4`/`B5`) |
| cliente HTTP | `adaptador/cliente/http` | `ClienteHttp` implementa `PortaDeCliente` com `ConfiguracaoHttp` (prazos de conexão, recebimento e total e teto de corpo), leitura em streaming e `ErroHttp` tipificado (`B3`, endurecido em 2026-12-18) |
| cliente CPSock | `adaptador/cliente/cpsock` | `ClienteCpsock` implementa `login` e `mover` com `INITCODE`, `AccountLogin`, `CharacterLogin`, `Action`, ofuscação e checksum estrito; valida `CNFAccountLogin`, `CNFCharacterLogin`, `CreateMob`, `CharacterLoginFail` e `Action` pelos tipos do protocolo (`B4`/`B5`) |
| relatório | `adaptador/relatorio/{texto,json}` | formato texto/JSON e hash FNV-1a separados de `reporting`; texto de login/movimento sem credencial (`B4`/`B5`) |
| aplicação | `aplicacao/{executar_cenario,executar_carga,executar_convivencia,executar_login,executar_movimento}` | QA, carga, convivência, login e movimento recebem portas; falha isolada (`B3`/`B5`) |
| configuração | `bootstrap/configuracao` + `bootstrap/jogo` + `modelo/cenario` | lê `WYD_BOTS_*`, inclusive credencial de teste; alvo em `porta/ambiente`; perfil e cenários tipados (`B3`/`B5`) |
| ambiente | `porta/ambiente` + `adaptador/ambiente/local` | porta e adaptador local (`B0`) |
| veredito e invariantes | `dominio/{veredito,invariantes}` | avaliação e validação puras (`B2`) |
| relatório | `reporting` + `adaptador/relatorio` | dados e aprovação em `reporting`; formato texto/JSON e hash nos adaptadores (`B4`/`B5`) |
| CLI | `main` + `bootstrap/{processo,jogo}` | `main` só delega; `qa`, `carga`, `convivencia`, `login` e `movimento` no bootstrap (`B3`/`B5`) |

O marcador `environment` virou porta de ambiente (alvo, relógio e saída) na decisão de 2026-12-14,
registrada na §8.1, e foi aplicado em 2026-12-15 (`B0`). A `B3` aplicou a separação: `Alvo` mora em
`porta/ambiente`, `aplicacao` recebe `Arc<dyn PortaDeCliente>`/dublê e `Arc<dyn PortaDeRelogio>`, e
`bootstrap` lê `WYD_BOTS_ALVO`, `WYD_BOTS_CONEXOES`, `WYD_BOTS_P95_MS`, `WYD_BOTS_CONTA` e `WYD_BOTS_SENHA` e compõe as portas. `modelo/` e
`dominio/` seguem puros, sem `TcpStream`, `std::net`, relógio, ambiente ou thread. A matriz cenário → sistema
→ expectativa e a carga atual estão em `wyd-docs/docs/sistemas/wyd-bots/arquitetura/componentes.md`.

### 2.2 Pontos de integração (`V`, 2026-12-17)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `bots` → `sim` | `src/adaptador/relatorio/{texto,json}.rs` importam `wyd_sim::hash::fnv1a` | ligado; só o hash do relatório |
| `bots` → `server` | `src/adaptador/cliente/http.rs` abre `TcpStream::connect_timeout`; `tests/cpsock.rs` e `tests/jogo.rs` usam `wyd_server::adaptador::entrada::cpsock::atender` em loopback; `tests/cpsock.rs` e `tests/jogo/suporte.rs` usam `Contas` real; `tests/jogo/suporte.rs` usa `SessoesDoCanal` real e fixtures mínimas de sessão/mundo | HTTP cru para `/health` e `/ready`; login, seleção e `Action` provados contra o adaptador real do servidor sem `sleep` |
| `bots` → `protocol` | `src/adaptador/cliente/cpsock.rs` importa `wyd_protocol` (`AccountLogin`, `CNFAccountLogin`, `CharacterLogin`, `CNFCharacterLogin`, `CharacterLoginFail`, `CreateMob`, `Action`, codec, cabeçalho e opcodes); `wyd-net` continua sem uso | ligado; fala login, seleção e movimento CPSock (`B4`/`B5`) |
| sonda usada | `CENARIO_PROCESSO` em `src/modelo/passo.rs` pede `200` em `/health` e `/ready`; `CenarioLogin`/`CenarioMovimento` moram em `src/modelo/cenario.rs` | cenários de processo e de jogo com expectativa tipada; famílias sem contrato ficam `H` |

O cliente CPSock autentica pelo mesmo codec do projeto, sem montar `HEADER` à mão; a `B5`
ampliou o mesmo fluxo para seleção (`CharacterLogin`) e passo (`Action`). Combate, skill, item,
trade, quest, morte e canal não têm contrato de fio no servidor e ficam `H` (`LBOT-05`). A
dependência `wyd-net` continua fora: o bot não abre transporte próprio nesta fase.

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

Não há exceção ao teto de 300 linhas nesta proposta: o maior módulo tem 281 linhas, abaixo do teto,
e o relatório vira pasta antes de crescer. O alvo de leitura é **150 linhas** (`Q18` = A): passar de 150
não reprova arquivo; reprova só o teto de 300, pela guarda `tests/qualidade/guardas.rs` da `B6`.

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
│   ├── executar_convivencia.rs
│   ├── executar_login.rs
│   └── executar_movimento.rs
├── porta/                     contratos
│   ├── cliente_jogo.rs
│   ├── cliente_cpsock.rs
│   ├── relogio.rs
│   ├── ambiente.rs
│   └── saida_relatorio.rs
├── adaptador/
│   ├── cliente/               protocolo real ou dublê
│   │   ├── cpsock.rs
│   │   ├── cpsock/
│   │   │   └── prazo.rs
│   │   └── http.rs
│   ├── ambiente/              processo e rede
│   │   └── local.rs
│   └── relatorio/             JSON e texto
│       ├── json.rs
│       └── texto.rs
└── bootstrap/                 config, CLI e composição
    ├── configuracao.rs
    ├── jogo.rs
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
dependência entrou na `B4`, e o bot não monta `HEADER` à mão. Na `B3` ficaram prontos
`porta/{cliente_jogo,relogio,saida_relatorio}` e `adaptador/cliente/http.rs`; a `B4` trouxe
`porta/cliente_cpsock`, `adaptador/cliente/cpsock` e `adaptador/relatorio/{texto,json}`. A `B5`
acrescentou `CenarioLogin`/`CenarioMovimento`, `executar_login`, `executar_movimento`, `bootstrap/jogo`
e o passo `Action` no mesmo cliente CPSock.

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
| `reporting/mod.rs` (163 → 116) | `dominio/veredito.rs` + `porta/saida_relatorio.rs` + `adaptador/relatorio/{texto,json}.rs` | veredito e porta aplicados (`B2`/`B3`); formato e hash movidos para os adaptadores (`B4`) |

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `B0` verdade — **feito (2026-12-15)** | aplicar a decisão de `environment` como porta (2026-12-14); mapear cenários existentes, entradas e saídas; medir carga atual | matriz cenário → sistema → expectativa em `componentes.md` |
| `B1` testes primeiro — **feito (2026-12-15)** | transformar cenários em contrato com servidor falso em loopback e status variados; fixar relatórios de texto/JSON e hashes; validar limites de perfil e cenários inválidos antes do socket; cenários de processo não sorteiam, então não há campo de semente | `cargo test -p wyd-bots` verde (29 testes: 14 lib, 7 contrato, 8 sistema); nenhum `sleep` |
| `B2` modelo e domínio — **feito (2026-12-15)** | extrair cenário, passo, expectativa e veredito; separar avaliação de execução | `modelo/{cenario,passo,expectativa}` e `dominio/{veredito,invariantes}` criados; `cargo test -p wyd-bots` verde (37 testes: 22 lib, 7 contrato, 8 sistema); domínio puro compila sem rede e 21 `.rs` em `src/`, maior com 163 linhas |
| `B3` portas e aplicação — **feito (2026-12-15)** | criar `porta/{ambiente,cliente_jogo,relogio,saida_relatorio}`, `adaptador/cliente/http` e `aplicacao/{executar_cenario,executar_carga,executar_convivencia}`; mover a leitura de `WYD_BOTS_*`/CLI para `bootstrap/{configuracao,processo}` | `cargo test -p wyd-bots` verde (37 testes: 19 lib, 7 contrato, 11 sistema); execução com dublês de cliente/relógio e falha de um bot isolada em carga e convivência sem derrubar o lote; 27 `.rs` em `src/`, maior com 163 linhas |
| `B4` adaptadores — **feito (2026-12-16)** | cliente CPSock de login em `porta/cliente_cpsock` + `adaptador/cliente/cpsock`, ambiente local já aplicado na `B0`/`B3`, e relatório texto/JSON em `adaptador/relatorio/{texto,json}`; `reporting` guarda dados e aprovação | `cargo test -p wyd-bots` verde (42 testes: 22 lib, 7 contrato, 2 cpsock, 11 sistema); login aceito e recusado contra `wyd_server::adaptador::entrada::cpsock::atender` real em loopback, sem `sleep`; 32 `.rs` em `src/`, maior com 157 linhas (CI intacto: piso de 80% não alterado nesta fila) |
| `B5` cobertura de jogo — **feita (2026-12-16) no contrato disponível** | cenários por prioridade: login (`login`), movimento (`movimento <slot> <x> <y>`) e famílias sem contrato (`H`); `modelo/cenario`, `aplicacao/{executar_login,executar_movimento}`, `adaptador/cliente/cpsock` com `CharacterLogin` + `Action`, `bootstrap/jogo` e `tests/jogo.rs` | no marco da B5, `cargo test -p wyd-bots` verde (53 testes: 31 lib, 7 contrato, 2 cpsock, 2 jogo, 11 sistema); login e movimento com feliz, recusa e isolamento contra `wyd_server::adaptador::entrada::cpsock::atender` real em loopback, sem `sleep`; relatórios sem credencial; combate, skill, item, trade, quest, morte e canal ficam `H` em `LBOT-05`; 35 `.rs` em `src/`, maior com 286 linhas (CI intacto) |
| `B6` guarda e documentação — **feito (2026-12-16)** | teste de importação entre camadas (inclui `lib.rs`/`main.rs`), dependências (`wyd_sim`/`wyd_protocol` só em `adaptador/`) e termos proibidos (inclui `sqlx`) em `tests/qualidade/guardas.rs` (4 testes), com prova sintética de violação pelo nome; guarda de 300 linhas que reprova pelo nome o módulo acima do teto (300 aceito/301 reprovado em árvore sintética); atualizar métricas, plano de testes e manual de uso (`modulos.md`) | no marco da B6, `cargo test -p wyd-bots` verde (59 testes: 31 lib, 11 contrato, 2 cpsock, 4 jogo, 11 sistema) e `cargo doc --no-deps` verde; 35 `.rs` em `src/` (2330 linhas), maior 286, nenhum módulo acima de 300; `src/` passa nas guardas diretas e sintéticas; docs atualizadas (CI intacto) |

`B5` não implementa sistema de jogo; ele cria cenário para o que o servidor já oferece. Sistema
sem contrato fica `H`, não vira teste inventado.

### 5.1 Documentação que acompanha o código

A mudança de código e a página dona saem no mesmo PR. Documento desatualizado reprova a entrega; a
fase só fecha com o dono do número refletindo o crate.

| Documento | O que registra | Quando atualizar |
|---|---|---|
| §6 deste plano | módulos, linhas e testes medidos; níveis, alvos, carga e convivência | toda fase que mover, dividir ou criar cenário |
| [`componentes`](../../../../wyd-docs/docs/sistemas/wyd-bots/arquitetura/componentes.md) | fronteira e mapa de módulos | toda fase que mudar camada ou nome público |
| [`modulos`](../../../../wyd-docs/docs/sistemas/wyd-bots/modulos.md) | módulos e manual de uso da CLI | toda mudança de módulo, comando ou variável de ambiente |
| [`decisões dos bots`](../proposta-decisoes-bots.md) | perfil de carga e escopo do CI | toda decisão do dono fechada |
| [`lacunas`](../../lacunas.md) | `LBOT-*` e decisões abertas | toda decisão fechada ou medição nova |

## 6. Testes e cobertura

| Nível | Onde | O que prova |
|---|---|---|
| unidade | domínio e aplicação | veredito, expectativa, invariante e casos de login/movimento com porta dublê |
| contrato | `tests/contrato.rs` | entrada de cenário, portas e formato de relatório |
| qualidade | `tests/qualidade.rs` (`tests/qualidade/guardas.rs`) | importação entre camadas, dependências/termos e teto de 300 por nome |
| integração (sistema) | `tests/sistema.rs` | execução com dublê de cliente/relógio e falha isolada |
| e2e | `tests/cpsock.rs` e `tests/jogo.rs` | bot real contra servidor real em loopback: login e movimento (feliz, recusa e isolamento), sem `sleep`; `tests/cpsock.rs` cobre checksum inválido, `Size` fora da faixa, `CNFAccountLogin` curto, opcode inesperado, `AlreadyPlaying` com corpo, seleção recusada, corpo de seleção inválido, `ClientTick` divergente, login recusado no movimento, opcodes inesperados na seleção/passo e corpos inválidos de recusa/`CreateMob`/`Action` e prazo total em conta-gotas/entre fases; `tests/jogo.rs` cobre o caminho feliz da CLI `login`/`movimento` e recusa argumento inválido/credencial ausente sem expor senha |
| carga | `aplicacao/executar_carga` | taxa, conexão e tempo de resposta dentro do limite |
| convivência | `aplicacao/executar_convivencia` | dois bots não corrompem estado um do outro |

Metas de cobertura: **80% de linha** e **75% de ramo** no `wyd-bots`, com `cargo llvm-cov -p
wyd-bots`; **100% dos cenários acordados** com resultado esperado, recusa e relatório reproduzível;
**100% das falhas de um bot** isoladas no relatório. Não usar `sleep` como sincronização; usar
evento ou timeout explícito. Perfil decidido em 2026-12-14: **100 bots por runner**, cenário real em
job **noturno** e o **login** como primeiro sistema de `B5`. O piso aplicado no CI, o recorte e o que fica fora da conta estão em
[`medicao-de-cobertura-dos-oito.md`](../../../medicao-de-cobertura-dos-oito.md) §2 e §3. Decidido em
2026-12-14 (`Q6` = A): o piso do CI do bots desce para 80% na fase `B4`, para casar com a meta;
essa mudança de CI não foi feita nesta fila (CI intacto por regra da missão).

## 7. Variáveis de ambiente e contratos

**Variáveis de ambiente:** só `bootstrap/configuracao` lê `WYD_BOTS_ALVO`, `WYD_BOTS_CONEXOES`,
`WYD_BOTS_P95_MS`, `WYD_BOTS_CONTA` e `WYD_BOTS_SENHA` por `std::env`; o crate não lê `.env` e
nenhuma outra camada lê ambiente. As chaves pertencem ao processo que as lê (`wyd-bots`) e a linha no
`.env.example` é do `wyd-ops`, com `Uso`, `Formato` e `Onde`, nunca escondida em `modelo/` ou `porta/`;
a `B5` acrescentou as duas chaves de credencial de teste no modelo versionado.

- Endereço, usuário e senha de teste vêm de configuração; a conta e a senha nunca são impressas no relatório nem na mensagem de erro.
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
determinístico e cada área de jogo com contrato no servidor tem cenário feliz, recusa e isolamento;
sem contrato, a área fica `H` registrada em `LBOT-05`.

Não entra: servidor novo, regra de combate, SQL, painel, carga de produção ou teste que dependa de
estado global.
