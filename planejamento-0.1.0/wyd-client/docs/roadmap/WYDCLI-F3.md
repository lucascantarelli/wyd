# WYDCLI-F3 — Decodificação dos binários do cliente

> Pergunta: "o que a fatia F3 entrega, do que ela depende e como sei que terminou?"
> Público: pesquisa (RE), arquitetura, curadoria do `wyd-db` e QA
> Dono: equipe do `wyd-client`
> Base: `docs/roadmap/roadmap.md` fatia F3; `docs/specs/formato-itemlist-e-itemname.md`; `docs/specs/formato-inititem.md`; `docs/specs/formato-skilldata.md`; `docs/specs/formato-mixlist.md`; `docs/specs/formato-object.md`; `LCLI-06` (fechada em 2026-12-03)
> Revisado em: 2026-12-03

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F3 — Decodificação
**Fase:** 2
**Prioridade:** P1

## Contexto

O seed `0017` do `wyd-db` está bloqueado por dado, não por DDL: o catálogo de itens só existe nos
`.bin` do cliente. A fatia F3 fecha essa frente arquivo por arquivo, com layout provado pela estrutura
do arquivo e cada campo com domínio medido, sem reaproveitar decodificador do `deprecated/`. O procedimento de decodificação é a skill do sistema
em `../skills/execution/decodificar-binario/SKILL.md`, com `medir-cliente` para a identidade do arquivo.

As páginas donas de `ItemList.bin` e `Itemname.bin` estão fechadas campo a campo
(`formato-itemlist-e-itemname.md`); `InitItem.bin` tem estrutura e semântica fechadas
(`formato-inititem.md`); `SkillData.bin` tem 248 registros de 96 B e `Mixlist.bin` tem duas tabelas
medidas (`formato-skilldata.md`, `formato-mixlist.md`). `object.bin` foi medido e a hipótese de tabela
de nomes foi refutada (`formato-object.md`).

## Entregável

Página dona por arquivo decodificado, cada uma com conta do arquivo, codificação provada, tabela
offset × tipo × campo × domínio e lista do que segue em `H`; os enums que o cliente não carrega ficam
em lacuna própria, não em suposição.

## DoD

- [x] `InitItem.bin` com estrutura, codificação e semântica fechadas em 2026-12-03 (`PosX`, `PosY`, `ItemIndex`, `Rotate`); `LCLI-07` fechada, restando só o ângulo visual de `Rotate` `0…3`.
- [x] `SkillData.bin` (192 B + 4 B) com página dona e domínio de cada campo medido; o trailer de 4 B fica sem nome e os campos sem nome de negócio.
- [x] `Mixlist.bin` com layout e pares medidos; a tabela A (100 × 2.656) está fechada, a tabela B (100 × 64) tem a fronteira de struct declarada em aberto.
- [x] `object.bin` inspecionado: 512 KiB contínuos, sem charset nem tabela de nomes; a premissa "nomes de mapa" foi refutada e o DoD corrigido, sem inventar nomes.
- [x] Toda página nova passa em `make gate-fast` e cita `V`/`H` com dono; nenhum valor inventado.
- [x] `0017` desbloqueado por dado e por política: nome e colunas numéricas com fonte citada; `LCLI-06`
      fechou em 2026-12-03 com `grade`, `unique` e nome vencedor provados no legado.

Os cinco itens fecham a leitura dos arquivos e o seed não está mais bloqueado: a política de `grade`,
`unique` e nome vencedor está registrada e aplicada ao `0017`; o resíduo (`unique` 145…148 e blocos de
`extra`) fica opaco, sem valor semeado.

## Fora de escopo

distribuir ou versionar conteúdo do cliente; escrever o seed dentro desta fatia; mexer no schema;
captura de protocolo (é `wyd-protocol`).

## Depende de

`LCLI-06` fechada em 2026-12-03 (política de `grade`, `unique` e nome vencedor); `LCLI-07` fechada na mesma data. Cliente 7662 local (já disponível); nada de captura.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `auditar-planejamento` |
| `skills_complementares` | `writing-plans`, `escrever-documentacao` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída dos comandos do DoD no PR, com as páginas donas linkadas no índice do sistema e `make gate`
verde na `develop`. Para `object.bin`, a evidência é a refutação medida da premissa de nomes de mapa,
não uma tabela de nomes inventada.
