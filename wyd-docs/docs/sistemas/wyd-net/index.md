> Pergunta: "o que o `wyd-net` é hoje, o que a conexão decide e o que ainda falta medir?"
> Público: Desenvolvedor novo, arquitetura e operação
> Dono: equipe do wyd-net

**Estado:** vigente (2026-12-18). F1–F4 implementadas e `N0`/`N1`/`N2`/`N3`/`N4`/`N5` aplicadas; `LNET-01` foi **medida e fechada em 2026-12-17** em loopback no Compose (valores e método em `planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2); a `N3` congelou o perfil medido em `modelo/perfil.rs`, criou `porta/` e `aplicacao/` e aplicou admissão, taxa e prazos ao listener CPSock do `wyd-server` com recusa tipada (`MotivoDeRecusa`) e métricas por motivo (verificação em loopback na §4.6.3); a `N4` criou `adaptador/tokio` (TCP, tasks e timeouts sem duplicar regra de perfil) e o listener CPSock passou a consumi-lo, com verificação em loopback na §4.6.4; a `N5` fechou em 2026-12-17 com `tests/qualidade/guardas.rs` (5 testes) e `tests/qualidade/guardas/regras.rs` guardando a fronteira de importação/camadas, o `tokio` de produção confinado a `adaptador/tokio` e o teto de 300 linhas em `src/`. A revisão da `N4` (2026-12-18) corrigiu o prazo total do handshake (bytes durante o handshake não renovam `TimeoutHandshake`), adicionou testes de handshake lento e de serialização de escritores concorrentes, reordenou a criação de runtime/listener no listener CPSock, trocou `key_word` para `Acquire`/`Release`, aplicou o prazo ocioso medido à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever` e cobriu EOF prematuro em `ler_exato`; a revisão da escrita (2026-12-18) eliminou a isenção das primitivas cruas, inclusive na sonda (`sondar`/`sondar_caminho` via `Transporte` com `timeout_handshake_ms`; `cargo check -p wyd-net -p wyd-server -p wyd-admin --all-targets` = 0): `Transporte::escrever_com_timeout(dados, prazo)` é a única escrita na porta, o primitivo único `escrever_na_metade_com_prazo` concentra timeout e `Shutdown::Both` para `ConexaoTokio::escrever(dados, prazo)` e `EscritorTokio`, `ConexaoTokio::escritor` passou a `pub(crate)` (o escritor público nasce só em `ConexaoDeRede` com o prazo ocioso do perfil), `EscritorTokio::escrever_com_limite` usa `min(prazo_ocioso, limite)` e `SessaoDeRede::escrever` deriva o prazo restante da fase; com testes reais de caminho bloqueado (prazo de 50 ms, falha em <1 s, cliente com espera máxima de 2 s) e três testes de escrita em `tests/rede.rs`; a suíte tem 78 testes verdes (10 em `tests/rede.rs`), `tests/` tem 7 `.rs`/2679 linhas, `src/` tem 35 `.rs`/2775 linhas/89 funções públicas (maior `adaptador/tokio/servidor.rs`, 273), a cobertura `llvm-cov` remedida em 2026-12-19 é 91,12% linhas/91,54% regiões/91,77% funções (medição de 2026-12-17: 89,03% linhas/89,77% regiões); a revisão da `N3` (2026-12-17) fechou o recuo de aceite do listener CPSock (50 ms–1 s, logado e com recuperação testada), a prova em socket real de liberação de vaga/cota e reduziu `ConexoesPorIp` a fachada de `RegistroDeConexoes`, com aliases de timeout derivados de `PerfilDeRede`; `cpsock/testes_rede.rs` tem 10 testes. O plano de camadas `N0`–`N5` está concluído e não há próximo item executável desbloqueado na fila.

O `wyd-net` é o **transporte TCP do CPSock**: aceita a conexão, mantém o socket, entrega ao codec do
`wyd-protocol` o buffer daquela conexão e devolve ao `wyd-core` a mensagem já tipada. Ele decide o que
acontece com a **conexão** — timeout, limite, ordem e reação a erro — e não decide o que a mensagem
significa.

## 1. O que existe hoje

| Medida | Valor | Como foi medido |
|---|---:|---|
| Páginas de documentação (site + planejamento) | 9 | `find wyd-docs/docs/sistemas/wyd-net planejamento-0.1.0/wyd-net/docs -name '*.md'` (2026-12-15) |
| Arquivos `.rs` | 35 | `find crates/wyd-net/src -name '*.rs'` (2026-12-18) |
| Funções públicas | 89 | `grep -rho 'pub fn ' crates/wyd-net/src \| wc -l` (2026-12-18) |
| Alvos de teste com arquivo | 6 (`adaptador_tokio`, `carga`, `guardas`, `integracao`, `rede`, `sessao`) + `tests/qualidade/guardas/regras.rs` | `find crates/wyd-net/tests -name '*.rs'` (2026-12-17) |
| Testes verdes no crate | 78 (29 lib, 17 `adaptador_tokio`, 1 carga, 5 guardas, 12 integração, 10 rede, 4 sessão) | `cargo test -p wyd-net` (2026-12-18) |
| Requisitos propostos (`RF`/`RNF`) | 8 / 6 | `planejamento-0.1.0/wyd-net/docs/specs/requisitos.md` |
| Fatias de roadmap | 5 (`F0`–`F4`), entregues | GitHub; as páginas de fatia saíram |
| Lacunas | 4: 4 fechadas, 0 bloqueadas (2026-12-17) | `planejamento-0.1.0/wyd-net/lacunas.md` §1 |

Os 35 arquivos `.rs` em `src/` separam `modelo/` (identidade, limite e perfil medido de `LNET-01`),
`dominio/` (sessão, taxa e pressão puros, sem Tokio), `porta/` (transporte, relógio e métricas),
`aplicacao/` (aceitar conexão, manter sessão e drenar saída), `adaptador/tokio/` (TCP, runtime,
relógio, sonda e fachada síncrona `ConexaoDeRede`), `validacao/quadro` e os módulos históricos
(`transport`, `session`, `protocol_bridge`, `validation`, `backpressure`, `rate_limit`, `error`,
`observability`, `probe`), com `session`, `validation`, `backpressure` e `rate_limit` como
compatibilidade por `pub use`; `transport` e `probe` reexportam `adaptador/tokio`. `reconnect` e `routing`
foram removidos na `N0`: a reconexão volta com a sessão de jogo quando houver consumidor/contrato (a `N4`
não a reintroduziu) e o roteamento pertence ao `wyd-server`. A `N3` congelou o perfil medido
(`taxa_por_segundo=486`, `rajada=493`, tetos 10/10, timeouts 10 s/120 s), criou as portas e os casos de
uso, substituiu o limite genérico por `Erro::Recusa { motivo, maximo }` + `MotivoDeRecusa` e aplicou
admissão, taxa e prazos ao listener CPSock do `wyd-server`, com contadores
`wyd_net_rejections_by_reason_total{reason=...}` no `/metrics`; o HTTP `/health` fica fora desse teto
para preservar o job `bots_carga` (64 conexões). A `N4` colocou TCP, tasks e timeouts em
`adaptador/tokio/{mod,servidor,cliente,relogio,sonda,conexao}.rs` (`ListenerTokio`, `ConexaoTokio`,
`RuntimeTokio`, `EscritorTokio`, `ConexaoDeRede`, `RelogioTokio`, `conectar`/`conectar_com_prazo` e a
sonda), sem classificar admissão, taxa ou prazo fora do perfil/aplicação; o listener CPSock do
`wyd-server` consome esse adaptador e `tokio` de produção do crate fica confinado a `adaptador/tokio`.
A `N5` fechou em 2026-12-17 com `tests/qualidade/guardas.rs` (5 testes) e `tests/qualidade/guardas/regras.rs`: a varredura real
prova que `src/` não importa fora das camadas, que `tokio` de produção só existe em `adaptador/tokio` e que
nenhum dos 35 `.rs` passa de 300 linhas (maior `adaptador/tokio/servidor.rs`, 273); árvore sintética prova reprovação
pelo caminho/linha e 300 aceito/301–302 reprovados. A suíte tem 78 testes verdes e a verificação pós-`N4` em loopback (bots, `TooManyTotal`,
`TimeoutHandshake`/`TimeoutIdle` e escada HTTP sem erros) está na §4.6.4. Não há listener de produção
dentro do crate: o listener CPSock real mora no `wyd-server`, e o handshake de fio segue sem golden de
captura (`LPRT-03`/`LPRT-06` fechadas como decisão de escopo/registro em 2026-12-16).

## 2. Decidido × aberto

**Decidido** (`V`, com data): o build-alvo **7662** é imposto no handshake, com erro tipado para build não
suportado; uma sessão viva por conta, com a segunda conexão recusada
(`LNET-03`, `R6`/`D9`); a classificação do erro é do codec e a reação é da conexão (`LPRT-13`);
mensagem cruza tipada, sem offset cru (`LPRT-18`); a política de limites é a **A** — balde por conexão,
teto por IP, teto por shard, timeouts e recusa contada por motivo (`ADR-NET-0001`); a observabilidade
expõe `/metrics` e log só de metadados. A matriz de limites atuais e os erros públicos estão em
[Componentes](arquitetura/componentes.md); a ordem FIFO por conexão é contrato do servidor/protocolo,
pois `routing` saiu do net na `N0`.

**Medido em 2026-12-17:** `LNET-01` fechou com a janela em loopback no Compose — handshake 10,085 s,
ocioso 120,769 s, taxa sustentada 486–493 req/s por conexão e par de saturação (1, 10) conexões em origem
única, 0 recusas (detalhe e método em
`planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2). A `N3` aplicou esse perfil
em `modelo/perfil.rs`, `porta/`, `aplicacao/` e no listener CPSock do `wyd-server`, com recusa tipada e
cobertura das unidades novas; a verificação pós-`N3` em loopback está na §4.6.3 (login CPSock aceito em
90 ms, 11ª conexão recusada com `TooManyTotal`, handshake ocioso fechado em 10,001 s com
`TimeoutHandshake`, carga HTTP sem regressão). A `N4` transportou a conexão pelo adaptador Tokio, com 63
testes verdes, cobertura `llvm-cov` remedida em 2026-12-19 em 91,12% de linhas/91,54% de regiões/91,77% de funções e verificação pós-`N4` na §4.6.4
(`login` aceito em 208 ms, 11ª conexão recusada com `TooManyTotal` em 0,001 s, handshake fechado em
10,003 s com `TimeoutHandshake`, sessão ociosa fechada em 120,012 s com `TimeoutIdle` e escada HTTP
1/10/25/50/100/200 sem erros). A `N5` fechou a guarda de importação/300 linhas em `tests/qualidade/guardas.rs` +
`tests/qualidade/guardas/regras.rs` (78 testes verdes no estado atual, 68 na `N5`, cobertura remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções) e concluiu
o plano `N0`–`N5`; não há próximo item executável desbloqueado na fila. A tabela completa dos contratos N1–N7, com direção,
garantia e dono, está na [referência de contratos](referencia/contratos.md).

## 3. Como ler

| Se você quer… | Leia |
|---|---|
| os contratos com protocolo, core, servidor e banco | [Referência de contratos](referencia/contratos.md) |
| as unidades de código, limites e erros | [Componentes](arquitetura/componentes.md) |
| rodar o crate, provar uma conexão e medir limites | [Guia de uso e teste](guia/uso-e-teste.md) |
| a política de limites decidida | [ADR-NET-0001](arquitetura/adr/adr-net-0001-politica-de-limites.md) |
| o que o `wyd-net` não faz e quem é dono | [Referência de contratos](referencia/contratos.md) §5 |

## 4. Planejamento (fora do site)

O dashboard é `planejamento-0.1.0/wyd-net/wyd-net-0.1.0.md`; requisitos em
`planejamento-0.1.0/wyd-net/docs/specs/requisitos.md`; plano (camadas, teste e transporte) em
`planejamento-0.1.0/wyd-net/docs/planos/reorganizacao-em-camadas.md`; lacunas em
`planejamento-0.1.0/wyd-net/lacunas.md`; decisões em
`planejamento-0.1.0/wyd-net/docs/proposta-decisoes-net.md`.

## 5. Mapa de páginas

### arquitetura

- [Componentes](arquitetura/componentes.md)

### arquitetura/adr

- [ADRs — `wyd-net`](arquitetura/adr/index.md)
- [ADR-NET-0001 — Política de limites](arquitetura/adr/adr-net-0001-politica-de-limites.md)

### referencia

- [Referência de contratos](referencia/contratos.md)

### guia

- [Guia de uso e teste](guia/uso-e-teste.md)
