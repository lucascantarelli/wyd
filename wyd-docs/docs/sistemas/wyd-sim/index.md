# wyd-sim — visão geral

> Pergunta: "o que o `wyd-sim` calcula e por que ele é separado do `wyd-core`?"
> Público: Desenvolvedor novo, QA e produto
> Dono: equipe do wyd-sim

**Estado:** vigente (2026-12-15); `S0`, `S1` e `S2` aplicadas (o piso de 90% no CI não foi alterado: CI intacto).

O `wyd-sim` concentra o **cálculo** do jogo em funções puras e determinísticas: dano, chance, curva
de nível, experiência, drop e cooldown. Foi separado do `wyd-core` para que a regra (quando aplicar)
e a fórmula (quanto resulta) tenham donos distintos, e para que a fórmula seja provável por vetor de
entrada e saída, sem subir servidor.

## O que ele não faz

| Fora | Dono |
|---|---|
| decidir quando a fórmula é aplicada | `wyd-core` |
| carregar e versionar o dado de conteúdo | `wyd-db` (`content`) |
| equilibrar o jogo | produto |
| formatar ou arredondar para a tela | `wyd-portal` / `wyd-protocol` |

## Garantia central

Mesma entrada, mesma saída. Nenhuma fórmula lê banco, relógio, ambiente ou estado global — se
precisa de um valor do mundo, ele entra como parâmetro.

## O que falta

`LSIM-01`–`LSIM-04` fecharam pelo dono; `LSIM-05`–`LSIM-07` seguem bloqueadas por decisão do dono e
`LSIM-09` espera a fonte antes da `S3`. A versão do cálculo (`LSIM-02`) foi decidida por `Q-SIM-2` = A —
cada fórmula carrega `formula_version` próprio, registrado no cabeçalho do fixture junto do
`content_version` usado. A localização/formato dos vetores (`LSIM-03`) foi decidida por `Q-SIM-3` = A e
está implementada para dano, acerto e drop em `tests/fixtures/sim/` (8 + 7 + 9 vetores), com leitura em
`tests/comum/mod.rs` e teste em `tests/contrato/fixtures.rs`. A `S0` removeu `economy` e `movement` do
crate até a `S3` e tirou `fixtures` de produção. As fórmulas puras de dano, acerto, drop, regeneração,
progressão, aritmética e cenário existem em 25 `.rs` em `src/`, com 2 alvos (`contrato`, `propriedade`) e
42 testes verdes (22 lib, 19 contrato, 1 propriedade); a tabela de EXP vem do conteúdo, não é inventada.
A `S1` cobriu zero, saturação/overflow, arredondamento, erros e fixou `FORMULA_VERSION = 1`,
`CONTENT_VERSION = 7` e o hash do cenário de referência; a `S2` extraiu `modelo/` e `dominio/` puros,
separou acerto de dano e deixou `scenario` sem cálculo, chamando `aplicacao/resolver_ataque`. O que falta
é fechar `S3`–`S5` e obter o vetor dourado de balanceamento. Esta página não afirma coeficiente, curva nem faixa
de dano.

## Limite desta documentação

- Não afirma número de balanceamento: valor sem fonte é hipótese, não regra.
- Não mede desempenho de cálculo: nada foi executado.

## Decisões em aberto

`LSIM-01`–`LSIM-04` foram decididas pelo dono, com o registro em
`Decisões do `wyd-sim (`planejamento-0.1.0/wyd-sim/docs/proposta-decisoes-sim.md`), e não são reabertas. A
decisão de `LSIM-03` já tem fixtures para dano, acerto e drop; `LSIM-08`/`LSIM-09` seguem fora do crate
até a `S3`, e `LSIM-10` fica com o conteúdo. O estado de cada lacuna continua em `lacunas.md`.

## Mapa de páginas

Este mapa garante que toda página de `docs/` seja alcançável a partir deste índice; a pasta dona continua sendo a fonte do conteúdo.

### arquitetura

- [componentes](arquitetura/componentes.md)
- [adr/index](arquitetura/adr/index.md)

### planos

- `reorganizacao-em-camadas` (`planejamento-0.1.0/wyd-sim/docs/planos/reorganizacao-em-camadas.md`)
- `plano-de-testes` (`planejamento-0.1.0/wyd-sim/docs/planos/plano-de-testes.md`)
- `metricas` (`planejamento-0.1.0/wyd-sim/docs/planos/metricas.md`)

### specs

- `requisitos` (`planejamento-0.1.0/wyd-sim/docs/specs/requisitos.md`)
