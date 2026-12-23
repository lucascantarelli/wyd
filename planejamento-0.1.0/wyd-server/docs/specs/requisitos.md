> Pergunta: "quais requisitos o `wyd-server` precisa cumprir na `0.1.0` e como saber que cada um está atendido?"
> Público: Desenvolvedor novo, produto e QA
> Dono: produto
> Base: `wyd-server-0.1.0.md` §1, §3, §6; `wyd-portal/docs/specs/requisitos.md` (molde, não conteúdo)
> Revisado em: 2026-12-23

**Estado:** vigente (2026-12-23). Requisitos derivados da abertura; `LSRV-01`–`LSRV-05` fechadas e implementação entregue (`R0`–`R7`, 2026-12-17; 405 testes sem `pg` — 336 lib, 21 contrato, 6 `controle_tls`, 12 e2e e 30 integração; `--features pg --no-run` compila os 20 de sistema), login CPSock/seleção/entrada em cena/movimento, timeouts/limites HTTP e revisão de ECAP/peer A1/controle local em 2026-12-18 (`lacunas.md` §§27–28); cena real 4096×4096 e passo autoritativo medido no cliente 7662 em 2026-12-21 (`lacunas.md` §39); visibilidade e concorrência fechadas com 35 testes (33 de fio + 2 de domínio) em `testes_visibilidade/`; spawn pela última cidade implementado em 2026-12-23 (`D1=A, D2=A, D3=A, D4=A, D5=T1`; migration `0040`, `SCHEMA_VERSION=40`, `last_city`, `dominio/cidade.rs`, `Restart` com `Action Effect=1`; `lacunas.md` §43); o listener CPSock de produção ecoa a sonda UDP de 4 bytes na mesma porta TCP/UDP desde 2026-12-17 e o Compose de dev publica `/serv00.htm` na porta 80 e o canal 2 no alias `127.0.0.2:8281`, `lacunas.md` §22/§23; a revisão da N3 do `wyd-net` (2026-12-17) fechou o recuo de aceite do listener CPSock (50 ms–1 s, logado e com recuperação) e a devolução de vaga total/cota por IP em socket real, com 10 testes em `cpsock/testes_rede.rs`); captura A1 e golden seguem pendentes.

Requisito sem critério de aceitação é intenção. Numeração `RF-SRV-nnn` (funcional) e `RNF-SRV-nnn` (não funcional).

## Requisitos funcionais

### RF-SRV-001 — Compor um processo por canal
- **Entrada:** configuração de canal.
- **Saída:** processo rodando.
- **Aceitação:** um binário; net+core+dados como bibliotecas; `main` só compõe.
- **Contrato:** `LSRV-01`, S5.

### RF-SRV-002 — Abrir bind por canal
- **Entrada:** canal existente.
- **Saída:** porta aberta.
- **Aceitação:** uma porta por canal; canal inexistente não abre.
- **Contrato:** `LSRV-02`, S5.

### RF-SRV-003 — Responder health e ready
- **Entrada:** requisição HTTP.
- **Saída:** 200 ou 503.
- **Aceitação:** ready 200 só com socket + banco + tick.
- **Contrato:** `LSRV-03`, S3.

### RF-SRV-004 — Receber comando de controle
- **Entrada:** `POST /internal/v1/control`.
- **Saída:** 200 `{delivered_to}` | 401 | 503.
- **Aceitação:** 401 sem token; 503 processo caído; sem ack/escrita no admin.
- **Contrato:** S1, S2, `LAC-ADM-03`.

### RF-SRV-005 — Expor métricas
- **Entrada:** coleta do `wyd-ops`.
- **Saída:** `/metrics` Prometheus.
- **Aceitação:** amostra com instante; sem série no banco; sem PII.
- **Contrato:** S4, `LAC-POR-06`.

### RF-SRV-006 — Encerrar com drenagem e persistência
- **Entrada:** `SIGTERM`.
- **Saída:** processo encerrado.
- **Aceitação:** drena, persiste, fecha fila, sem perda silenciosa.
- **Contrato:** `LSRV-04`, `WYDDB-021`.

### RF-SRV-007 — Suportar captura local (ECAP)
- **Entrada:** bytes em loopback.
- **Saída:** arquivo `.wydcap`.
- **Aceitação:** só loopback; separado de `EPROD`.
- **Contrato:** S7, `docs/specs/endpoint-de-captura.md`.

## Requisitos não funcionais

| ID | Requisito | Critério verificável |
|---|---|---|
| RNF-SRV-001 | Isolamento entre canais | teste de dois canais |
| RNF-SRV-002 | Prontidão correta | ready 503 sem condição; o boot até a primeira conexão **aceita** é medido nesta fatia (`WYDSRV-F1`), não no `wyd-db` |
| RNF-SRV-003 | Segurança do elo | 401 sem token |
| RNF-SRV-004 | Encerramento sem perda | teste de shutdown |
| RNF-SRV-005 | Cobertura mínima de 85% por capacidade | verificação de cobertura |
| RNF-SRV-006 | Sem PII em log | varredura de log |

*Página de planejamento. Requisitos derivados da abertura (`LSRV-01`–`LSRV-05`) implementados; fluxos de jogo e decisões registrados em `lacunas.md` §§39–43, com o spawn pela última cidade implementado em §43.*
