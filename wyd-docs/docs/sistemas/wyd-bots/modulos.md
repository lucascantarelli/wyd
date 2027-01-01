# Módulos e uso do `wyd-bots`

> Pergunta: "o que cada módulo do `wyd-bots` entrega e como usar a CLI?"
> Público: Desenvolvimento e QA
> Dono: `wyd-bots`

**Estado:** atual (2026-12-18); `B0`–`B6` concluídas e clientes HTTP e CPSock endurecidos em 2026-12-18. A fronteira, API e testes por unidade estão em
[Componentes](arquitetura/componentes.md); o escopo e as fases estão em
`planejamento-0.1.0/wyd-bots/docs/planos/reorganizacao-em-camadas.md`.

## Módulos

| Módulo | Responsabilidade | Depende de | Testes |
|---|---|---|---|
| `modelo` | `Cenario`, `CenarioLogin`, `CenarioMovimento`, `PerfilCarga`, `Passo`, `PassoQa` e `Expectativa`; dados puros, sem rede, relógio ou ambiente | `modelo` | inline e `tests/contrato.rs` |
| `dominio` | `veredito` (aprovação de QA, carga, convivência, login e movimento) e `invariantes` (validação de cenário e convivência); funções puras | `modelo` | inline e `tests/contrato.rs` |
| `reporting` | `RelatorioQa`, `RelatorioCarga`, `RelatorioLogin` e `RelatorioMovimento`; dados e aprovação sem payload nem credencial | `modelo`, `dominio` | inline e `tests/contrato.rs` |
| `porta` | Contratos de cliente HTTP (`PortaDeCliente` com `ErroHttp` tipificado), cliente CPSock (`PortaDeClienteCpsock`), relógio, ambiente e saída de relatório; `Alvo` TCP validado | `modelo` | inline, `tests/contrato.rs`, `tests/cpsock.rs` e `tests/jogo.rs` |
| `aplicacao` | Casos de uso `executar_cenario`, `executar_carga`, `executar_convivencia`, `executar_login` e `executar_movimento`; recebem portas e contabilizam falha isolada | `modelo`, `dominio`, `porta`, `reporting` | inline e `tests/sistema.rs`, `tests/jogo.rs` |
| `adaptador` | `ClienteHttp` (HTTP/1.1 cru para `/health` e `/ready`, com `ConfiguracaoHttp`: prazos de conexão de 500 ms, recebimento de 500 ms, total de 1 s e teto de corpo de 64 KiB, configuráveis, leitura em streaming e `ErroHttp`), `ClienteCpsock` (login, seleção `CharacterLogin`, passo `Action`, validação dos payloads de resposta com o codec do `wyd-protocol` e prazo total único para conexão, escrita e leitura em `cpsock/prazo.rs`), `AmbienteLocal` e relatório texto/JSON com hash FNV-1a do `wyd-sim` | `porta`, `modelo`, `reporting`, `wyd-protocol`, `wyd-sim` | inline, `tests/contrato.rs`, `tests/cpsock.rs`, `tests/jogo.rs` e `tests/sistema.rs` |
| `bootstrap` | Lê `WYD_BOTS_*` e argumentos, compõe portas e adaptadores, despacha os comandos e converte o veredito em código de saída | `aplicacao`, `porta`, `adaptador`, `modelo`, `dominio`, `reporting` | inline, `tests/sistema.rs` e `tests/jogo.rs` |
| `main` | Ponto de entrada fino; delega a `bootstrap::processo::executar()` | `bootstrap` | `tests/jogo.rs` e `tests/sistema.rs` |
| `guardas` | `tests/qualidade/guardas.rs`: importação entre camadas (inclui `lib.rs`/`main.rs`), dependências/termos por camada (inclui `sqlx`) e teto de 300 linhas que reprova pelo nome do módulo (prova sintética 300/301) | `src/` e pasta temporária de teste | alvo `contrato` |

## Uso da CLI

O binário se chama `wyd-bots`. Sem argumento, o comando é `qa`. O alvo padrão é
`127.0.0.1:7100` (`WYD_BOTS_ALVO`).

```bash
cargo run -p wyd-bots -- qa
cargo run -p wyd-bots -- carga
cargo run -p wyd-bots -- convivencia
WYD_BOTS_CONTA=<conta> WYD_BOTS_SENHA=<senha> cargo run -p wyd-bots -- login
WYD_BOTS_CONTA=<conta> WYD_BOTS_SENHA=<senha> cargo run -p wyd-bots -- movimento <slot> <x> <y>
```

| Comando | O que executa | Saída e critério |
|---|---|---|
| `qa` | Consulta `/health` e `/ready` no alvo, esperando status `200` em cada passo; para no primeiro erro | relatório em texto; sai com sucesso quando todos os passos passam |
| `carga` | Abre conexões HTTP simultâneas contra `/health` conforme `PerfilCarga` e `WYD_BOTS_CONEXOES` | JSON com contagem, taxa de erro e P50/P95/P99/máximo; reprova por erro ou por P95 acima de `WYD_BOTS_P95_MS` quando o limite é definido |
| `convivencia` | Clientes simultâneos contra `/health`, com `WYD_BOTS_CONEXOES` ou padrão 8 e prazo de 1 s | JSON `{"saudaveis":N,"falhos":M}`; sai com sucesso quando não há falhos |
| `login` | Autenticação CPSock com `WYD_BOTS_CONTA` e `WYD_BOTS_SENHA`, prazo total de 2 s, esperando aceite | relatório texto sem conta/senha; sai com sucesso no aceite |
| `movimento <slot> <x> <y>` | Login CPSock, seleção do personagem no `slot` e passo `Action` até `(x, y)` com `tick` 1, prazo total de 2 s | relatório texto sem conta/senha; sai com sucesso quando a seleção e o passo concluem |

`main` só delega ao `bootstrap`; argumento inválido, cenário desconhecido, alvo inválido ou credencial
ausente saem com `FAILURE` sem imprimir valor secreto (provado em `tests/jogo.rs`). Combate, skill, item, trade, quest, morte e canal
não têm cenário enquanto o CPSock do `wyd-server` não oferecer contrato de fio (`LBOT-05`, `H`).

## Variáveis de ambiente

| Variável | Uso | Padrão |
|---|---|---|
| `WYD_BOTS_ALVO` | Endereço `host:porta` do servidor alvo | `127.0.0.1:7100` |
| `WYD_BOTS_CONEXOES` | Conexões de `carga` e `convivencia` | perfil de referência (32 em `carga`) e 8 em `convivencia` |
| `WYD_BOTS_P95_MS` | Limite opcional de P95 da carga, em milissegundos | sem limite quando ausente |
| `WYD_BOTS_CONTA` | Conta de teste para `login` e `movimento` | obrigatória nesses comandos |
| `WYD_BOTS_SENHA` | Senha de teste para `login` e `movimento` | obrigatória nesses comandos |

Só `bootstrap/configuracao` lê essas variáveis (`std::env`); o crate não lê `.env`. Conta e senha
nunca entram em relatório, log ou mensagem de erro, e o relatório não carrega corpo de resposta nem
PII.

## Verificação

```bash
cargo test -p wyd-bots                        # 79 testes: lib, contrato, cpsock, jogo e sistema
cargo doc --no-deps
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
```

## Limites

- O bot observa a resposta autoritativa do servidor; não implementa regra de combate, item, quest ou
  economia e não acessa SQL.
- Não usar `sleep` para sincronizar; testes e cenários usam evento, prazo explícito ou leitura de
  socket/relógio.
- O perfil de 100 bots por runner em job noturno e a carga de fio do jogo dependem do servidor no
  Compose e da captura/medição pendente (`LBOT-03`).
- Cobertura e piso de CI: meta de 80% de linha e 75% de ramo; o piso do CI segue pendente fora desta
  fila (CI intacto).
- O cliente HTTP usa `ConfiguracaoHttp::padrao()` por padrão; para outro alvo, `ClienteHttp::com_configuracao`
  ajusta prazos e teto de corpo sem alterar a porta. O prazo total nunca excede `prazo_total`, um
  corpo acima de `limite_corpo` é recusado em streaming com `ErroHttp::RespostaGrande`, e cabeçalho
  incompleto ou corpo menor que `Content-Length` viram `ErroHttp::Leitura`.
- O cliente CPSock compartilha um prazo total único entre conexão, escrita e leitura; cada bloco recebe
  só o tempo restante, e resposta em conta-gotas ou atraso entre fases falha com `prazo total esgotado`.
