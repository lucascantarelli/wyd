> Pergunta: "em que estado está o `wyd-bots` hoje e o que falta para ele rodar como QA de verdade?"
> Público: QA, arquitetura e desenvolvimento do `wyd-bots`
> Dono: equipe do `wyd-bots`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`lacunas.md`](lacunas.md); [`requisitos.md`](docs/specs/requisitos.md); [`proposta-decisoes-bots.md`](docs/proposta-decisoes-bots.md); `crates/wyd-bots/`
> Revisado em: 2026-12-15

**Estado:** execução. As fatias `F1`–`F3` foram entregues em **2026-12-04** (QA de processo, carga e
convivência). O plano de camadas foi aceito em 2026-12-15 e a fase `B0` foi aplicada no mesmo dia:
`environment` virou porta + adaptador local e a matriz de cenários foi publicada; a `B1` foi aplicada
também em 2026-12-15, a `B2` extraiu `modelo/` e `dominio/` puros e a `B3` criou portas, `aplicacao/` e
`bootstrap/` com execução por dublê e falha isolada (37 testes verdes: 19 lib, 7 contrato, 11 sistema);
`B4`–`B6` seguem pendentes.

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
| Porta de ambiente | `porta/ambiente` + `adaptador/ambiente/local` (`B0`, 2026-12-15) |
| Piso de cobertura | CI desce de 85% para 80% na fase `B4`; ramo em 75% |
| Teto de arquivo | 300 linhas, com guarda |

## 4. O que falta

- **Aceite do plano**: concluído em 2026-12-15 (`checklist-aceite-donos.md` §2); a `B0` já foi executada.
- **Servidor real no Compose** para o cenário de convivência.
- **`B1` feita (2026-12-15):** 29 testes verdes, incluindo relatórios fixos, limites de perfil, servidor
  falso com status variados, falha isolada e despacho dos três cenários; cenários de processo não sorteiam.
- **`B2` feita (2026-12-15):** 37 testes verdes; cenário, passo, expectativa e veredito em `modelo/` e
  `dominio/` puros, avaliação separada de execução; domínio compila sem rede; helper HTTP interno
  compartilhado pelos três bots.
- **`B3` feita (2026-12-15):** 37 testes verdes (19 lib, 7 contrato, 11 sistema); `porta/{ambiente,cliente_jogo,relogio,saida_relatorio}`,
  `adaptador/cliente/http` e `aplicacao/{executar_cenario,executar_carga,executar_convivencia}` criados;
  `bootstrap/{configuracao,processo}` lê `WYD_BOTS_*` e compõe as portas; `main.rs` ficou fino; dublês de
  cliente/relógio provam execução sem socket e falha de um bot sem derrubar o lote; módulos antigos removidos.
- **`B4`–`B5`**: cliente CPSock e cenários de jogo (login primeiro), bloqueados por `EPROD`/`LPRT-03` na
  parte de fio; `B6` (guarda de importação/teto e docs) segue após a `B5`.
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
o corte documental §8.12.
