# Gap Inventory — wyd-db, wyd-admin, wyd-portal

Data: 2026-12-12. Base: os cinco planos referenciados e o estado real do repositório.

## wyd-db

### Executado (V)
- Reorganização W2 (renomeação migracao/provisionamento) concluída.
- W3 (domínio, porta, adaptador, aplicação) concluída: árvore-alvo presente em `crates/wyd-db/src/`.
- W4 (absorção) concluída: agregados absorvidos; sqlx removido de src/.
- W1 (divisão do SQL) concluída (2026-12-12): `adaptador/postgres/pg.rs` (628 linhas) dividido em `personagem.rs`, `sessao.rs`, `entrega.rs`, `economia.rs`. `mod.rs` atualizado, todas as referências `pg::` substituídas. Build verde.
- Planos marcados como aceito em 2026-12-12.

### Gaps / pendências
1. **W0 (páginas) — NÃO executado.** Páginas da árvore-alvo (`src/erro.md`, `src/modelo.md`, `src/pool.md`, `src/dominio/<agregado>.md`, `src/porta/<agregado>.md`, `src/adaptador/postgres/<agregado>.md`, `src/aplicacao/<caso>.md`) não foram escritas. 36 páginas antigas de `src/migrate/*`/`src/provision/*` deveriam virar `substituído`.
2. **W5 (limpeza) — pendente.** `repo/` já removido (virou porta/ + adaptador/). Reexports e páginas antigas precisam de revisão final.
3. **B2 (modelagem e integridade) — NÃO executado.** Revisão por agregado, CHECK/FK/trigger, ddl-confirmado.md atualizado.
4. **B3 (série nova) — NÃO executado.** Série 0001–00NN só de estrutura, dado fora. 39 arquivos com 19.119 linhas de conteúdo misturadas.
5. **B4 (seeds) — NÃO executado.** Partição seeds/{dev,staff,personagens,conteudo,mercado,portal,admin}.sql não existe. seeds/dev.sql tem 50 linhas. Variáveis WYD_SEED_STAFF* não declaradas.
6. **B5 (segurança e docs) — NÃO executado.** GRANT por schema, retenção, páginas, ADRs.
7. **Índice de custódia** `ix_market_escrow_listing_retido` (§4.3 da auditoria) não existe em ddl-confirmado.md.
8. **Consultas restantes** do admin/portal não medidas (§4.4).
9. **0039 não documentada** como página de migration (migrations-checklist.md marca parcial).
10. **Violação de teto de 300 linhas:** migracao/aplicacao/executor.rs (878), porta/mercado.rs (835), porta/controle.rs (463), porta/conteudo.rs (444), migracao/erro.rs (406), migracao/serie/arquivo.rs (383), porta/moderacao.rs (365), migracao/serie/sql.rs (350), porta/conta.rs (311).
11. **Testes de sistema (repo_casos.rs, sistema_stack_caps.rs) não compilam** — chamam `grants::aplicar` que não existe (deveria ser `apply_effect` via adaptador, com conversão de PedidoConcessao). Pré-existente.

### Dead code / obsoleto
- Páginas antigas `src/migrate/*` e `src/provision/*` (36 páginas) deveriam estar `substituído`.
- `adaptador/postgres/pg.rs` removido (dividido em W1).

### Ordem de execução wyd-db
B0 (aceito ✓) → W0 (páginas) → W1 (feito ✓) → W2 (feito) → W3 (feito) → B1 (feito) → B2 (modelagem) → B3 (série nova) → B4 (seeds) → B5 (segurança/docs) → W5.

## wyd-admin

### Executado (V)
- Estrutura em camadas presente.
- sqlx movido para dev-dependencies.
- ADR-ADM-0003 aceito.
- tests/guarda.rs com 3 testes.
- Portal path corrigido.
- Planos marcados como aceito.

### Gaps / pendências
1. **P4 (fronteira wyd-db) — NÃO executado.** src/banco/ ainda existe com 11 arquivos com SQL direto.
2. **P5 (limpeza e documentos) — parcial.**
3. **P6 (guarda) — parcial.**
4. **0039 documentada** — migrations-checklist.md marca parcial.
5. **Violação de teto de 300 linhas:** dominio/conteudo/dto.rs (395), dominio/canal/configuracao.rs (332).
6. **G1 prova de ponta a ponta** incompleta.

### Dead code / obsoleto
- src/banco/*.rs são adaptadores que deveriam estar no wyd-db (P4).

### Ordem de execução wyd-admin
P0 (feito ✓) → P1 → P2 → P3 → P4 → P5 → P6.

## wyd-portal

### Executado (V)
- Estrutura em camadas presente.
- Módulos mortos removidos.
- Caminho plano aplicado.
- typecheck verde.
- E2E portado para 9 arquivos por assunto, todos < 300 linhas.
- E2E admin, mercado, personagem passando após correções.
- Planos marcados como aceito.
- Mock admin armory agora resolve item_catalog e skill_catalog/skill_lineage.
- next.config ganhou headers X-Robots-Tag para /personagem/*.

### Gaps / pendências
1. **P4 (fronteira gateway, G1–G5) — NÃO executado.** src/banco/db.ts ainda existe. Gateway central não implementado.
2. **P5 (limpeza e documentos) — NÃO executado.**
3. **P6 (guarda) — NÃO executado.**
4. **Playwright UI E2E — NÃO implementado.**
5. **Violação de teto de 300 linhas:** aplicacao/caso_de_uso/mercado/leilao.ts (314), anuncios.ts (314).
6. **Alias de idioma** em src/bff/dominio/erros.ts e src/auth/validation.ts.

### Dead code / obsoleto
- src/banco/db.ts — adapter SQL que deve sair após G5.
- src/admin/client.ts — pode ser consolidado.

### Ordem de execução wyd-portal
P0 (feito ✓) → P1 (feito ✓) → P2 → P3 → P4 → P5 → P6.

## Prioridade global (wyd-db → wyd-admin → wyd-portal)

1. **wyd-db W0** (páginas da reorganização) — escrever as 30+ páginas de src/ da árvore-alvo.
2. **wyd-db B2** (modelagem/integridade) — desbloqueia B3/B4/B5.
3. **wyd-db B3** (série nova) — reescrever série 0001–00NN só de estrutura.
4. **wyd-db B4** (seeds) — partição de seeds.
5. **wyd-db B5** (segurança/docs) — GRANT por schema, retenção, ADRs.
6. **wyd-db W5** (limpeza) — reexports, páginas antigas substituído.
7. **wyd-admin P4** (mover SQL para wyd-db).
8. **wyd-admin P5** (limpeza/docs).
9. **wyd-admin P6** (guarda).
10. **wyd-portal P4** (gateway G1–G5).
11. **wyd-portal Playwright UI E2E**.
12. **wyd-portal P5/P6** (limpeza/docs/guarda).

## Verificação (2026-12-12)
- Build wyd-db (cargo build -p wyd-db): OK.
- Build Next.js (wyd-portal): OK.
- Typecheck (wyd-portal): OK.
- E2E wyd-portal (9 arquivos): todos OK (home, noticias, rankings, item, atlas, busca, personagem, admin, mercado).
- Planos marcados como aceito: 5 arquivos.
- Arquivo morto removido: wyd-portal/src/admin/leitura.ts.
- Debug logging removido de admin.mjs e noticias.mjs.
- Correções de idempotência em mercado.mjs e personagem.mjs.
- Mock admin armory corrigido (resolve item_catalog e skill_catalog/skill_lineage).
- next.config ganhou headers X-Robots-Tag para /personagem/*.
- W1 concluído: pg.rs dividido em 4 arquivos por agregado.

## Aberto
- W0 (páginas) — não executado.
- B2–B5 (wyd-db) — não executados.
- W5 (wyd-db limpeza) — pendente.
- P4–P6 (wyd-admin, wyd-portal) — não executados.
- Playwright UI E2E (wyd-portal) — não implementado.
- Testes de sistema wyd-db (repo_casos, sistema_stack_caps) não compilam — grants::aplicar inexistente (pré-existente).
- 300-line violations em vários arquivos.
