> Pergunta: "quais unidades de código o `wyd-bots` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-bots`
> Dono: equipe do wyd-bots

**Estado:** implementado em 2026-12-15 (`B0`/`B1`/`B2` aplicadas: `environment` virou porta + adaptador local; `modelo/` e `dominio/` puros sem rede; contrato e sistema com 35 testes verdes).

## `modelo` e `dominio` (`B2`)

- **Responsabilidade:** `modelo/{cenario,passo,expectativa}` guarda cenário, perfil de carga, passo esperado/observado, expectativa e `CENARIO_PROCESSO`; `dominio/{veredito,invariantes}` avalia QA, carga e convivência e valida perfis/cenários.
- **API:** `modelo::cenario::{Cenario, PerfilCarga}`; `modelo::passo::{Passo, PassoQa, CENARIO_PROCESSO}`; `modelo::expectativa::Expectativa`; `dominio::veredito::{expectativa_cumprida, qa_passou, carga_aprovada, convivencia_aprovada}`; `dominio::invariantes::{validar_cenario, validar_convivencia}` e `PerfilCarga::validar`.
- **Invariantes:** sem `TcpStream`, `std::net`, `Instant`, `std::env`, `std::thread` ou Tokio; validação e veredito são funções puras; nenhum dado sensível entra no modelo.
- **Depende de:** nenhum.
- **Testes:** inline (`dominio::veredito::tests`, `dominio::invariantes::tests`) e `config::tests`.
- **Risco:** alto — invariantes e veredito decidem aprovação.

## `qa_bot`

- **Responsabilidade:** QA de processo contra `/health` e `/ready` do `wyd-server`.
- **API:** `Passo { rota, esperado }` e `CENARIO_PROCESSO` (reexportados de `modelo/passo`); `executar(alvo: Alvo, passos: &[Passo], timeout: Duration) -> RelatorioQa`.
- **Invariantes:** para no primeiro erro; status diferente do esperado reprova; fala HTTP cru, não CPSock; não afirma login nem entrada em cena.
- **Depende de:** `modelo/passo`, `config`, `reporting`.
- **Testes:** inline (`qa_bot::tests`), `tests/sistema.rs::qa_do_processo_passa`, `qa_para_no_primeiro_erro_com_status_e_sem_falha` e `qa_sem_servidor_falha_com_obtido_none`.
- **Risco:** alto — é o nível mais alto da pirâmide atual.

## `load_bot`

- **Responsabilidade:** carga concorrente com N conexões e P50/P95 reais.
- **API:** `executar(alvo: Alvo, perfil: PerfilCarga) -> Result<RelatorioCarga, String>`.
- **Invariantes:** valida o perfil antes de abrir socket; barreira sincroniza as threads; status 200 conta sucesso, resto/timeout/conexão conta erro; sem `sleep` arbitrário.
- **Depende de:** `config`, `reporting`.
- **Testes:** inline (`load_bot::tests`), `tests/sistema.rs::carga_mede_p95_e_taxa_de_erro` e `carga_isola_falha_de_um_bot_no_relatorio`.
- **Risco:** alto — medição, não promessa.

## `coexistence_bot`

- **Responsabilidade:** presença sintética simultânea contra `/health`.
- **API:** `Presenca { saudaveis, falhos }`; `executar(alvo: Alvo, clientes: usize, timeout: Duration) -> Presenca`.
- **Invariantes:** `clientes` mínimo 1; barreira de partida; sem estado global entre execuções.
- **Depende de:** `config`.
- **Testes:** inline (`coexistence_bot::tests`), `tests/sistema.rs::convivencia_simultanea_nao_derruba_cliente` e `convivencia_conta_falha_isolada_por_cliente`.
- **Risco:** médio.

## `scenario_runner`

- **Responsabilidade:** despachar o cenário pedido e validar a entrada antes do socket.
- **API:** `Cenario::{Qa, Carga, Convivencia}` (reexportado de `modelo/cenario`); `executar(cenario, alvo)` (ver `src/scenario_runner/mod.rs`).
- **Invariantes:** carga inválida falha na validação pura; cenário inválido falha antes do socket.
- **Depende de:** `modelo/cenario`, `dominio/invariantes`, `qa_bot`, `load_bot`, `coexistence_bot`, `config`.
- **Testes:** inline (`scenario_runner::tests`), `tests/contrato.rs` (cenário inválido antes do socket) e `tests/sistema.rs::scenario_runner_despacha_os_tres_cenarios`.
- **Risco:** médio.

## `config`

- **Responsabilidade:** alvo TCP e perfil de carga tipados e validados; `PerfilCarga` mora em `modelo/cenario` e a validação pura em `dominio/invariantes`.
- **API:** `Alvo::{local, parse}`; `PerfilCarga::{referencia, validar}` (reexportado de `modelo/cenario`).
- **Invariantes:** `conexoes` em `1..=1024`, `duracao_ms` em `1..=60000`, `timeout_ms` em `1..=30000`; nenhum segredo em configuração.
- **Depende de:** `modelo/cenario`, `dominio/invariantes`.
- **Testes:** inline (`config::tests`), `tests/contrato.rs::perfil_e_alvo_sao_validados_antes_do_socket` e `limites_do_perfil_sao_fechados_nas_bordas`.
- **Risco:** baixo.

## `porta/ambiente` e `adaptador/ambiente/local`

- **Responsabilidade:** porta de ambiente (alvo, relógio e saída) e adaptador local (`B0`).
- **API:** `PortaDeAmbiente::{alvo, agora, escrever}`; `AmbienteLocal::novo(alvo: Alvo)`.
- **Invariantes:** a porta não conhece processo, socket nem terminal; o adaptador local usa alvo validado, `Instant::now()` e saída padrão; `main::cenario_qa` já consome a porta.
- **Depende de:** `config`.
- **Testes:** `tests/contrato.rs::ambiente_local_entrega_alvo_e_relogio`.
- **Fonte:** decisão do dono de 2026-12-14 (plano §8.1, opção A).
- **Risco:** baixo — o dublê de cliente chega na `B3`.

## `reporting`

- **Responsabilidade:** relatório agregado e estável de QA/carga, sem payload; `PassoQa` mora em `modelo/passo` e a aprovação em `dominio/veredito`.
- **API:** `PassoQa` (reexportado de `modelo/passo`), `RelatorioQa::{passou, texto}`; `RelatorioCarga::{novo, hash, json}`.
- **Invariantes:** hash FNV-1a estável via `wyd-sim`; JSON sem campo `corpo`/PII; relatório vazio não divide por zero; `passou` delega a `qa_passou`.
- **Depende de:** `modelo/passo`, `dominio/veredito`, `wyd-sim` (só `hash::fnv1a`).
- **Testes:** inline (`reporting::tests`), `tests/contrato.rs::relatorio_tem_hash_estavel_e_sem_corpo` e `relatorio_fixo_tem_json_texto_e_hash_estaveis`.
- **Risco:** médio.

## `main` (CLI)

- **Responsabilidade:** CLI fina para `qa`, `carga` e `convivencia`.
- **API:** comandos `qa`, `carga`, `convivencia`; variáveis `WYD_BOTS_ALVO`, `WYD_BOTS_CONEXOES`, `WYD_BOTS_P95_MS`.
- **Invariantes:** alvo inválido sai com `FAILURE`; `qa` usa `AmbienteLocal`; `carga` decide por `dominio::veredito::carga_aprovada` (p95 dentro do limite e zero erros); `convivencia` decide por `convivencia_aprovada`.
- **Depende de:** todos os módulos públicos, com a decisão final no domínio puro.
- **Dívida aberta:** `main.rs` ainda lê `std::env` diretamente; o plano §7 destina essa leitura ao bootstrap (`B3`/`B6`).
- **Risco:** baixo.

## Matriz `B0` — cenário → sistema → expectativa

| Cenário | Sistema alvo | Entrada | Expectativa | Saída | Teste |
|---|---|---|---|---|---|
| `qa` / `CENARIO_PROCESSO` | `wyd-server` (HTTP de processo) | `Alvo`, dois passos (`/health`, `/ready`), `esperado = 200`, timeout | status `200` em cada passo; para no primeiro erro | `RelatorioQa` | `tests/sistema.rs::qa_do_processo_passa`, inline |
| `carga` | `wyd-server` (`/health`) | `Alvo` + `PerfilCarga` validado; `WYD_BOTS_CONEXOES` | cada conexão 200 conta sucesso; conexão/timeout/outro status conta erro; P95/P50 reais | `RelatorioCarga` (JSON + hash) | `tests/sistema.rs::carga_mede_p95_e_taxa_de_erro`, `carga_isola_falha_de_um_bot_no_relatorio`, inline |
| `convivencia` | `wyd-server` (`/health`) | `Alvo`, `clientes` (padrão 8, mínimo 1), timeout | todos os clientes saudáveis; falha conta em `falhos` | `Presenca { saudaveis, falhos }` | `tests/sistema.rs::convivencia_simultanea_nao_derruba_cliente`, `convivencia_conta_falha_isolada_por_cliente`, inline |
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
│   └── ambiente/
│       ├── mod.rs
│       └── local.rs
├── porta/
│   ├── mod.rs
│   └── ambiente.rs
├── modelo/
│   ├── mod.rs
│   ├── cenario.rs
│   ├── expectativa.rs
│   └── passo.rs
├── dominio/
│   ├── mod.rs
│   ├── invariantes.rs
│   └── veredito.rs
├── coexistence_bot/mod.rs
├── config/mod.rs
├── load_bot/mod.rs
├── qa_bot/mod.rs
├── reporting/mod.rs
└── scenario_runner/mod.rs
crates/wyd-bots/tests/
├── contrato.rs
└── sistema.rs
```

*Página de arquitetura. As unidades existem em `crates/wyd-bots/src/` (20 `.rs`, 22 funções públicas,
20 blocos `#[test]` em `src/`, 2 alvos `contrato`/`sistema` e 35 testes verdes no crate); carga de fio
continua bloqueada por `LPRT-03`/EPROD.*
