> Pergunta: "quais unidades de código o `wyd-bots` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-bots`
> Dono: equipe do wyd-bots

**Estado:** implementado em 2026-12-16, revisado em 2026-12-18 (`B0`–`B6` aplicadas: `environment` virou porta + adaptador local; `modelo/` e `dominio/` puros sem rede; portas de cliente, relógio e saída com `aplicacao/` e `bootstrap/`; `http` interno migrou para `adaptador/cliente/http`; a `B4` trouxe o cliente CPSock de login e os adaptadores de relatório texto/JSON; a `B5` trouxe os cenários de login e movimento contra o CPSock real; a `B6` fechou a guarda de importação/teto de 300 por nome em `tests/qualidade/guardas.rs`; o cliente CPSock valida os payloads de resposta pelo `wyd-protocol`; em 2026-12-18 o cliente HTTP ganhou `ConfiguracaoHttp`, leitura em streaming e `ErroHttp`, e o cliente CPSock ganhou prazo total único em `cpsock/prazo.rs`; 79 testes verdes: 33 lib, 11 contrato, 12 cpsock, 5 jogo, 18 sistema).

## `modelo` e `dominio` (`B2`)

- **Responsabilidade:** `modelo/{cenario,passo,expectativa}` guarda cenário, perfil de carga, passo esperado/observado, expectativa e `CENARIO_PROCESSO`; `dominio/{veredito,invariantes}` avalia QA, carga e convivência e valida perfis/cenários.
- **API:** `modelo::cenario::{Cenario, CenarioLogin, CenarioMovimento, PerfilCarga}`; `modelo::passo::{Passo, PassoQa, CENARIO_PROCESSO}`; `modelo::expectativa::Expectativa`; `dominio::veredito::{expectativa_cumprida, qa_passou, carga_aprovada, convivencia_aprovada, login_aprovado, movimento_aprovado}`; `dominio::invariantes::{validar_cenario, validar_convivencia}` e `PerfilCarga::validar`.
- **Invariantes:** sem `TcpStream`, `std::net`, `Instant`, `std::env`, `std::thread` ou Tokio; validação e veredito são funções puras; nenhum dado sensível entra no modelo.
- **Depende de:** `modelo` (dados do cenário); domínio não importa porta, aplicação ou adaptador.
- **Testes:** inline (`dominio::veredito::tests`, `dominio::invariantes::tests` e `bootstrap::configuracao::tests` para `PerfilCarga`).
- **Risco:** alto — invariantes e veredito decidem aprovação.

## `porta` (`B3`/`B4`/`B5`)

- **Responsabilidade:** contratos de cliente de jogo (HTTP e CPSock), relógio, saída de relatório e ambiente; `Alvo` TCP tipado e validado.
- **API:** `porta::ambiente::{Alvo, PortaDeAmbiente}` (`Alvo::{local, parse}`; `PortaDeAmbiente::{alvo}` estende `PortaDeRelogio + PortaDeSaidaRelatorio`); `porta::cliente_jogo::PortaDeCliente::status(&self, rota, timeout) -> Result<u16, ErroHttp>`; `porta::cliente_jogo::ErroHttp` (variantes de prazo de conexão/recebimento/total, `RespostaGrande`, `CabecalhoGrande`, falhas de conexão/escrita/leitura e status inválido); `porta::cliente_cpsock::{PortaDeClienteCpsock::login(&self, conta, senha, timeout) -> Result<ResultadoLogin, String>, PortaDeClienteCpsock::mover(&self, conta, senha, cenario, timeout) -> Result<ResultadoMovimento, String>, ResultadoLogin::{Aceito, Recusado}, ResultadoMovimento::{Concluido{tick,pos_x,pos_y}, SelecaoRecusada}}`; `porta::relogio::PortaDeRelogio::agora() -> Instant`; `porta::saida_relatorio::PortaDeSaidaRelatorio::escrever(&self, texto: &str)`.
- **Invariantes:** nenhuma porta conhece processo, filesystem ou terminal; `Alvo` valida endereço; `PerfilCarga` mora em `modelo/cenario`; nenhuma porta guarda credencial; a credencial de teste fica só no bootstrap e não entra em relatório nem em erro.
- **Depende de:** `modelo` (tipos do cenário); não conhece adaptador, bootstrap nem crate externo.
- **Testes:** inline (`porta::ambiente::tests`), `tests/contrato.rs::perfil_e_alvo_sao_validados_antes_do_socket` e `ambiente_local_entrega_alvo_e_relogio`; dublês de cliente/relógio em `aplicacao` e `tests/sistema.rs`; `tests/cpsock.rs` para o login real em loopback.
- **Risco:** baixo — contrato sem transporte nem ambiente.

## `adaptador/cliente`, `adaptador/ambiente` e `adaptador/relatorio` (`B0`/`B3`/`B4`/`B5`)

- **Responsabilidade:** `ClienteHttp` implementa `PortaDeCliente` com HTTP/1.1 cru para `/health` e `/ready`; `ClienteCpsock` implementa `login` e `mover` com `INITCODE`, `AccountLogin`, `CharacterLogin`, `Action`, ofuscação e checksum estrito; `AmbienteLocal` implementa as portas de ambiente, relógio e saída; `relatorio::{texto,json}` formata relatórios e calcula o hash FNV-1a.
- **API:** `ClienteHttp::{novo, com_configuracao}(alvo: Alvo, ...)`; `ConfiguracaoHttp::{padrao, prazo_conexao, prazo_recebimento, prazo_total, limite_corpo}` (padrões: 500 ms de conexão, 500 ms de recebimento, 1 s total, 64 KiB de corpo; cabeçalho de resposta até 16 KiB); `ClienteCpsock::novo(alvo: Alvo)`; `AmbienteLocal::novo(alvo: Alvo)`; `adaptador::relatorio::texto::{formatar, formatar_login, formatar_movimento, hash}`; `adaptador::relatorio::json::{formatar(&RelatorioCarga), hash(&RelatorioCarga)}`.
- **Invariantes:** o cliente HTTP tem prazo de conexão, prazo de recebimento por bloco e prazo total configuráveis; o corpo é contado em streaming contra `limite_corpo` e nunca acumulado acima do teto; `Content-Length` acima do teto é recusado antes do corpo; cabeçalho incompleto ou corpo menor que `Content-Length` viram `ErroHttp::Leitura`; falhas de prazo/limite viram `ErroHttp` tipificado e o relatório recebe `Display` estável; o cliente CPSock tem prazo total único para conexão, escrita e leitura, com tempo restante renovado a cada bloco, e resposta em conta-gotas ou atraso entre fases vira `prazo total esgotado`; credenciais longas são recusadas antes do socket e nenhuma senha aparece em erro ou relatório; resposta CPSock valida `Size`, ofuscação e checksum estrito; aceite é `CNFAccountLogin` de 2008 B e recusa é `AlreadyPlaying` header-only; `mover` valida `CNFCharacterLogin`, `CreateMob`, `CharacterLoginFail` e `Action` pelos tipos do protocolo, no mesmo socket recebe `CharacterLogin` (36 B), `CNFCharacterLogin` + `CreateMob` e `Action` com `ClientTick` ecoado, ou `CharacterLoginFail`; `AmbienteLocal` usa `Instant::now()` e saída padrão; relatório não carrega corpo/PII/conta/senha.
- **Depende de:** `porta`, `modelo`, `reporting`, `wyd-protocol` e `wyd-sim` (só hash).
- **Testes:** inline (`adaptador::cliente::http::testes` cobre rota/status, status inválido, limite de corpo e mensagem estável, `adaptador::cliente::cpsock::tests`, `adaptador::relatorio::{texto,json}::tests`); `tests/contrato.rs::ambiente_local_entrega_alvo_e_relogio` e `relatorio_fixo_tem_json_texto_e_hash_estaveis`; `tests/cpsock.rs` cobre aceite/recusa, campos longos, checksum inválido, `Size` fora da faixa, `CNFAccountLogin` curto, opcode inesperado, `AlreadyPlaying` com corpo, seleção recusada, corpo de seleção inválido, `ClientTick` divergente, login recusado no movimento, opcodes inesperados na seleção/passo e corpos inválidos de recusa/`CreateMob`/`Action` e prazo total em conta-gotas/entre fases; `tests/jogo.rs` cobre login e movimento contra o adaptador real do `wyd-server` em loopback e o caminho feliz da CLI `login`/`movimento`; `tests/sistema.rs` de QA, carga e convivência, incluindo corpo exatamente no limite e um byte acima, resposta atrasada (`PrazoRecebimento`), envio lento (`PrazoTotal`), prazo zero, cabeçalho incompleto e corpo menor que `Content-Length` (`Leitura`), mapeamento do prazo no relatório de QA.

## `aplicacao` (`B3`/`B5`)

- **Responsabilidade:** casos de uso de QA, carga, convivência, login e movimento; recebem cliente e relógio como portas; validam entrada antes do cliente, comparam o desfecho esperado e contabilizam falha isolada.
- **API:** `aplicacao::executar_cenario::{Resultado, executar, executar_qa}`; `aplicacao::executar_carga::executar`; `aplicacao::executar_convivencia::{Presenca, executar}`; `aplicacao::executar_login::executar`; `aplicacao::executar_movimento::executar`.
- **Invariantes:** não lê `std::env`, não formata JSON/texto, não abre socket; valida cenário/perfil antes do cliente; um bot que falha vira erro contabilizado sem derrubar o lote; login e movimento comparam o desfecho esperado, inclusive o `ClientTick`; sem credencial no relatório; sem `sleep` arbitrário.
- **Depende de:** `modelo`, `dominio`, `porta`.
- **Testes:** inline (`aplicacao::executar_carga::tests`, `executar_cenario::tests`, `executar_convivencia::tests`, `executar_login::tests`, `executar_movimento::tests`) com dublês; `tests/contrato.rs::carga_invalida_nao_abre_conexao` e `cenario_invalido_falha_antes_do_socket`; `tests/sistema.rs` com dublê; `tests/jogo.rs` contra servidor real em loopback.
- **Risco:** alto — é o nível mais alto da pirâmide atual.

## `bootstrap` (`B3`/`B5`)

- **Responsabilidade:** ler `WYD_BOTS_*` e argumentos, compor `ClienteHttp`/`ClienteCpsock` e `AmbienteLocal`, despachar `qa`, `carga`, `convivencia`, `login` e `movimento` e converter o veredito em `ExitCode`.
- **API:** `bootstrap::configuracao::{ALVO_PADRAO, alvo_do_ambiente, conexoes_do_ambiente, limite_p95_do_ambiente, credencial_do_ambiente}`; `bootstrap::jogo::{login, movimento}`; `bootstrap::processo::executar() -> ExitCode`.
- **Invariantes:** única camada que lê `std::env`; alvo inválido ou credencial ausente sai com `FAILURE` sem imprimir valor secreto; `qa` publica pela porta de saída; `carga` decide por `dominio::veredito::carga_aprovada`; `convivencia` decide por `convivencia_aprovada`; `login`/`movimento` decidem pelos vereditos puros e publicam relatório texto sem conta/senha; não contém regra de cenário nem formatação de relatório.
- **Depende de:** `aplicacao`, `porta`, `adaptador`, `dominio/veredito`, `modelo`, `reporting`.
- **Testes:** inline (`bootstrap::configuracao::tests`); `tests/sistema.rs::aplicacao_despacha_os_tres_cenarios`; `tests/jogo.rs` para login e movimento reais, inclusive pela CLI.
- **Risco:** médio — composição e código de saída da CLI.

## `reporting` (`B4`/`B5`)

- **Responsabilidade:** relatório agregado e estável de QA/carga/login/movimento, sem payload; `PassoQa` mora em `modelo/passo` e a aprovação em `dominio/veredito`; formato texto/JSON e hash moram em `adaptador/relatorio`.
- **API:** `PassoQa` (reexportado de `modelo/passo`), `RelatorioQa::passou`; `RelatorioCarga::{novo, erro_bps}`; `RelatorioLogin::passou`; `RelatorioMovimento::passou`.
- **Invariantes:** relatório vazio não divide por zero; `passou` delega ao veredito puro; nenhum formato ou hash no modelo; nenhum dado sensível (conta/senha) no relatório.
- **Depende de:** `modelo/passo` e `dominio/veredito`.
- **Testes:** inline (`reporting::tests`), `tests/contrato.rs::relatorio_tem_hash_estavel_e_sem_corpo` e `relatorio_fixo_tem_json_texto_e_hash_estaveis` (formato/hash pelos adaptadores).
- **Risco:** médio.

## `main` (CLI) (`B3`)

- **Responsabilidade:** ponto de entrada fino; delega a `bootstrap::processo::executar()`.
- **API:** comandos `qa`, `carga`, `convivencia`, `login` e `movimento <slot> <x> <y>`; variáveis `WYD_BOTS_ALVO`, `WYD_BOTS_CONEXOES`, `WYD_BOTS_P95_MS`, `WYD_BOTS_CONTA`, `WYD_BOTS_SENHA`.
- **Invariantes:** nenhuma leitura de ambiente, regra de cenário ou formatação em `main.rs`; a decisão final fica no domínio puro.
- **Depende de:** `bootstrap`.
- **Risco:** baixo.

## Guardas (`B6`)

- **Arquivo:** `tests/qualidade.rs` + `tests/qualidade/guardas.rs` (4 testes; alvo `qualidade` próprio, separado do alvo `contrato`, que fica com 11 testes).
- **Regras:** varre `src/` e prova em pasta sintética que `modelo`, `dominio`, `reporting`, `porta`, `aplicacao`, `adaptador`, `bootstrap`, `lib.rs` e `main.rs` só importam as camadas permitidas; `wyd_sim`/`wyd_protocol` ficam restritos a `adaptador/`; `main.rs` só usa `wyd_bots::bootstrap`; termos proibidos por camada (por exemplo `std::` em `modelo`/`dominio`/`reporting`, `std::env` em `porta`/`aplicacao`/`adaptador`, `sqlx` em todas as camadas e rede/arquivo em `bootstrap`/`main.rs`) e teto de 300 linhas com reprovação pelo nome do módulo.
- **Provas:** `camadas_so_importam_para_dentro` e `nenhum_modulo_passou_de_300_linhas` leem `src/` (incluindo subpastas); `guarda_de_importacao_reprova_modulo_camada_e_dependencia` e `guarda_de_teto_reprova_pelo_nome_do_modulo` usam pasta temporária (300 aceito, 301 reprovado como `dominio/grande.rs (301 linhas)`), sem `sleep`; a prova sintética cobre `lib.rs`, `main.rs`, `sqlx` em `aplicacao`, `wyd_sim` fora de `adaptador/` e comentário com `#[cfg(test)]`.

## Matriz `B0` — cenário → sistema → expectativa

| Cenário | Sistema alvo | Entrada | Expectativa | Saída | Teste |
|---|---|---|---|---|---|
| `qa` / `CENARIO_PROCESSO` | `wyd-server` (HTTP de processo) | `Alvo`, dois passos (`/health`, `/ready`), `esperado = 200`, timeout | status `200` em cada passo; para no primeiro erro | `RelatorioQa` | `tests/sistema.rs::qa_do_processo_passa`, `qa_com_duble_usa_relogio_e_cliente_sem_socket`, inline |
| `carga` | `wyd-server` (`/health`) | `Alvo` + `PerfilCarga` validado; `WYD_BOTS_CONEXOES` | cada conexão 200 conta sucesso; conexão/timeout/outro status conta erro; P95/P50 reais | `RelatorioCarga` (JSON + hash) | `tests/sistema.rs::carga_mede_p95_e_taxa_de_erro`, `carga_isola_falha_de_um_bot_no_relatorio`, `carga_isola_falha_de_um_bot_com_duble`, inline |
| `convivencia` | `wyd-server` (`/health`) | `Alvo`, `clientes` (padrão 8, mínimo 1), timeout | todos os clientes saudáveis; falha conta em `falhos` | `Presenca { saudaveis, falhos }` | `tests/sistema.rs::convivencia_simultanea_nao_derruba_cliente`, `convivencia_conta_falha_isolada_por_cliente`, `convivencia_conta_falha_isolada_com_duble`, inline |
| `login` | `wyd-server` CPSock | `Alvo`, `WYD_BOTS_CONTA`/`WYD_BOTS_SENHA`, `CenarioLogin` | aceite (`CNFAccountLogin`) ou recusa (`AlreadyPlaying`); feliz, recusa e isolamento | `RelatorioLogin` (texto sem credencial) | `tests/jogo.rs::login_feliz_recusa_e_isolamento_contra_servidor_real`, `cli_login_e_movimento_passam_contra_servidor_real`, `cli_login_e_movimento_recusam_credencial_ausente_sem_expor_senha`, `tests/cpsock.rs`, inline |
| `movimento` | `wyd-server` CPSock | `Alvo`, credencial, `slot`, `tick`, destino, `CenarioMovimento` | seleção (`CNFCharacterLogin` + `CreateMob`) e `Action` com `ClientTick` ecoado; recusa `CharacterLoginFail`; feliz, recusa e isolamento | `RelatorioMovimento` (texto sem credencial) | `tests/jogo.rs::movimento_feliz_recusa_e_isolamento_contra_servidor_real`, `cli_login_e_movimento_passam_contra_servidor_real`, `cli_movimento_recusa_argumentos_invalidos_sem_expor_senha`, inline |
| combate / skill / item / trade / quest / morte / canal | `wyd-server` sem contrato CPSock para essas famílias | — | `H` (`LBOT-05`); não inventar teste | — | `LBOT-05` |

**Carga atual medida:** perfil de referência de 32 conexões, 2 s e timeout de 1 s; o teste de sistema abre
8 conexões reais em loopback; nenhum valor de produção é prometido. O job noturno e o cenário real de
100 bots por runner ainda dependem do servidor no Compose e da carga de fio (`LBOT-03`); login e
movimento já têm cenário real em loopback (`B5`).

## Árvore de código e de teste

```text
crates/wyd-bots/src/
├── lib.rs
├── main.rs
├── adaptador/
│   ├── mod.rs
│   ├── ambiente/
│   │   ├── mod.rs
│   │   └── local.rs
│   ├── cliente/
│   │   ├── mod.rs
│   │   ├── cpsock.rs
│   │   ├── cpsock/
│   │   │   └── prazo.rs
│   │   └── http.rs
│   └── relatorio/
│       ├── mod.rs
│       ├── json.rs
│       └── texto.rs
├── aplicacao/
│   ├── mod.rs
│   ├── executar_carga.rs
│   ├── executar_cenario.rs
│   ├── executar_convivencia.rs
│   ├── executar_login.rs
│   └── executar_movimento.rs
├── bootstrap/
│   ├── mod.rs
│   ├── configuracao.rs
│   ├── jogo.rs
│   └── processo.rs
├── dominio/
│   ├── mod.rs
│   ├── invariantes.rs
│   └── veredito.rs
├── modelo/
│   ├── mod.rs
│   ├── cenario.rs
│   ├── expectativa.rs
│   └── passo.rs
├── porta/
│   ├── mod.rs
│   ├── ambiente.rs
│   ├── cliente_cpsock.rs
│   ├── cliente_jogo.rs
│   ├── relogio.rs
│   └── saida_relatorio.rs
└── reporting/mod.rs
crates/wyd-bots/tests/
├── contrato.rs
├── qualidade/guardas.rs
├── cpsock.rs
├── jogo.rs
├── jogo/suporte.rs
└── sistema.rs
```

*Página de arquitetura. As unidades existem em `crates/wyd-bots/src/` (37 `.rs`, 2719 linhas; 43 com os testes, incluindo a fixture `tests/jogo/suporte.rs`; 6 `.rs` de teste com 2120 linhas; 41 funções públicas; 33 blocos `#[test]` em `src/`; 4 alvos `contrato`/`cpsock`/`jogo`/`sistema` e 79 testes verdes no crate); login e
movimento estão provados em loopback contra o CPSock real (`B4`/`B5`), as famílias sem contrato ficam `H` em
`LBOT-05`, a carga de fio continua bloqueada como medição (`LBOT-03`) e o plano `B0`–`B6` está concluído.*
