---
name: revisar-ci-cd
description: Revisa pipelines, workflows, actions, permissões, cache, matrizes, checks obrigatórios e caminho de deploy/rollback do WYD. Use ao alterar `.github/`, investigar job vermelho, propor melhoria de build ou revisar release.
---

# Revisar CI/CD

Pipeline é contrato de entrega: o check verde precisa provar o que promete, sem permissão sobrando nem
falha escondida.

## Quando usar

- PR que toca workflow, action, Compose, imagem ou script de CI.
- Job vermelho, intermitente ou lento.
- Proposta de novo check, cache, matriz ou deploy.

## Quando não usar

- Código de produção sem impacto no pipeline.
- Deploy real: exige autorização e janela do dono.

## Passos

1. Leia o gatilho, `permissions`, concorrência, timeout e matriz. Diga o que o job prova.
2. Confira action/imagem fixada por SHA/digest e origem; ação de terceiro sem pin reprova.
3. Verifique se o check é obrigatório e não tem filtro de caminho que o deixe "Expected".
4. Reproduza a falha localmente ou no run; leia o primeiro erro útil, não reexecute às cegas.
5. Avalie cache, artefato, retenção e custo no plano gratuito.
6. Confirme deploy, smoke, rollback e notificação; rollback sem tag/SHA não é plano.
7. Entregue achados com arquivo:linha, impacto e correção; se for decisão, proponha ADR.

## Como verificar

| Alegação | Prova |
|---|---|
| o check prova o comportamento | job, comando e artefato nomeados |
| permissão é mínima | bloco `permissions` e segredo usado |
| action está fixada | SHA de 40 hex ou action local |
| o job falhou pelo motivo citado | trecho do log e reprodução local |
| rollback funciona | tag/SHA publicado e smoke/HTTP quando aplicável |

## Quando parar e perguntar

- A mudança exige permissão, secret, runner ou deploy de produção.
- O check novo depende de serviço externo ou cota.
- O pipeline precisa de decisão de arquitetura (workflow híbrido, imagem, registry).

## Armadilhas

- `continue-on-error` para esconder falha.
- Aumentar timeout sem achar a causa.
- Cache que serve artefato velho.
- Check obrigatório com `paths:` e PR eterno em Expected.
- Deploy sem smoke ou rollback.
