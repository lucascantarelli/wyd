# Índice de ADRs — projeto WYD 0.1.0

> Pergunta: "quais decisões estruturais estão registradas como ADR e como propor uma nova?"
> Público: Arquitetura, desenvolvimento e revisores
> Dono: arquitetura (com o dono do sistema afetado)
> Base: `AGENTS.md` §3, §5 (invariante 3); `wyd-docs/docs/sistemas/wyd-db/arquitetura/adr/index.md`; `planejamento-0.1.0/wyd-ops/auditoria-de-organizacao.md`; `planejamento-0.1.0/wyd-0.1.0.md` §8
> Revisado em: 2026-12-11

**Estado:** aceito (2026-12-06; ADRs de DevOps acrescentados em 2026-11-26; propostas de 2026-12-05 decididas em 2026-12-06 — §2.1).
**Ratificação (2026-12-06, GOV-02):** as linhas `aceito (2026-12-06)` deste índice acompanham o estado das páginas; em 2026-12-07 os ADRs de 2026-12-06 sem implementação concluída voltaram a `proposto` (issue aberta vinculada); seguem `aceito` os cinco com issue fechada — `ADR-DB-0003`, `ADR-LCH-0002`, `ADR-LCH-0003`, `ADR-OPS-0015` e `ADR-OPS-0020`; desses, só o `ADR-OPS-0015` **não está vigente**: foi superado no mesmo dia pelo `ADR-OPS-0019`, com a issue #413 fechada como `not planned`. A proposta `ADR-OPS-0021` continua em §2.2; o `ADR-OPS-0022` foi aceito pelo dono em 2026-12-07, com mTLS obrigatório sem flag.
**Nota de caminhos (2026-12-14).** O ADR registra a decisão da data dele, inclusive o caminho de
código que existia então. Dois nomes mudaram depois: `src/migrate/` é hoje `src/migracao/` e
`src/provision/` é hoje `src/provisionamento/`; a árvore de `repo/` e `transfer/` virou
`porta/` + `aplicacao/` + `adaptador/` (mapa em
[`wyd-db/guia-desenvolvedor/mapa-do-crate.md`](../../../wyd-db/guia-desenvolvedor/mapa-do-crate.md)).
As páginas de planejamento `src/migrate/spec.md` e `src/provision/spec.md`, citadas por alguns ADRs,
foram removidas em 2026-12-14; o contrato que elas descreviam vive no código e no plano de camadas do
`wyd-db`. A citação fica como registro histórico e não é ponteiro vivo.

**34 ADRs aceitos**, **16 propostos** e **1 rejeitado** hoje (dos aceitos, **3 estão superados**:
`ADR-OPS-0015`, `ADR-OPS-0006` e `ADR-OPS-0010`); o restante das decisões vive em
`lacunas.md`/`docs/` do sistema dono e em `decisoes-registradas.md`.

## 1. Regra de ouro (AGENTS.md §5, item 3)

ADR só existe quando uma decisão foi **tomada e aprovada pelo dono**. Decisão sem "sim" do dono é
`proposta`, não `aceito`, e não vira ADR. ADR não documenta prática do legado nem hipótese.
Numeração segue o sistema dono: `ADR-<SISTEMA>-NNNN` (ex.: `ADR-DB-0001`).

## 2. ADRs aceitos

| ID | Título | Sistema | Status | Arquivo | Issue |
|---|---|---|---|---|---|
| `ADR-DB-0001` | Provisionamento de papel fora da série | `wyd-db` | aceito (2026-11-17) | `wyd-docs/docs/sistemas/wyd-db/arquitetura/adr/adr-db-0001-provisionamento-de-papel-fora-da-serie.md` | [#435](https://github.com/lucascantarelli/wyd/issues/435) |
| `ADR-DB-0002` | Runner de migrations próprio | `wyd-db` | aceito (2026-11-18) | `wyd-docs/docs/sistemas/wyd-db/arquitetura/adr/adr-db-0002-runner-de-migrations-proprio.md` | [#432](https://github.com/lucascantarelli/wyd/issues/432) |
| `ADR-NET-0001` | Política de limites (Q-NET-1 = A) | `wyd-net` | aceito (2026-11-25) | `wyd-docs/docs/sistemas/wyd-net/arquitetura/adr/adr-net-0001-politica-de-limites.md` | [#437](https://github.com/lucascantarelli/wyd/issues/437) |
| `ADR-CORE-0001` | Decisão C4 | `wyd-core` | aceito (2026-11-25) | `wyd-docs/docs/sistemas/wyd-core/arquitetura/adr/adr-core-0001-decisao-c4.md` | [#430](https://github.com/lucascantarelli/wyd/issues/430) |
| `ADR-SRV-0001` | Captura S7 (peer de A1) | `wyd-server` | aceito (2026-11-25) | `wyd-docs/docs/sistemas/wyd-server/arquitetura/adr/adr-srv-0001-captura-s7.md` | [#440](https://github.com/lucascantarelli/wyd/issues/440) |
| `ADR-ADM-0001` | Canal de controle HTTP síncrono com ack | `wyd-admin` | aceito (2026-11-25) | `wyd-docs/docs/sistemas/wyd-admin/arquitetura/adr/adr-adm-0001-canal-controle.md` | [#429](https://github.com/lucascantarelli/wyd/issues/429) |
| `ADR-POR-0001` | Leilão: BFF fecha, wyd-ops agenda/alerta | `wyd-portal` | aceito (2026-11-25) | `wyd-docs/docs/sistemas/wyd-portal/arquitetura/adr/adr-por-0001-leilao-bff.md` | [#433](https://github.com/lucascantarelli/wyd/issues/433) |
| `ADR-DOC-0001` | Publicação é ato à parte | `wyd-docs` | aceito (2026-11-25) | `wyd-docs/docs/sistemas/wyd-docs/arquitetura/adr/adr-doc-0001-publicacao-ato-a-parte.md` | [#442](https://github.com/lucascantarelli/wyd/issues/442) |
| `ADR-CLI-0001` | Uso e distribuição (Q-IP-3..Q-IP-6) | `wyd-client` | aceito (2026-11-25) | `wyd-docs/docs/sistemas/wyd-client/arquitetura/adr/adr-cli-0001-uso-distribuicao.md` | [#431](https://github.com/lucascantarelli/wyd/issues/431) |
| `ADR-OPS-0001` | Workspace Cargo único, toolchain e versões (D-05 = A) | `wyd-ops` | aceito (2026-11-25) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0001-workspace-cargo-unico.md` | [#418](https://github.com/lucascantarelli/wyd/issues/418) |
| `ADR-OPS-0002` | Hospedagem de produção em VPS paga com Compose (Q-OPS-2 = A) | `wyd-ops` | aceito (2026-11-25); produção a partir da 1.1.0 | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0002-hospedagem-producao.md` | [#438](https://github.com/lucascantarelli/wyd/issues/438) |
| `ADR-OPS-0003` | Arquitetura híbrida de workflows por domínio | `wyd-ops` | aceito (2026-11-26) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0003-arquitetura-hibrida-de-workflows.md` | [#419](https://github.com/lucascantarelli/wyd/issues/419) |
| `ADR-OPS-0004` | Cache, retenção e registry no plano gratuito | `wyd-ops` | aceito (2026-11-26) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0004-cache-retencao-e-registry.md` | [#420](https://github.com/lucascantarelli/wyd/issues/420) |
| `ADR-OPS-0005` | Compose para docs/gate; runner para Rust | `wyd-ops` | aceito (2026-11-26) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0005-containers-e-ci.md` | [#421](https://github.com/lucascantarelli/wyd/issues/421) |
| `ADR-OPS-0006` | Gate de documentação com fonte única | `wyd-ops` | aceito (2026-11-26); **superado** pelo `ADR-OPS-0023` (2026-12-14) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0006-gate-unico-de-documentacao.md` | [#422](https://github.com/lucascantarelli/wyd/issues/422) |
| `ADR-OPS-0007` | Deploy sobre Compose e contrato O5 (provedor a definir) | `wyd-ops` | aceito (2026-11-26) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0007-deploy-sobre-compose-com-provedor-a-definir.md` | [#423](https://github.com/lucascantarelli/wyd/issues/423) |
| `ADR-OPS-0008` | Política de actions de terceiros | `wyd-ops` | aceito (2026-11-26) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0008-politica-de-actions-de-terceiros.md` | [#424](https://github.com/lucascantarelli/wyd/issues/424) |
| `ADR-OPS-0009` | Transição automática de estado de issue | `wyd-ops` | aceito (2026-11-26) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0009-transicao-automatica-de-issues.md` | [#425](https://github.com/lucascantarelli/wyd/issues/425) |
| `ADR-OPS-0010` | Camada única de gate: pacote Python, contrato de saída e papéis das linguagens | `wyd-ops` | aceito (2026-11-26); **superado** pelo `ADR-OPS-0023` (2026-12-14) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0010-camada-unica-de-gate.md` | [#426](https://github.com/lucascantarelli/wyd/issues/426) |
| `ADR-OPS-0023` | Remoção do gate de documentação; o site monta a si mesmo com o Zensical | `wyd-ops` | aceito (2026-12-14) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0023-remocao-do-gate-de-documentacao.md` | — (decisão desta entrega) |
| `ADR-OPS-0011` | Inventário e ciclo de vida de segredos (O4) | `wyd-ops` | aceito (2026-11-26) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0011-inventario-e-ciclo-de-vida-de-segredos.md` | [#427](https://github.com/lucascantarelli/wyd/issues/427) |
| `ADR-OPS-0012` | Governança de checks, branches, Pages e imagens | `wyd-ops` | aceito (2026-11-26) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0012-governanca-de-checks-branches-e-imagens.md` | [#428](https://github.com/lucascantarelli/wyd/issues/428) |
| `ADR-LCH-0001` | Manifesto canônico com assinatura Ed25519 destacada (`Q-LCH-1` + `Q-LCH-3` = A) | `wyd-launcher` | aceito (2026-11-23) | `wyd-docs/docs/sistemas/wyd-launcher/arquitetura/adr/adr-lch-0001-manifesto-canonico-assinado.md` | [#436](https://github.com/lucascantarelli/wyd/issues/436) |
| `ADR-SIM-0001` | Aritmética inteira em bps, arredondamento único (`Q-SIM-4` = A) | `wyd-sim` | aceito (2026-11-23) | `wyd-docs/docs/sistemas/wyd-sim/arquitetura/adr/adr-sim-0001-aritmetica-inteira-em-bps.md` | [#434](https://github.com/lucascantarelli/wyd/issues/434) |
| `ADR-PRT-0001` | Build-alvo é o cliente 7662 (`Q-PRT-1` = A) | `wyd-protocol` | aceito (2026-11-23) | `wyd-docs/docs/sistemas/wyd-protocol/arquitetura/adr/adr-prt-0001-build-alvo-7662.md` | [#439](https://github.com/lucascantarelli/wyd/issues/439) |
| `ADR-BOT-0001` | Ambiente de bot em CI efêmero, com servidor e seed descartáveis (`Q-BOT-1` + `Q-BOT-2` = A) | `wyd-bots` | aceito (2026-11-23) | `wyd-docs/docs/sistemas/wyd-bots/arquitetura/adr/adr-bot-0001-ambiente-ci-efemero.md` | [#441](https://github.com/lucascantarelli/wyd/issues/441) |

**Vínculo com a implementação (2026-12-06).** Todo ADR aceito carrega a linha `**Implementação:**` com a
issue que o coloca em vigor, e a issue cita o ADR de volta. ADR cuja decisão **já está no código** tem a
issue **fechada como concluída**, com a prova no corpo; ADR cuja decisão **ainda não está no código** mantém
a issue **aberta** com o trabalho concreto — não com um resumo da decisão. A coluna *Issue* das duas tabelas
é o índice desse vínculo; a rejeitada (`ADR-OPS-0013`) não tem issue própria, porque é sucedida pelo
`ADR-OPS-0020`.

## 2.1 ADRs decididos em 2026-12-06 (estado em 2026-12-07)

As propostas abaixo foram **decididas pelo dono em 2026-12-06**: a `0.1.0` já decidiu diferente do
ADR do `deprecated` e a troca estava registrada como proposta; com o "sim" do dono, cada uma virou `aceito`
ou `rejeitado` (`AGENTS.md` §5, item 3). Em 2026-12-07, as decisões sem implementação concluída (issue de implementação aberta) voltaram a `proposto`, preservando o aceite de 2026-12-06 no próprio arquivo e o vínculo da issue; as cinco com issue fechada seguem `aceito`; o `ADR-OPS-0015`, porém, está **superado** (vigência) com a issue fechada, e a rejeitada permanece como está. A ratificação da árvore é o `ADR-OPS-0020`; o estado `aceito` dos índices foi ratificado em `GOV-02` na pauta canônica (`planejamento-0.1.0/wyd-ops/docs/pauta-de-decisoes-pendentes.md` §3).

| ID | Título | Sistema | Status | Arquivo | Issue |
|---|---|---|---|---|---|
| `ADR-DB-0003` | Migrations fora do boot: runner próprio por passo explícito (divergência do `0024`) | `wyd-db` | aceito (2026-12-06) | `wyd-docs/docs/sistemas/wyd-db/arquitetura/adr/adr-db-0003-migrations-fora-do-boot.md` | [#397](https://github.com/lucascantarelli/wyd/issues/397) |
| `ADR-OPS-0013` | Ferramentas fora de `apps/`: CLI no sistema dono, no workspace único (divergência do `0028`) | `wyd-ops` | rejeitado (2026-12-06), superado por ADR-OPS-0020 | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0013-ferramentas-fora-de-apps.md` | — |
| `ADR-LCH-0002` | Dois crates irmãos em `crates/`, não um grupo `wyd-launcher/{core,ui}` (divergência do `0030`) | `wyd-launcher` | aceito (2026-12-06) | `wyd-docs/docs/sistemas/wyd-launcher/arquitetura/adr/adr-lch-0002-dois-crates-irmaos.md` | [#398](https://github.com/lucascantarelli/wyd/issues/398) |
| `ADR-DB-0004` | Conteúdo estático validado no boot (adoção da decisão `0009` do legado) | `wyd-db` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-db/arquitetura/adr/adr-db-0004-conteudo-estatico-no-boot.md` | [#399](https://github.com/lucascantarelli/wyd/issues/399) |
| `ADR-CORE-0002` | Inventário autoritativo e regra de gema (adoção de `0012`/`0015` do legado) | `wyd-core` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-core/arquitetura/adr/adr-core-0002-inventario-autoritativo-e-gema.md` | [#400](https://github.com/lucascantarelli/wyd/issues/400) |
| `ADR-SRV-0002` | Autoridade server-side e versão de cliente no login (adoção de `0014`/`0020`) | `wyd-server` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-server/arquitetura/adr/adr-srv-0002-autoridade-server-side-e-versao-cliente.md` | [#401](https://github.com/lucascantarelli/wyd/issues/401) |
| `ADR-SIM-0002` | Compatibilidade `lvdif` 2/3 (adoção da decisão `0031`) | `wyd-sim` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-sim/arquitetura/adr/adr-sim-0002-compatibilidade-lvdif-2-3.md` | [#402](https://github.com/lucascantarelli/wyd/issues/402) |
| `ADR-ADM-0002` | Sancrate e painel do jogador (adoção da decisão `0019`) | `wyd-admin` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-admin/arquitetura/adr/adr-adm-0002-sancrate-e-painel.md` | [#403](https://github.com/lucascantarelli/wyd/issues/403) |
| `ADR-OPS-0014` | Telemetria e tracing (adoção da decisão `0018`) | `wyd-ops` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0014-telemetria-e-tracing.md` | [#404](https://github.com/lucascantarelli/wyd/issues/404) |
| `ADR-SRV-0003` | Hot path monolítico por nó, dono único do estado e binários de serviço (adoção de `0001`/`0022`/`0026` e OW-1) | `wyd-server` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-server/arquitetura/adr/adr-srv-0003-hot-path-monolitico-single-owner-e-binarios.md` | [#405](https://github.com/lucascantarelli/wyd/issues/405) |
| `ADR-POR-0002` | A web não escreve estado vivo (adoção de OW-6) | `wyd-portal` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-portal/arquitetura/adr/adr-por-0002-web-nao-escreve-estado-vivo.md` | [#406](https://github.com/lucascantarelli/wyd/issues/406) |
| `ADR-CORE-0003` | ECS manual diferido, IA determinística e `core` consumindo `wyd-sim` (adoção de `0004`/`0016`/`0029`) | `wyd-core` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-core/arquitetura/adr/adr-core-0003-ecs-manual-ia-deterministica-e-consumo-do-sim.md` | [#407](https://github.com/lucascantarelli/wyd/issues/407) |
| `ADR-PRT-0002` | Serialização manual, pacotes de cena, layout por offset e checksum não rejeitante (adoção de `0005`/`0025` e OW-3/OW-4) | `wyd-protocol` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-protocol/arquitetura/adr/adr-prt-0002-serializacao-manual-pacotes-cena-layout-e-checksum.md` | [#408](https://github.com/lucascantarelli/wyd/issues/408) |
| `ADR-BOT-0002` | IA de NPC/bots e árvore por domínio (adoção de `0010`/`0027`) | `wyd-bots` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-bots/arquitetura/adr/adr-bot-0002-ia-npc-bots-e-arvore-por-dominio.md` | [#409](https://github.com/lucascantarelli/wyd/issues/409) |
| `ADR-LCH-0003` | GUI do launcher em Tauri v2 (adoção de `0007`) | `wyd-launcher` | aceito (2026-12-06) | `wyd-docs/docs/sistemas/wyd-launcher/arquitetura/adr/adr-lch-0003-gui-tauri-v2.md` | [#410](https://github.com/lucascantarelli/wyd/issues/410) |
| `ADR-SIM-0003` | RNG de paridade (adoção de OW-2) | `wyd-sim` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-sim/arquitetura/adr/adr-sim-0003-rng-de-paridade.md` | [#411](https://github.com/lucascantarelli/wyd/issues/411) |
| `ADR-DB-0005` | Tokio + sqlx adotados: pool real e save fora do tick (adoção da decisão `0021`) | `wyd-db` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-db/arquitetura/adr/adr-db-0005-tokio-sqlx-e-save-fora-do-tick.md` | [#412](https://github.com/lucascantarelli/wyd/issues/412) |
| `ADR-OPS-0015` | mTLS/gRPC no link interno (candidato OW-5) | `wyd-ops` | aceito (2026-12-06), superado por ADR-OPS-0019 | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0015-mtls-grpc-no-link-interno.md` | [#413](https://github.com/lucascantarelli/wyd/issues/413) |
| `ADR-OPS-0016` | Estrutura de módulos, nomenclatura e padrões por crate (adoção da decisão `0002`) | `wyd-ops` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0016-estrutura-de-modulos-e-padroes-por-crate.md` | [#414](https://github.com/lucascantarelli/wyd/issues/414) |
| `ADR-OPS-0019` | Remoção de gRPC: codec binário custom em todo o link interno | `wyd-ops` | proposto (2026-12-07) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0019-remocao-de-grpc-codec-binario-custom.md` | [#415](https://github.com/lucascantarelli/wyd/issues/415) |
| `ADR-OPS-0020` | Ratificação da árvore atual de deploy e infraestrutura | `wyd-ops` | aceito (2026-12-06) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0020-ratificacao-da-arvore-de-deploy-e-infraestrutura.md` | [#417](https://github.com/lucascantarelli/wyd/issues/417) |
| `ADR-OPS-0022` | mTLS no transporte do controle `admin → server`, obrigatório sem flag | `wyd-ops`/`wyd-admin`/`wyd-server` | aceito (2026-12-07) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0022-mtls-no-transporte-do-controle.md` | [#443](https://github.com/lucascantarelli/wyd/issues/443) |
| `ADR-ADM-0003` | SQL administrativo mora no `wyd-db` | `wyd-admin`/`wyd-db` | aceito (2026-12-11) | `wyd-docs/docs/sistemas/wyd-admin/arquitetura/adr/adr-adm-0003-sql-administrativo-no-wyd-db.md` | — (issue a abrir) |
| `ADR-DB-0006` | Camadas e nomes em português no crate (`D6` = B) | `wyd-db` | aceito (2026-12-11) | `wyd-docs/docs/sistemas/wyd-db/arquitetura/adr/adr-db-0006-camadas-e-nomes-em-portugues.md` | — (issue a abrir) |

## 2.2 Propostas em aberto (sem aprovação)

Proposta tem forma de ADR, mas **não é decisão**: enquanto estiver aqui, nenhum item dela pode ser
executado. A issue de implementação nasce junto com a proposta para rastrear o aceite e o trabalho
concreto, mas **não autoriza execução** antes do "sim" do dono (`AGENTS.md` §5, itens 3 e 6; §5.9).
É a mesma regra da §1, aplicada a uma decisão que já tem alternativa escolhida.

| ID | Título | Sistema | Status | Arquivo | Issue |
|---|---|---|---|---|---|
| `ADR-OPS-0021` | Build do site em dois ambientes: o `wyd-docs` monta, o `wyd-ops` opera | `wyd-ops`/`wyd-docs` | proposto (2026-12-06) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0021-build-do-site-em-dois-ambientes.md` | — (nasce após a aprovação) |


## 3. Como propor um ADR

1. Abrir issue com template `decisao.yml` (decisão, alternativas, impacto).
2. Dono do sistema aprova ou rejeita.
3. Se aprovada: criar `planejamento-0.1.0/<sistema>/docs/arquitetura/adr/adr-<sistema>-NNNN-<slug>.md`
   usando `template.md` (neste diretório).
4. Atualizar este índice e `decisoes-registradas.md`.
5. Fechar a lacuna correspondente em `lacunas.md` com data e evidência.

## 4. Candidatos a ADR (formalizados em 2026-11-25)

Os 7 candidatos abaixo foram aprovados pelo dono em 2026-11-25 e formalizados como ADR (ver §2).
Além deles, `D-05` e `Q-OPS-2` foram formalizados em `ADR-OPS-0001` e `ADR-OPS-0002`. Não há candidato
pendente.

| ID de decisão | Sistema | Resumo | Onde vive |
|---|---|---|---|
| `Q-NET-1` = A | `wyd-net` | política de limites | `wyd-net/docs/proposta-decisoes-net.md` |
| `C4` | `wyd-core` | (decidida 2026-11-23) | `wyd-core-0.1.0.md` |
| `S7` (captura) | `wyd-server` | peer de A1, implementação pendente | `wyd-server-0.1.0.md` |
| `LAC-ADM-03` | `wyd-admin` | canal de controle HTTP síncrono com ack | `wyd-admin/docs/arquitetura/contrato-c4.md` |
| `LAC-POR-09` | `wyd-portal` | BFF fecha leilão; wyd-ops agenda/alerta | `wyd-portal/docs/...` |
| `LPDOC-08` | `wyd-docs` | publicação é ato à parte (arquitetura aprova, docs publica) | `wyd-docs/lacunas.md` |
| `Q-IP-3`–`Q-IP-6` | `wyd-client` | uso/distribuição | `wyd-client/docs/specs/propriedade-intelectual-e-distribuicao.md` |

## 6. Cruzamento com auditoria e especificações

| ADR | Achado da auditoria | Seção de especificação | Evidência |
|---|---|---|---|
| `ADR-DB-0001`, `ADR-DB-0002` | `wyd-db` é referência do checklist e tem fronteira/contratos fechados | `wyd-0.1.0.md` §8.7; `wyd-db/docs/arquitetura/*` | migrations e runner próprios aceitos |
| `ADR-NET-0001` | `wyd-net` tem contratos com 6 decididos; `LNET-01` continua medição | `wyd-0.1.0.md` §8.7; `wyd-net/docs/proposta-decisoes-net.md` | política de limites registrada | [#437](https://github.com/lucascantarelli/wyd/issues/437) |
| `ADR-CORE-0001` | `wyd-core` tem fronteira e contratos fechados; C4 decidida | `wyd-0.1.0.md` §8.7; `wyd-core/docs/*` | decisão C4 registrada | [#430](https://github.com/lucascantarelli/wyd/issues/430) |
| `ADR-SRV-0001` | `wyd-server` tem fronteira e contratos fechados; peer de captura pendente | `wyd-0.1.0.md` §8.7; `wyd-server/docs/specs/endpoint-de-captura.md` | captura S7 registrada | [#440](https://github.com/lucascantarelli/wyd/issues/440) |
| `ADR-ADM-0001` | `wyd-admin` é referência do checklist | `wyd-0.1.0.md` §8.7; `wyd-admin/docs/arquitetura/contrato-c4.md` | canal de controle registrado | [#429](https://github.com/lucascantarelli/wyd/issues/429) |
| `ADR-POR-0001` | `wyd-portal` tem fronteira e contratos fechados | `wyd-0.1.0.md` §8.7; `wyd-portal/docs/*` | leilão BFF registrado | [#433](https://github.com/lucascantarelli/wyd/issues/433) |
| `ADR-DOC-0001` | `wyd-docs` tem site implementado e gate de publicação | `wyd-0.1.0.md` §8.7; `wyd-docs/lacunas.md` | publicação é ato à parte | [#442](https://github.com/lucascantarelli/wyd/issues/442) |
| `ADR-CLI-0001` | `wyd-client` tem fronteira e contratos fechados; direitos parciais | `wyd-0.1.0.md` §8.7; `wyd-client/docs/specs/*` | uso e distribuição registrados | [#431](https://github.com/lucascantarelli/wyd/issues/431) |

A auditoria (`auditoria-de-organizacao.md` §2) declara 13 sistemas organizados, com `wyd-ops` tendo os
contratos O1–O5 aprovados e a implementação pendente. Nenhum ADR fecha por si só uma lacuna de implementação: a lacuna continua
registrada em `lacunas.md` do sistema até a evidência existir.

## 7. O que esta página não cobre

- **Decisões `propostas`** (sem aprovação): quando já têm forma de ADR, ficam em §2.2; as demais vivem em
  `lacunas.md`/`docs/` do sistema dono e em `decisoes-registradas.md`.
- **Regra de negócio ou schema**: são de `specs/` e do dicionário.
