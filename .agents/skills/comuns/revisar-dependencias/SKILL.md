---
name: revisar-dependencias
description: Audita dependências Rust, Python e Node do WYD — versões desatualizadas, duplicatas, licenças, manutenção, supply chain e plano de atualização — sem atualizar às cegas. Use ao adicionar lib, investigar CVE, planejar atualização ou revisar lockfile.
---

# Revisar dependências

Dependência é código de terceiro no seu build. Atualizar sem medir troca um risco por outro; não
atualizar também é decisão.

## Quando usar

- Nova dependência, CVE, licença ou lockfile alterado.
- Suspeita de versão desatualizada ou duplicata.
- Planejamento de atualização de crate/pacote.

## Quando não usar

- Mudança de código sem dependência.
- Upgrade de produção sem janela e rollback definidos.

## Entrada

- Manifestos/lockfiles e política `wyd-ops/deny.toml`.
- Comandos disponíveis: `cargo tree --duplicates`, `cargo audit`, `cargo deny`, `uv lock --check`,
  `npm audit`.

## Passos

1. Liste dependências diretas e o motivo de cada uma; dependência sem uso é candidata a remoção.
2. Meça versão instalada, última compatível e maior versão; registre a fonte/data.
3. Procure duplicata de major, crate abandonado, licença incompatível e feature desnecessária.
4. Leia o changelog/breaking change antes de propor upgrade; separe patch, minor e major.
5. Defina plano: atualização isolada, teste, rollback e dono; não misture com feature.
6. Rode auditoria e `cargo deny`/`npm audit`; trate falha, não silencie.
7. Entregue tabela com atual, alvo, risco, esforço e prova.

## Como verificar

| Alegação | Prova |
|---|---|
| a versão está desatualizada | comando + saída + data |
| o upgrade é compatível | changelog e teste/gate verde |
| não há duplicata desnecessária | `cargo tree --duplicates` |
| licença é aceita | `cargo deny`/política e justificativa |
| não há CVE conhecida | `cargo audit`/`npm audit` e data |

## Quando parar e perguntar

- O upgrade exige major, mudança de contrato ou nova feature.
- A licença é nova ou ambígua.
- A correção depende de versão ainda não publicada.

## Armadilhas

- Rodar `cargo update` e commitar lockfile sem ler diff.
- Atualizar tudo no mesmo PR.
- Ignorar dependência transitiva.
- Adicionar lib para uma função de dez linhas.
- Aceitar CVE "porque não é explorável" sem registrar o porquê.
