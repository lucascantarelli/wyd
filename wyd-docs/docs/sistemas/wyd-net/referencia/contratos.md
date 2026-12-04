> Pergunta: "quais contratos o `wyd-net` tem com `wyd-protocol`, `wyd-core`, `wyd-server` e banco, e o que cada um garante?"
> Público: Desenvolvedor do `wyd-net` e dos sistemas vizinhos
> Dono: equipe do wyd-net
> Base: `wyd-net-1.0.0.md` §3 (N1–N7); `lacunas.md`; `ADR-NET-0001`; `requisitos.md`
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-30); contratos N1–N7 implementados no crate em 2026-12-04 (`V`, PR #335).
O crate tem 11 arquivos `.rs` e **41 funções públicas**; o handshake real continua bloqueado por
`LPRT-03`/`LPRT-06`. A tabela descreve a fronteira acordada e o ponto onde o código a realiza.

Esta página é a **consulta rápida** dos contratos entre sistemas. O detalhe de unidade de código é de
[componentes](../arquitetura/componentes.md); o que o `wyd-protocol` garante do fio é do contrato do codec
dele. Aqui ficam só a direção, a garantia e o dono de cada elo.

## 1. Contratos com os vizinhos

| # | Contrato | Direção | Garantia | Dono | Estado |
|---|---|---|---|---|---|
| N1 | `decode`/`encode` do codec | net → `wyd-protocol` | buffer completo por conexão; bytes crus não saem do crate | `wyd-protocol` | decidido (`LPRT-18`) |
| N2 | reação a erro de codec | net decide | classificação é do codec; recuperar ou fechar é da conexão | `wyd-net` | decidido (`LPRT-13`) |
| N3 | `Type` desconhecido | net decide | log, descarte ou encerramento é política da conexão; não há queda automática | `wyd-net` | decidido (`LPRT-08`) |
| N4 | ordem entre mensagens | net garante | FIFO por conexão, sem paralelismo de despacho | `wyd-net` | decidido (`LPRT-12`) |
| N5 | entrega ao `wyd-core` | net → core | mensagem tipada e validada em faixa; nenhum offset cru atravessa | `wyd-core` | proposto |
| N6 | limite, timeout e rate-limit | net decide | balde por conexão, teto por IP, teto por shard, timeout; recusa tipada + contador + fechamento | `wyd-net` | política decidida (`Q-NET-1` = A); valores em `LNET-01` |
| N7 | versão de protocolo na sessão | net impõe | build 7662 aceito; qualquer outro build é recusado com erro tipado | `wyd-net` + `wyd-client` | decidido (`LNET-02` / `Q-NET-2` = A, 2026-11-23) |

N1–N4 vêm de decisões do `wyd-protocol`: o `wyd-net` as consome e não as reabre. N5 é proposta desta
abertura; N6 tem política fechada e **números abertos**; N7 está decidida e sem implementação.

## 2. Sessão e versão

| Regra | Efeito | Onde foi decidido |
|---|---|---|
| build-alvo 7662 | handshake aceita só esse build; outro recebe erro tipado | `LNET-02`, `Q-NET-2` = A, 2026-11-23 |
| uma sessão viva por conta | segunda conexão da mesma conta é recusada | `LNET-03`, `R6`/`D9`/`ux_session_viva_por_conta` |
| queda libera a conta | fechamento limpa a sessão e permite nova conexão | `LNET-03` |
| sem tabela de compatibilidade | não existe negociação de versão nem lista de builds suportados | `LNET-02` |

A sessão de jogo **não** é persistida por este sistema: `game.session` é do `wyd-db`; o `wyd-net` mantém
apenas o estado da conexão viva.

## 3. Limites e backpressure

A política é a **A** do `Q-NET-1`, formalizada no [ADR-NET-0001](../arquitetura/adr/adr-net-0001-politica-de-limites.md):
balde por conexão, teto por IP, teto por shard, timeout de handshake e timeout ocioso, com recusa tipada,
contador por motivo e fechamento.

**Nenhum número é afirmado aqui.** `LNET-01` continua bloqueada como medição: não há conexão, latência nem
recusa medidas, e o valor entra no código só depois da escada de carga no CI efêmero. Overflow de saída
fecha a conexão com erro tipado, sob a mesma política.

## 4. Observabilidade

`/metrics` expõe conexões abertas, bytes por sentido, erros por classe, timeouts e recusas por motivo; o log
carrega só metadados. Payload, credencial e PII nunca entram em log (`AGENTS.md` §5, item 7; `LNET-04`,
2026-11-23). Nomes de métrica são implementação, não contrato público.

## 5. O que não é deste contrato

| Assunto | Dono |
|---|---|
| layout do fio, cabeçalho, ofuscação, checksum e catálogo de `Type` | `wyd-protocol` |
| regra de jogo, tick, combate, cena e IA | `wyd-core` / `wyd-sim` |
| topologia de processo, canal e lifecycle | `wyd-server` |
| persistência de sessão e de conta | `wyd-db` (`game.session`) |
| kick, broadcast e manutenção de processo | `wyd-admin` → `wyd-server` (`LAC-ADM-03`) |

O `wyd-net` **não** interpreta payload e **não** decide o que a mensagem significa; se um consumidor
precisa de offset, o contrato N5 está incompleto.
