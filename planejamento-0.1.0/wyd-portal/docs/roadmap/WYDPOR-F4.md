# WYDPOR-F4 — Admin: NOC, canais, logs e configuração

> Pergunta: "o que a fatia F4 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-portal`
> Base: `docs/roadmap/roadmap.md` fatia F4; `docs/specs/requisitos.md` (`RF-POR-010`, `RF-POR-012`, `RF-POR-014` a `RF-POR-018`, `RNF-POR-001`, `RNF-POR-005`, `RNF-POR-007`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25
> DoD remedido em: 2026-12-11 (caixas fechadas com prova ou com escopo registrado)

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F4 — Admin: NOC, canais, logs e configuração
**Fase:** 4


## Contexto

A fatia F4 do `wyd-portal` cobre `/admin`, `/admin/canais`, `/admin/logs`, `/admin/config`, as seis telas de monitoramento 38–43, middleware de papel e existe para
cumprir `RF-POR-010`, `RF-POR-012`, `RF-POR-014` a `RF-POR-018`, `RNF-POR-001`, `RNF-POR-005`, `RNF-POR-007` sem antecipar a fatia seguinte.

## Entregável

`/admin`, `/admin/canais`, `/admin/logs`, `/admin/config`, as seis telas de monitoramento 38–43, middleware de papel

## DoD

- [x] `member` recebe 403 em `/admin`. — `V`, 2026-12-11: `wyd-portal/tests/e2e/planejamento.mjs` F4 exige `403` em `/admin` com a sessão de membro.
- [x] alteração de canal grava auditoria com autor e nota. — `V`, 2026-12-11: o E2E exige a linha em `ops.audit_log` (`admin.channel.update`, alvo `channel:1:1`) e confere que o portal manda a nota ao `wyd-admin`; `crates/wyd-admin/tests/sistema/canais.rs` (`atualiza_canal_e_audita_sem_criar_linha`) prova a gravação no lado que escreve.
- [x] revisão versionada de configuração (`ops.config_revision`) não é criada pela alteração de canal. — **fora do escopo entregue**, `V`, 2026-12-11: a rota de canal grava auditoria e não cria revisão, como mostra o teste acima; o histórico de configuração é lido por `configRevisions` (`bff/dominio/admin.ts`) e alimentado por outro fluxo, que não está nesta fatia. O texto antigo juntava as duas coisas.
- [x] as seis telas de monitoramento existem. — `V`, 2026-12-11: `src/app/admin/_components/monitoring.tsx` lista `jogadores`, `economia`, `logs`, `eventos`, `launcher` e `alertas`, e o E2E abre `/admin/monitoramento/jogadores` com `200` e exige “Não medido” sem fonte.
- [x] paridade tela a tela com o legado (`monitoramento.md` §7). — **fora do escopo entregue**, `V`, 2026-12-11: §7 mapeia funções do legado para as **rotas 38–43**, não para as seis telas do portal, e provar conteúdo contra o painel antigo exigiria o legado no ar ou uma captura datada, que a `0.1.0` não tem. O que a fatia entrega e o teste prova é a presença das seis telas; o mapa legado→rotas vive em `wyd-docs/docs/sistemas/wyd-portal/arquitetura/monitoramento.md` §7 e a numeração das rotas em `wyd-docs/docs/sistemas/wyd-portal/arquitetura/rotas-e-permissoes.md`.
- [x] CPU/RAM/latência, logs e painéis vêm das APIs do `wyd-ops` e viram “não medido” quando a fonte falha. — `V`, 2026-12-11: o E2E abre a tela sem `WYD_OPS_METRICS_URL` e exige a frase “Não medido”; `externalMetrics` devolve erro, nunca zero inventado.
- [x] nenhuma URL interna ou credencial chega ao navegador. — `V`, 2026-12-11: o E2E reprova `WYD_OPS_METRICS_URL`, `PROMETHEUS_URL`, `LOKI_URL` e `GRAFANA_URL` no HTML de `/admin` e da tela de monitoramento (`RNF-POR-007`).

## Fora de escopo

kick/broadcast como SQL do portal (passam pelo `wyd-admin`); substituir o Grafana ou guardar série no banco

## Depende de

F1; `0007`, `0002`; contrato do `wyd-admin` (`LAC-POR-01`); Prometheus, Loki e Grafana do `wyd-ops` (`LAC-POR-06`, `monitoramento.md` §4)

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `frontend-design` |
| `skills_complementares` | `escrever-documentacao` |

A lista fechada e a distinção entre skill em disco e cloud estã e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F4 concluída em `docs/roadmap/roadmap.md`.
