> Pergunta: "em que estado está o `wyd-net` hoje e o que resta depois de fechar `N0`–`N5`?"
> Público: desenvolvimento, arquitetura e QA do `wyd-net`
> Dono: equipe do `wyd-net`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`lacunas.md`](lacunas.md); [`requisitos.md`](docs/specs/requisitos.md); [`proposta-decisoes-net.md`](docs/proposta-decisoes-net.md); `crates/wyd-net/`
> Revisado em: 2026-12-18

**Estado:** execução. As fatias `F1`–`F4` foram entregues em **2026-12-04**: transporte Tokio, sessão
única, limites, backpressure e métricas. O plano de camadas foi aceito em 2026-12-15 e as fases `N0`,
`N1` e `N2` foram aplicadas no mesmo dia (`reconnect`/`routing` removidos, `modelo/` e `dominio/{sessao,taxa,pressao}`
puros sem Tokio). Em **2026-12-17** a janela de medição `LNET-01` foi executada em loopback no Compose
(`../wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2): handshake 10,085 s, ocioso 120,769 s, taxa
486–493 req/s por conexão, saturação no par (1, 10) conexões em origem única e 0 recusas na medição. A
`N3` foi aplicada em 2026-12-17: `modelo/perfil.rs` congela o perfil medido, `porta/` e `aplicacao/` foram
criados, `Erro::Recusa` + `MotivoDeRecusa` identificam a recusa e o listener CPSock do `wyd-server`
aplica admissão, taxa e prazos com métricas por motivo. A `N4` foi aplicada em 2026-12-17:
`adaptador/mod.rs` e `adaptador/tokio/{mod,servidor,cliente,relogio,sonda,conexao}.rs` concentram TCP,
tasks e timeouts, `transport`/`probe` reexportam e o listener CPSock consome `ListenerTokio`/`ConexaoDeRede`
sobre o perfil medido, sem duplicar regra. A `N5` foi fechada em 2026-12-17: `tests/guardas.rs` (5 testes)
e `tests/guardas/regras.rs` provam a fronteira de importação/camadas, o confinamento do `tokio` em
`adaptador/tokio` e o teto de 300 linhas em `src/`. A revisão da `N4` (2026-12-18) corrigiu o prazo total
do handshake (bytes recebidos durante o handshake não renovam mais `TimeoutHandshake`), adicionou testes de
handshake lento e de serialização de escritores concorrentes, reordenou a criação de runtime/listener no
listener CPSock, trocou `key_word` para `Acquire`/`Release`, aplicou o prazo ocioso medido à escrita do
`EscritorTokio` e de `ConexaoDeRede::escrever` e cobriu EOF prematuro em `ler_exato`; a revisão da escrita
(2026-12-18) eliminou a isenção das primitivas cruas com `Transporte::escrever_com_timeout` como única escrita
na porta, o primitivo único `escrever_na_metade_com_prazo` compartilhado por `ConexaoTokio::escrever(dados, prazo)`
e `EscritorTokio`, `ConexaoTokio::escritor` interno (`pub(crate)`) e `SessaoDeRede::escrever` com prazo restante
da fase do perfil; `EscritorTokio::escrever_com_limite` usa `min(prazo_ocioso, limite)`, com testes reais de
caminho bloqueado (cliente espera no máximo 2 s; escrita de 50 ms falha em <1 s); a sonda (`sondar`/`sondar_caminho`) usa `Transporte::escrever_com_timeout`/`ler_com_timeout` com `PerfilDeRede::medido().timeout_handshake_ms`, e os testes da sonda e de `tests/adaptador_tokio.rs` não usam escrita crua; `cargo check -p wyd-net -p wyd-server -p wyd-admin --all-targets` = 0; a suíte tem 78 testes
verdes (29 lib, 17 `adaptador_tokio`, 12 integração, 10 rede, 4 sessão, 1 carga), `src/` tem 35 `.rs`/2775
linhas/89 funções públicas (maior `adaptador/tokio/servidor.rs`, 273) e `tests/` tem 7 `.rs`/2673 linhas. A cobertura `llvm-cov` de 2026-12-17 (89,03% linhas/89,77% regiões) é a última medição e não foi
remedida após as revisões. A revisão da `N3` (2026-12-17) fechou o recuo de
aceite do listener CPSock (50 ms–1 s, logado e com recuperação testada), provou em socket real que
encerrar conexão devolve vaga total e cota por IP no limite configurado, reduziu `ConexoesPorIp` a fachada
de `RegistroDeConexoes` e documentou os aliases de timeout derivados de `PerfilDeRede`; `cpsock/testes_rede.rs`
tem 10 testes. O plano de camadas `N0`–`N5` está concluído e não há próximo item executável
desbloqueado na fila; o handshake de fio segue dependente de `LPRT-03`/captura.

## 1. Escopo

Transporte e sessão: separa política de sessão, caso de uso de conexão e adaptador Tokio, sem duplicar o
codec do `wyd-protocol`. Não decide regra de jogo e não escreve SQL.

## 2. O que existe

As medições de módulo, função pública, alvo de teste e bloco `#[test]` estão na §2 do
[`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) (`V`, 2026-12-18: 78 testes
verdes, 35 `.rs` em `src/`, 2775 linhas, 89 funções públicas, `tests/guardas.rs` com 5 testes de
fronteira e teto). Esta página não repete número.

## 3. Decisões do dono (2026-12-14)

| Decisão | Como fica |
|---|---|
| Camadas | `dominio`, `aplicacao`, `adaptadores`, `infra`, `bootstrap` |
| Fases | `N0`–`N5` |
| Piso de cobertura | 80% no ramo, lido do `lcov.info` |
| `LNET-01` | medida e fechada em 2026-12-17: janela com o server no Compose e os bots em loopback; valores em `medicoes-lnet-01-lbot-03.md` §4.6.2; a `N3` aplicou o perfil medido e o teste de recusa por motivo |
| Teto de arquivo | 300 linhas, com guarda |

## 4. O que falta

- **Aceite do plano**: concluído em 2026-12-15; `N0`, `N1` e `N2` executadas.
- **`N3` (fechada em 2026-12-17)**: portas e aplicação implementadas com o perfil medido (`PerfilDeRede::medido`) e aplicadas no listener CPSock do `wyd-server`, com recusa tipada e cobertura das unidades novas; evidência na §2 do plano, nos 50 testes verdes na `N3` (78 no estado atual após a revisão da escrita) e em `medicoes-lnet-01-lbot-03.md` §4.6.3.
- **`N4` (fechada em 2026-12-17)**: adaptador Tokio implementado em `adaptador/tokio` (TCP, tasks e timeouts; sem `tokio` de produção fora do adaptador), consumido pelo listener CPSock do `wyd-server`; 63 testes verdes na `N4` (78 no estado atual após a revisão da escrita em 2026-12-18), cobertura `llvm-cov` de 2026-12-17 (89,03% linhas/89,77% regiões; novos módulos 76,27–100% linhas, não remedida após as revisões) e loopback pós-`N4` na §4.6.4. A medição cobriu 1 vCPU e uma origem; o fio de jogo do cliente 7662 segue sem captura.
- **`N5` (fechada em 2026-12-17)**: `tests/guardas.rs` (5 testes) e `tests/guardas/regras.rs` provam fronteira de importação/camadas, `tokio` de produção só em `adaptador/tokio`, IO/relógio fora do adaptador e teto de 300 em `src/` reprovando pelo caminho do módulo (300 aceito; 301/302 reprovados); 78 testes verdes no estado atual (68 na `N5`), cobertura da N5 de 2026-12-17 em 89,03% linhas/89,77% regiões (não remedida após as revisões em 2026-12-18), plano de camadas concluído e sem próximo item executável desbloqueado.
- **Handshake de fio** (`LPRT-03`/`LPRT-06`): sem captura, o cenário de fio fica em `H`.

## 5. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | fonte: camadas, fases `N0`–`N5`, alvos de teste e critério de saída |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão |
| [`requisitos.md`](docs/specs/requisitos.md) | requisitos `RF-NET` e `RNF-NET` |
| [`proposta-decisoes-net.md`](docs/proposta-decisoes-net.md) | registro das decisões `Q-NET-*` |

## 6. Como verificar

```bash
cargo test -p wyd-net                       # 78 testes (lib, adaptador_tokio, sessao, integracao, rede, carga, guardas)
make doc-build                               # link e âncora do site
```

O registro do que saiu desta árvore em 2026-12-14 está em
o corte documental §8.13.
