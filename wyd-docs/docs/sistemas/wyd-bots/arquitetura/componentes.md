> Pergunta: "quais unidades de código o `wyd-bots` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-bots`
> Dono: equipe do wyd-bots

**Estado:** implementado em 2026-12-15 (`B0`/`B1`/`B2`/`B3` aplicadas: `environment` virou porta + adaptador local; `modelo/` e `dominio/` puros sem rede; portas de cliente, relógio e saída com `aplicacao/` e `bootstrap/`; `http` interno migrou para `adaptador/cliente/http`; contrato e sistema com 37 testes verdes).

## `modelo` e `dominio` (`B2`)

- **Responsabilidade:** `modelo/{cenario,passo,expectativa}` guarda cenário, perfil de carga, passo esperado/observado, expectativa e `CENARIO_PROCESSO`; `dominio/{veredito,invariantes}` avalia QA, carga e convivência e valida perfis/cenários.
- **API:** `modelo::cenario::{Cenario, PerfilCarga}`; `modelo::passo::{Passo, PassoQa, CENARIO_PROCESSO}`; `modelo::expectativa::Expectativa`; `dominio::veredito::{expectativa_cumprida, qa_passou, carga_aprovada, convivencia_aprovada}`; `dominio::invariantes::{validar_cenario, validar_convivencia}` e `PerfilCarga::validar`.
- **Invariantes:** sem `TcpStream`, `std::net`, `Instant`, `std::env`, `std::thread` ou Tokio; validação e veredito são funções puras; nenhum dado sensível entra no modelo.
- **Depende de:** nenhum.
- **Testes:** inline (`dominio::veredito::tests`, `dominio::invariantes::tests` e `bootstrap::configuracao::tests` para `PerfilCarga`).
- **Risco:** alto — invariantes e veredito decidem aprovação.

## `porta` (`B3`)

- **Responsabilidade:** contratos de cliente de jogo, relógio, saída de relatório e ambiente; `Alvo` TCP tipado e validado.
- **API:** `porta::ambiente::{Alvo, PortaDeAmbiente}` (`Alvo::{local, parse}`; `PortaDeAmbiente::{alvo}` estende `PortaDeRelogio + PortaDeSaidaRelatorio`); `porta::cliente_jogo::PortaDeCliente::status(&self, rota, timeout) -> Result<u16, String>`; `porta::relogio::PortaDeRelogio::agora() -> Instant`; `porta::saida_relatorio::PortaDeSaidaRelatorio::escrever(&self, texto: &str)`.
- **Invariantes:** nenhuma porta conhece CPSock, processo, filesystem ou terminal; `Alvo` valida endereço; `PerfilCarga` mora em `modelo/cenario`; nenhum segredo em configuração.
- **Depende de:** nenhum módulo de produção da crate.
- **Testes:** inline (`porta::ambiente::tests`), `tests/contrato.rs::perfil_e_alvo_sao_validados_antes_do_socket` e `ambiente_local_entrega_alvo_e_relogio`; dublês de cliente/relógio em `aplicacao` e `tests/sistema.rs`.
- **Risco:** baixo — contrato sem transporte nem ambiente.

## `adaptador/cliente/http` e `adaptador/ambiente/local` (`B0`/`B3`)

- **Responsabilidade:** `ClienteHttp` implementa `PortaDeCliente` com HTTP/1.1 cru para `/health` e `/ready`; `AmbienteLocal` implementa as portas de ambiente, relógio e saída.
- **API:** `ClienteHttp::novo(alvo: Alvo)`; `AmbienteLocal::novo(alvo: Alvo)`; helpers internos `requisitar(alvo, rota, host, timeout) -> Result<String, String>` e `status(resposta) -> Result<u16, String>`.
- **Invariantes:** conecta com prazo de conexão, leitura e escrita; devolve ou descarta a resposta bruta sem guardar payload; status ausente ou inválido vira erro em texto; `AmbienteLocal` usa `Instant::now()` e saída padrão; nenhum CPSock.
- **Depende de:** `porta`.
- **Testes:** inline (`adaptador::cliente::http::tests`) cobrindo rota/host enviados e status 200, vazio, sem status e inválido; `tests/contrato.rs::ambiente_local_entrega_alvo_e_relogio`; `tests/sistema.rs` de QA, carga e convivência em loopback.
- **Risco:** baixo — só transporte HTTP de processo e ambiente local.

## `aplicacao` (`B3`)

- **Responsabilidade:** casos de uso de QA, carga e convivência; recebem cliente e relógio como portas; validam entrada antes do cliente e contabilizam falha isolada.
- **API:** `aplicacao::executar_cenario::{Resultado, executar, executar_qa}`; `aplicacao::executar_carga::executar`; `aplicacao::executar_convivencia::{Presenca, executar}`.
- **Invariantes:** não lê `std::env`, não formata JSON/texto, não abre socket; valida cenário/perfil antes do cliente; um bot que falha vira erro contabilizado sem derrubar o lote; sem `sleep` arbitrário; barreira sincroniza as conexões.
- **Depende de:** `modelo`, `dominio`, `porta`.
- **Testes:** inline (`aplicacao::executar_carga::tests`, `executar_cenario::tests`, `executar_convivencia::tests`) com dublês; `tests/contrato.rs::carga_invalida_nao_abre_conexao` e `cenario_invalido_falha_antes_do_socket`; `tests/sistema.rs::qa_com_duble_usa_relogio_e_cliente_sem_socket`, `carga_isola_falha_de_um_bot_com_duble` e `convivencia_conta_falha_isolada_com_duble`; loopback de QA, carga e convivência.
- **Risco:** alto — é o nível mais alto da pirâmide atual.

## `bootstrap` (`B3`)

- **Responsabilidade:** ler `WYD_BOTS_*` e argumentos, compor `ClienteHttp` e `AmbienteLocal`, despachar `qa`, `carga` e `convivencia` e converter o veredito em `ExitCode`.
- **API:** `bootstrap::configuracao::{ALVO_PADRAO, alvo_do_ambiente, conexoes_do_ambiente, limite_p95_do_ambiente}`; `bootstrap::processo::executar() -> ExitCode`.
- **Invariantes:** única camada que lê `std::env`; alvo inválido sai com `FAILURE`; `qa` publica pela porta de saída; `carga` decide por `dominio::veredito::carga_aprovada` (p95 dentro do limite e zero erros); `convivencia` decide por `convivencia_aprovada`; não contém regra de cenário nem formatação de relatório.
- **Depende de:** `aplicacao`, `porta`, `adaptador`, `dominio/veredito`, `modelo`, `reporting`.
- **Testes:** inline (`bootstrap::configuracao::tests`); `tests/sistema.rs::aplicacao_despacha_os_tres_cenarios`; contrato de perfil/alvo.
- **Risco:** médio — composição e código de saída da CLI.

## `reporting` (migração de formato na `B4`)

- **Responsabilidade:** relatório agregado e estável de QA/carga, sem payload; `PassoQa` mora em `modelo/passo` e a aprovação em `dominio/veredito`. O formato texto/JSON ainda mora aqui até a `B4` criar `adaptador/relatorio/texto`.
- **API:** `PassoQa` (reexportado de `modelo/passo`), `RelatorioQa::{passou, texto}`; `RelatorioCarga::{novo, hash, json}`.
- **Invariantes:** hash FNV-1a estável via `wyd-sim`; JSON sem campo `corpo`/PII; relatório vazio não divide por zero; `passou` delega a `qa_passou`.
- **Depende de:** `modelo/passo`, `dominio/veredito`, `wyd-sim` (só `hash::fnv1a`).
- **Testes:** inline (`reporting::tests`), `tests/contrato.rs::relatorio_tem_hash_estavel_e_sem_corpo` e `relatorio_fixo_tem_json_texto_e_hash_estaveis`.
- **Risco:** médio.

## `main` (CLI) (`B3`)

- **Responsabilidade:** ponto de entrada fino; delega a `bootstrap::processo::executar()`.
- **API:** comandos `qa`, `carga`, `convivencia`; variáveis `WYD_BOTS_ALVO`, `WYD_BOTS_CONEXOES`, `WYD_BOTS_P95_MS`.
- **Invariantes:** nenhuma leitura de ambiente, regra de cenário ou formatação em `main.rs`; a decisão final fica no domínio puro.
- **Depende de:** `bootstrap`.
- **Risco:** baixo.

## Matriz `B0` — cenário → sistema → expectativa

| Cenário | Sistema alvo | Entrada | Expectativa | Saída | Teste |
|---|---|---|---|---|---|
| `qa` / `CENARIO_PROCESSO` | `wyd-server` (HTTP de processo) | `Alvo`, dois passos (`/health`, `/ready`), `esperado = 200`, timeout | status `200` em cada passo; para no primeiro erro | `RelatorioQa` | `tests/sistema.rs::qa_do_processo_passa`, `qa_com_duble_usa_relogio_e_cliente_sem_socket`, inline |
| `carga` | `wyd-server` (`/health`) | `Alvo` + `PerfilCarga` validado; `WYD_BOTS_CONEXOES` | cada conexão 200 conta sucesso; conexão/timeout/outro status conta erro; P95/P50 reais | `RelatorioCarga` (JSON + hash) | `tests/sistema.rs::carga_mede_p95_e_taxa_de_erro`, `carga_isola_falha_de_um_bot_no_relatorio`, `carga_isola_falha_de_um_bot_com_duble`, inline |
| `convivencia` | `wyd-server` (`/health`) | `Alvo`, `clientes` (padrão 8, mínimo 1), timeout | todos os clientes saudáveis; falha conta em `falhos` | `Presenca { saudaveis, falhos }` | `tests/sistema.rs::convivencia_simultanea_nao_derruba_cliente`, `convivencia_conta_falha_isolada_por_cliente`, `convivencia_conta_falha_isolada_com_duble`, inline |
| login / cena / combate / skill / item / trade / quest | `wyd-server` CPSock | `H` — handshake não existe (`LPRT-03`/EPROD) | `H` — expectativa depende do contrato do fio | não implementado | `H` — entra na `B5` |

**Carga atual medida:** perfil de referência de 32 conexões, 2 s e timeout de 1 s; o teste de sistema abre
8 conexões reais em loopback; nenhum valor de produção é prometido. O job noturno e o cenário real de
100 bots por runner dependem da `B4`/`B5` e do Compose.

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
│   └── cliente/
│       ├── mod.rs
│       └── http.rs
├── aplicacao/
│   ├── mod.rs
│   ├── executar_carga.rs
│   ├── executar_cenario.rs
│   └── executar_convivencia.rs
├── bootstrap/
│   ├── mod.rs
│   ├── configuracao.rs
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
│   ├── cliente_jogo.rs
│   ├── relogio.rs
│   └── saida_relatorio.rs
└── reporting/mod.rs
crates/wyd-bots/tests/
├── contrato.rs
└── sistema.rs
```

*Página de arquitetura. As unidades existem em `crates/wyd-bots/src/` (27 `.rs`, 29 com os testes, 27 funções públicas,
19 blocos `#[test]` em `src/`, 2 alvos `contrato`/`sistema` e 37 testes verdes no crate); carga de fio
continua bloqueada por `LPRT-03`/EPROD.*
