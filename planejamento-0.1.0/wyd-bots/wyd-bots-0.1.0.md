> Pergunta: "em que estado está o `wyd-bots` hoje e o que falta para ele rodar como QA de verdade?"
> Público: QA, arquitetura e desenvolvimento do `wyd-bots`
> Dono: equipe do `wyd-bots`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`lacunas.md`](lacunas.md); [`requisitos.md`](docs/specs/requisitos.md); [`proposta-decisoes-bots.md`](docs/proposta-decisoes-bots.md); `crates/wyd-bots/`
> Revisado em: 2026-12-14

**Estado:** execução. As fatias `F1`–`F3` foram entregues em **2026-12-04** (QA de processo, carga e
convivência). A reorganização em camadas é **proposta** de 2026-12-14: as fases `B0`–`B6` só abrem com o
aceite do dono.

## 1. Escopo

Robôs de QA: cenário, bot, ambiente, execução e relatório, sem acoplar o teste ao processo real. O
`wyd-bots` consome o codec do `wyd-protocol` e o servidor do `wyd-server`; não decide regra de jogo.

## 2. O que existe

As medições de módulo, teste e cobertura estão na §2 do
[`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) (`V`, 2026-12-14). Esta página
não repete número.

## 3. Decisões do dono (2026-12-14)

| Decisão | Como fica |
|---|---|
| Perfil de carga | 100 bots por runner, em job noturno |
| Primeiro cenário | login |
| Porta de ambiente | `environment` |
| Piso de cobertura | CI desce de 85% para 80% na fase `B4`; ramo em 75% |
| Teto de arquivo | 300 linhas, com guarda |

## 4. O que falta

- **Aceite do plano**: o dono marca a linha do `wyd-bots` na §1 do `checklist-aceite-donos.md`; depois
  disso a fase `B0` abre.
- **Servidor real no Compose** para o cenário de convivência.
- **EPROD/`LPRT-03`** para o cenário de fio — sem captura do handshake, o cenário fica em `H`.

## 5. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | fonte: camadas, fases `B0`–`B6`, alvos de teste e critério de saída |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão |
| [`requisitos.md`](docs/specs/requisitos.md) | contrato de cenário e de relatório |
| [`proposta-decisoes-bots.md`](docs/proposta-decisoes-bots.md) | registro das decisões `Q-BOT-*` |

## 6. Como verificar

```bash
cargo nextest run -p wyd-bots --tests        # alvos contrato e sistema
make doc-build                                # link e âncora do site
```

O registro do que saiu desta árvore em 2026-12-14 está em
[`LIMPEZA-2026-12-14.md`](../LIMPEZA-2026-12-14.md) §8.12.
