> Pergunta: "como impeço um teste de passar sem rodar e como sei que a capacidade foi coberta?"
> Público: Desenvolvedor, QA e revisor de PR
> Dono: equipe do `wyd-db`
> Base: `wyd-db-0.1.0.md` §5.9 e §6.13; `plano-de-testes.md`; `plano-de-qualidade-e-gates.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02) — a regra de §2 vale, mas **não tem mais verificador automático**: o
gate do `wyd-ops` foi removido em 2026-12-14 (`ADR-OPS-0023`). A conferência é leitura da árvore
`crates/wyd-db/tests/**`, com `arquivo:linha` na prova.

A regra é curta: **`SKIP` não é resultado**. Teste que não roda por variável ausente deve falhar
nomeando a variável; teste que não roda por falta de banco não entra no aceite. O gate de capacidade é
por `CAP-nn`, não por percentual de linha. A matriz de capacidades está escrita em
`specs/regras/capacidades.md` — **39** capacidades, **24** cobertas por teste executado (2026-12-02) —;
esta página não a repete nem inventa cobertura.

## 1. O que reprova

| Sinal | Por que reprova | Correção |
|---|---|---|
| `#[ignore]` novo no caminho de aceite | o teste existe, mas não roda | remover o ignore ou justificar em issue separada, fora do aceite |
| `SKIP`/`skip!` por env ausente | ausência de ambiente vira verde falso | falhar nomeando a variável (`WYD_DB_TEST_URL`) |
| filtro que exclui o alvo | a suíte parece verde sem o cenário | rodar o alvo completo no aceite |
| teste que só verifica `is_ok()` | não prova efeito nem erro esperado | verificar estado, código e mensagem |
| golden gerado na hora | compara o código com ele mesmo | golden versionado e revisado |
| teste que lê a mesma fonte que produz | tautologia | usar fixture independente ou valor esperado explícito |

`SKIP` silencioso inclui `if env::var(...).is_err() { return; }` e variantes que devolvem sucesso. O
teste deve falhar com mensagem que diga qual variável falta e qual alvo precisa dela.

## 2. Como o gate detecta

A regra era o domínio `antiskip` do `wyd-ops gate` (`WYDDB-034`), removido em 2026-12-14. Ela rodava
**sem banco, sem `cargo` e
sem CI** — ele lê o fonte do aceite como texto, do mesmo jeito que o gate documental lê as páginas:

```bash
grep -rn '#\[ignore\]' crates/ --include='*.rs'   # conferência manual da regra de §2
```

| Passo do desenho | O que o gate faz | Onde |
|---|---|---|
| 1 | reprova `#[ignore]`, `SKIP`/`skip!` e guarda `if env::var(..).is_err() { return; }` (ou `Ok(())`) em `crates/wyd-db/tests/**/*.rs` | estático |
| 2 | reprova leitura de `DATABASE_URL` no fonte do teste; a DSN tem nome próprio | estático |
| 3 | **não** executa os alvos: quem falha nomeando a variável é o harness (`WYD_DB_TEST_URL`/`WYD_DB_TEST_DSN`), provado em runtime por `CAP-22` | `sistema_stack_caps` |
| 4 | compara a tabela de `tests/index.md` §2 com as linhas `CAP-nn` da matriz, nos dois sentidos | estático |
| 5 | reprova linha `CAP-nn` sem cenário ou sem alvo, e alvo do índice sem capacidade | estático |

A isenção de um alvo sem linha própria de `CAP` é **da página dona**: `reversibilidade_pg` só passa porque
a matriz escreve que ele "não tem linha de `CAP` própria". O gate lê essa frase; ele não carrega lista de
exceções no código. Cada uma das nove formas de violação tem fixture em
`wyd-ops/tests/gate/fixtures_antiskip.py`, e o teste do próprio gate roda com
`uv run --project wyd-ops pytest wyd-ops/tests/gate/checks/test_antiskip.py`.

**Medido em 2026-12-02:** `PASS` sobre a árvore real — 13 fontes do aceite varridas, 39 linhas `CAP-nn` e
7 alvos no índice. O que o gate **não** faz: rodar o alvo de contrato e conferir que ele não pulou arquivo
(passo 1 da rotina de §4) — isso continua sendo a execução do alvo, não a leitura do fonte.

## 3. Cobertura por capacidade

| Unidade | O que significa | Como entra no aceite |
|---|---|---|
| `CAP-nn` | uma capacidade observável do banco | linha na matriz, ligada a requisito e alvo |
| alvo | um `Cargo.toml` de teste | precisa cobrir ao menos uma capacidade |
| cenário | um caso nomeado dentro do alvo | prova a capacidade com entrada e resultado |
| requisito | `RF-DB`/`RN-DB`/`RNF-DB` | aponta para a capacidade, não para “teste genérico” |

A matriz `CAP-nn → alvo → cenário → requisito` existe em `specs/regras/capacidades.md` e é o único lugar
onde uma capacidade pode ser declarada coberta. Coberta quer dizer **cenário executado e verde** — linha
escrita na matriz é planejamento, não cobertura; e nenhuma capacidade se declara coberta por intuição.

## 4. Rotina de aceite

1. Rodar o alvo de contrato e conferir que ele não pulou nenhum arquivo.
2. Rodar o alvo de sistema com banco descartável e DSN nomeada.
3. Conferir que o teste novo falha quando o defeito é reintroduzido (mutação manual mínima).
4. Verificar que não há `#[ignore]`/`SKIP` novo no diff.
5. Registrar a capacidade coberta e a evidência na issue.
6. Se a capacidade não estiver na matriz, ela entra na matriz antes de o teste ser aceito: capacidade
   fora da matriz não pode ser marcada como coberta.

## 5. O que esta página não cobre

- **Cobertura percentual e meta numérica:** a regra é por capacidade, não por linha.
- **CI real:** o pipeline roda desde 2026-11-26 (`../../../wyd-ops/docs/devops/index.md`); o gate de §2
  roda no `gate fast` local e no job documental, mas **não** foi amarrado a um job de CI próprio — não há
  workflow novo por decisão de escopo de `WYDDB-034`.
- **A matriz `CAP-nn` em si:** é de `specs/regras/capacidades.md`; esta página só diz quando uma
  capacidade pode ser chamada de coberta.
- **Teste de carga e caos:** não há volume nem ambiente medido.
