# wyd-sim — visão geral

> Pergunta: "o que o `wyd-sim` calcula e por que ele é separado do `wyd-core`?"
> Público: Desenvolvedor novo, QA e produto
> Dono: equipe do wyd-sim

**Estado:** vigente (2026-12-17); `S0`–`S5` aplicadas (`S3` fechou em 2026-12-17 com `economy`, `movement` e casos de uso; plano de camadas concluído e sem pendente executável restante no sim; o piso de 90% no CI não foi alterado: CI intacto).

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

`LSIM-01`–`LSIM-04` fecharam pelo dono; `LSIM-05`–`LSIM-07` fecharam em 2026-12-06 como decisão de
escopo (as fórmulas/fixtures de forja, gema e RNG seguem por implementar quando houver consumidor) e
`LSIM-09` foi fechada em 2026-12-17 com a adoção da expressão A do questionário como fonte/decisão final. A versão do cálculo (`LSIM-02`) foi decidida por `Q-SIM-2` = A —
cada fórmula carrega `formula_version` próprio, registrado no cabeçalho do fixture junto do
`content_version` usado. A localização/formato dos vetores (`LSIM-03`) foi decidida por `Q-SIM-3` = A e
está implementada para dano, acerto, drop, economia e movimento em `tests/fixtures/sim/` (8 + 7 + 9 + 7 + 8 = 39 vetores), com leitura em
`tests/comum/mod.rs` e teste em `tests/contrato/fixtures.rs`; o cenário de paridade tem fixture própria em
`tests/fixtures/cenario/cenario.json`, lida por `tests/cenario/paridade.rs`. A `S0` tirou `fixtures` de produção; a `S3`
devolveu `economy` (`LSIM-08`, `repasse`) e `movement` (`LSIM-09`, `deslocamento`) com fixtures e casos de uso. As fórmulas puras de dano, acerto, drop, regeneração,
progressão, aritmética, economia, movimento e cenário existem em 36 `.rs` em `src/` (1321 linhas), com 4 alvos (`aplicacao`, `cenario`, `contrato`, `propriedade`),
11 arquivos `.rs` de teste (1083 linhas) e 70 testes verdes (34 lib, 4 aplicação, 1 cenário, 30 contrato, 1 propriedade); a tabela de EXP vem do conteúdo, não é inventada.
A `S1` cobriu zero, saturação/overflow, arredondamento, erros e fixou `FORMULA_VERSION = 1`,
`CONTENT_VERSION = 7` e o hash do cenário de referência; a `S2` extraiu `modelo/` e `dominio/` puros,
separou acerto de dano e deixou `scenario` sem cálculo, chamando `aplicacao/resolver_ataque`; a `S4`
separou `cenario/{entrada,execucao,relatorio}` (mantendo `scenario` como fachada) e provou repetição,
hash `cf856b3680e44e50`, versão e agregação de vida na fixture de paridade; a `S5` adicionou
`tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs` (7 testes): varredura de IO/rede/processo/ambiente
(22 termos) e dependências de produção em `src/`, e teto de 300 em `src/` e `tests/`, reprovando pelo nome
em ordem determinística (300 aceito, 301/302 reprovados), com `cargo doc --no-deps -p wyd-sim` verde.
O plano de camadas está concluído (`S0`–`S5`) e não há item pendente executável no `wyd-sim`; falta apenas
o vetor dourado de balanceamento. Esta página não afirma coeficiente, curva nem faixa
de dano.

## Limite desta documentação

- Não afirma número de balanceamento: valor sem fonte é hipótese, não regra.
- Não mede desempenho de cálculo: nada foi executado.

## Decisões em aberto

`LSIM-01`–`LSIM-04` foram decididas pelo dono, com o registro em
`Decisões do `wyd-sim (`planejamento-0.1.0/wyd-sim/docs/proposta-decisoes-sim.md`), e não são reabertas. A
decisão de `LSIM-03` já tem fixtures para dano, acerto, drop, economia e movimento; `LSIM-08`/`LSIM-09`
foram implementadas na `S3` (com o parâmetro de economia ainda provisório), e `LSIM-10` foi revista
em 2026-12-31: o cálculo oficial do divisor mora em `dominio/drop.rs` (`MobKilled.cpp:2758-2887`) e o
conteúdo segue entregando `Carry` e `content.item_catalog.grade`. `LSIM-05`–`LSIM-07` fecharam em 2026-12-06 como decisão de escopo; o estado de cada lacuna
continua em `lacunas.md`.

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
