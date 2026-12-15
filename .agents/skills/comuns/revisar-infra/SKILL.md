---
name: revisar-infra
description: Revisa infraestrutura do WYD — workflow, action, permissão, pin, cache, imagem, Compose, Makefile, log, métrica, alerta e rollback — contra o estado real do CI. Use ao revisar PR que mexe em pipeline, imagem, deploy ou observabilidade.
---

# Revisar infra

Pipeline e observabilidade se revisam pelo que acontece no run e no serviço, não pela elegância do YAML.
O parecer nomeia o gatilho, a permissão, a prova e o rollback; o que não foi executado é dito como não
executado.

## Quando usar

- PR que toca `.github/workflows/`, `.github/actions/`, `docker-compose*.yml`, `Makefile` ou imagem.
- Suspeita de permissão ampla, action sem pin, cache envenenado ou segredo exposto.
- Log, métrica, trace, alerta, dashboard ou `/health`/`/ready` novo.
- Workflow vermelho que precisa de diagnóstico antes do conserto.

## Quando não usar

- Escrever o workflow ou o Dockerfile: `escrever-infra`.
- Código de aplicação: `revisar-codigo`.
- Publicar imagem, fazer deploy ou rollback real: exige pedido explícito do dono.

## Pré-requisitos

- `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` aberto.
- Run real ou `docker compose config` disponível; sem execução, a revisão é leitura e deve dizer isso.
- Baseline de observabilidade do sistema (sinal, limiar, dono) na página.

## Passos

1. **Gatilho e escopo.** Um workflow por gatilho; `ci.yml` agrega domínios. Workflow novo só com motivo
   que o existente não cobre.
2. **Permissão.** `permissions:` mínimo no topo e por job; `write` só no job que publica; PR de fork sem
   segredo. `write-all` é bloqueio.
3. **Pin e proveniência.** Action por SHA com comentário de versão; imagem com tag por SHA, provenance e
   SBOM; `:latest` só de `develop`.
4. **Verificação de documentação única.** Job de documentação chama `make doc-build`, não comando
 paralelo que o ambiente local não reproduz.
5. **Cache e concorrência.** Chave por lockfile, sem segredo no cache, `concurrency` cancelando run velho;
   cache que serve artefato de outro commit é bloqueio.
6. **Caminho de falha.** O que acontece quando o job falha, quando a imagem não sobe e quando o rollback é
   preciso. `continue-on-error`, `|| true` e `if: always()` sem justificativa escondem falha.
7. **Compose e Make.** `build:` fora do Compose base; overlay de ferramenta e dev separados; alvo de make
   que só chama o CLI, sem lógica duplicada.
8. **Observabilidade.** Serviço expõe `/health` e `/ready`; log estruturado sem PII; métrica com unidade;
   trace com correlação; alerta com limiar, janela e dono. Sinal novo sem dono não entra.
9. **Segredo.** Nome no workflow, valor em secret; nada em YAML, log, artefato ou mensagem de Slack.
10. **Prove o que deu para provar.** `docker compose config`, run verde, mensagem no canal, rollback por tag.
    O que não rodou vira limitação explícita.

## Prova por item

<!-- prova-por-item: devops -->
| Critério | Norma dona | Prova |
|---|---|---|
| gatilho, permissão, concorrência, timeout e matriz | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §12.1 | `.github/workflows/ci.yml` |
| action e imagem fixadas | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §5 | `make doc-build` |
| check obrigatório | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §2 | `.github/workflows/ci.yml` |
| cache e artefato | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §4 | `.github/workflows/ci.yml` |
| build estrito da documentação | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §12.1 | `make doc-build` |
| falha | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §9 | `gh run view` |
| deploy, smoke e rollback | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §3 | tag anterior sobe com `TAG=<sha> docker compose up -d --no-build` |
| notificação | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §7 | `.github/actions/resultado/action.yml` |
| sintaxe do workflow | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §2 | `actionlint` |
| log | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §7 | `docker compose config` |
| métrica | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §7.2 | `docker compose config` |
| sinal e dono | `wyd-docs/docs/sistemas/wyd-db/arquitetura/retencao-e-capacidade.md` §8 | `git grep -n "Q-CAP-3" -- wyd-docs/docs/sistemas/wyd-db/arquitetura/` |
| health e ready | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §3 | `docker compose config` |
| dashboard | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §7.2 | `docker compose config` |

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `gh run view --log-failed` | primeira falha real do run | sem `--watch` em laço |
| `docker compose config` | validar Compose sem subir | não prova runtime |
| `make doc-build` | build estrito do site (links e âncoras) | não prova pipeline nem imagem |
| Slack (integração) | conferir notificação no canal | leitura; envio só com pedido |
| `github-actions-docs` (cloud) | sintaxe e permissão oficiais | a regra do projeto é a página dona |

Contrato completo em `usar-ferramentas`.

## Como verificar

| Alegação | Prova |
|---|---|
| workflow válido | actionlint e run real |
| permissão mínima | bloco `permissions` revisado job a job |
| action fixada | SHA com versão comentada |
| imagem serve | smoke HTTP na tag publicada |
| rollback existe | `TAG=<sha> docker compose up -d --no-build` provado contra tag existente |
| sinal útil | amostra de log/métrica e alerta com dono |
| notificação chegou | mensagem no canal, não só `gh` verde |

## Quando parar e perguntar

- A mudança exige secret novo, runner self-hosted ou serviço pago.
- O check obrigatório de branch protection muda.
- O alerta depende de limiar que nenhum documento mediu.
- A revisão pede publicar, promover ou fazer deploy.

## Armadilhas

- **Action em `@v3`** e permissão `write-all`.
- **Job que roda código de PR com escrita.**
- **Cache que guarda credencial** ou artefato de outro commit.
- **Alerta sem dono** e dashboard morto.
- **Dizer "CI verde"** sem olhar o job que falhou ou a notificação do canal.
