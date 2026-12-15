# Índice de ADRs — projeto WYD 0.1.0

> Pergunta: "quais decisões estruturais estão registradas como ADR e como propor uma nova?"
> Público: Arquitetura, desenvolvimento e revisores
> Dono: arquitetura (com o dono do sistema afetado)

## 1. Regra

ADR só existe quando uma decisão foi tomada e aprovada pelo dono. Decisão sem "sim" do dono é proposta, não é ADR. Numeração: `ADR-<SISTEMA>-NNNN`.

## 2. ADRs aceitos

| ID | Título | Sistema | Status | Arquivo |
|---|---|---|---|---|
| `ADR-DB-0001` | Provisionamento de papel fora da série | `wyd-db` | aceito | [`adr-db-0001`](../../../wyd-db/arquitetura/adr/adr-db-0001-provisionamento-de-papel-fora-da-serie.md) |
| `ADR-DB-0002` | Runner de migrations próprio | `wyd-db` | aceito | [`adr-db-0002`](../../../wyd-db/arquitetura/adr/adr-db-0002-runner-de-migrations-proprio.md) |
| `ADR-DB-0003` | Migrations fora do boot | `wyd-db` | aceito | [`adr-db-0003`](../../../wyd-db/arquitetura/adr/adr-db-0003-migrations-fora-do-boot.md) |
| `ADR-DB-0006` | Camadas e nomes em português | `wyd-db` | aceito | [`adr-db-0006`](../../../wyd-db/arquitetura/adr/adr-db-0006-camadas-e-nomes-em-portugues.md) |
| `ADR-NET-0001` | Política de limites | `wyd-net` | aceito | [`adr-net-0001`](../../../wyd-net/arquitetura/adr/adr-net-0001-politica-de-limites.md) |
| `ADR-CORE-0001` | Decisão C4 | `wyd-core` | aceito | [`adr-core-0001`](../../../wyd-core/arquitetura/adr/adr-core-0001-decisao-c4.md) |
| `ADR-SRV-0001` | Captura S7 (peer de A1) | `wyd-server` | aceito | [`adr-srv-0001`](../../../wyd-server/arquitetura/adr/adr-srv-0001-captura-s7.md) |
| `ADR-ADM-0001` | Canal de controle HTTP síncrono com ack | `wyd-admin` | aceito | [`adr-adm-0001`](../../../wyd-admin/arquitetura/adr/adr-adm-0001-canal-controle.md) |
| `ADR-ADM-0003` | SQL administrativo no `wyd-db` | `wyd-admin` | aceito | [`adr-adm-0003`](../../../wyd-admin/arquitetura/adr/adr-adm-0003-sql-administrativo-no-wyd-db.md) |
| `ADR-POR-0001` | Leilão: BFF fecha, `wyd-ops` agenda/alerta | `wyd-portal` | aceito | [`adr-por-0001`](../../../wyd-portal/arquitetura/adr/adr-por-0001-leilao-bff.md) |
| `ADR-DOC-0001` | Publicação é ato à parte | `wyd-docs` | aceito | [`adr-doc-0001`](../../../wyd-docs/arquitetura/adr/adr-doc-0001-publicacao-ato-a-parte.md) |
| `ADR-CLI-0001` | Uso e distribuição | `wyd-client` | aceito | [`adr-cli-0001`](../../../wyd-client/arquitetura/adr/adr-cli-0001-uso-distribuicao.md) |
| `ADR-OPS-0001` | Workspace Cargo único, toolchain e versões | `wyd-ops` | aceito | [`adr-ops-0001`](adr-ops-0001-workspace-cargo-unico.md) |
| `ADR-OPS-0002` | Hospedagem de produção em VPS com Compose | `wyd-ops` | aceito | [`adr-ops-0002`](adr-ops-0002-hospedagem-producao.md) |
| `ADR-OPS-0003` | Arquitetura híbrida de workflows | `wyd-ops` | aceito | [`adr-ops-0003`](adr-ops-0003-arquitetura-hibrida-de-workflows.md) |
| `ADR-OPS-0004` | Cache, retenção e registry no plano gratuito | `wyd-ops` | aceito | [`adr-ops-0004`](adr-ops-0004-cache-retencao-e-registry.md) |
| `ADR-OPS-0005` | Compose para documentação; runner para Rust | `wyd-ops` | aceito | [`adr-ops-0005`](adr-ops-0005-containers-e-ci.md) |
| `ADR-OPS-0007` | Deploy sobre Compose e contrato O5 | `wyd-ops` | aceito | [`adr-ops-0007`](adr-ops-0007-deploy-sobre-compose-com-provedor-a-definir.md) |
| `ADR-OPS-0008` | Política de actions de terceiros | `wyd-ops` | aceito | [`adr-ops-0008`](adr-ops-0008-politica-de-actions-de-terceiros.md) |
| `ADR-OPS-0011` | Inventário e ciclo de vida de segredos | `wyd-ops` | aceito | [`adr-ops-0011`](adr-ops-0011-inventario-e-ciclo-de-vida-de-segredos.md) |
| `ADR-OPS-0012` | Governança de checks, branches, Pages e imagens | `wyd-ops` | aceito | [`adr-ops-0012`](adr-ops-0012-governanca-de-checks-branches-e-imagens.md) |
| `ADR-OPS-0022` | mTLS no transporte do controle | `wyd-ops` | aceito | [`adr-ops-0022`](adr-ops-0022-mtls-no-transporte-do-controle.md) |
| `ADR-LCH-0001` | Manifesto canônico com assinatura Ed25519 | `wyd-launcher` | aceito | [`adr-lch-0001`](../../../wyd-launcher/arquitetura/adr/adr-lch-0001-manifesto-canonico-assinado.md) |
| `ADR-LCH-0002` | Dois crates irmãos | `wyd-launcher` | aceito | [`adr-lch-0002`](../../../wyd-launcher/arquitetura/adr/adr-lch-0002-dois-crates-irmaos.md) |
| `ADR-LCH-0003` | GUI do launcher em Tauri v2 | `wyd-launcher` | aceito | [`adr-lch-0003`](../../../wyd-launcher/arquitetura/adr/adr-lch-0003-gui-tauri-v2.md) |
| `ADR-SIM-0001` | Aritmética inteira em bps | `wyd-sim` | aceito | [`adr-sim-0001`](../../../wyd-sim/arquitetura/adr/adr-sim-0001-aritmetica-inteira-em-bps.md) |
| `ADR-PRT-0001` | Build-alvo é o cliente 7662 | `wyd-protocol` | aceito | [`adr-prt-0001`](../../../wyd-protocol/arquitetura/adr/adr-prt-0001-build-alvo-7662.md) |
| `ADR-BOT-0001` | Ambiente de bot em CI efêmero | `wyd-bots` | aceito | [`adr-bot-0001`](../../../wyd-bots/arquitetura/adr/adr-bot-0001-ambiente-ci-efemero.md) |

## 3. Como propor um ADR

1. Abrir issue com o template `decisao.yml`.
2. O dono do sistema aprova ou rejeita.
3. Se aprovada, criar o arquivo em `planejamento-0.1.0/<sistema>/docs/arquitetura/adr/` com `template.md`.
4. Atualizar este índice e `decisoes-registradas.md`.
5. Fechar a lacuna em `lacunas.md` com data e evidência.
