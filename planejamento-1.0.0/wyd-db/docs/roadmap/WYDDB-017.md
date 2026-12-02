# WYDDB-017 — implementar save em lote do personagem

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-1.0.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02) — implementado em `crates/wyd-db/src/transfer/save.rs` e na migration
`0035_game_character_save.sql`; prova em `crates/wyd-db/tests/sistema/repo_casos.rs`.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 4 — filas, save e shutdown


## Contexto

O save do personagem chega ao banco pelo caminho de transferência; gravar campo a campo aumenta o custo e deixa estado parcial quando uma escrita falha.

## Entregável

Definir e implementar o lote de save em `transfer/save.rs`, com uma transação por lote, versão otimista e erro que nomeia o personagem sem expor PII.

## DoD

- [x] `save_grava_tudo_ou_nada`: o lote com `hp > hp_max` recebe `Invariant` e o CAS, a posição e os especiais continuam os da versão anterior.
- [x] `save_duas_versoes_concorrentes_nao_se_sobrescrevem`: a segunda escrita com versão velha recebe `VersionConflict { expected: 0, actual: 1 }`.
- [x] O lote grava só `character`, `status`, `scores`, `special`, `short_skill` e posição; `content_version`, `updated_at`, `deleted_at` e inventário ficam fora.
- [x] O flush é `save::shutdown` (`WYDDB-021`): `shutdown_grava_lote_em_voo` grava os dois lotes e fecha a fila.

## Fora de escopo

Não definir tamanho de lote, timeout ou política de retry; não criar cache de personagem.

## Risco

Um lote grande demais pode segurar transação; sem medição, a issue não fixa um número.

## Depende de

WYDDB-016.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar
Teste de sistema de save (`tests/sistema/repo_casos.rs`) e página `src/transfer/save.md`. A página
`src/transfer-save.md` citada na versão anterior deste roadmap nunca existiu; o caminho correto é o da
árvore `src/transfer/`. Executado em 2026-12-02.
