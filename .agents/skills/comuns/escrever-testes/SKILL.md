---
name: escrever-testes
description: Escolhe o nível de prova e escreve o teste no WYD — unidade, integração, contrato ou ponta a ponta — para Rust, Python e Next.js, determinístico e falhando sem a correção. Use ao fechar DoD, cobrir bug, criar fixture ou decidir se precisa de PostgreSQL, cliente ou navegador.
---

# Escrever testes

Teste é prova, não ritual. Primeiro se decide **o que** precisa ser provado e em que nível; depois se
escreve o menor teste que falha sem a correção. O nível errado custa tempo e não prova nada: unidade que
mocka o banco não prova migration, e E2E que repete a unidade só deixa o CI lento.

## Quando usar

- Fechar DoD de issue que muda comportamento.
- Bug reproduzido: o teste nasce vermelho e fica verde com a correção.
- Fixture, seed ou dado de teste que precisa de dono.
- Decidir se a prova exige PostgreSQL, cliente real ou só função pura.

## Quando não usar

- DDL e série de migrations: `provar-schema`.
- Pacote contra o cliente: `provar-contra-cliente`.
- Cenário de carga: `implementar-bot`; balanceamento: `implementar-simulacao`.
- Revisar teste de outra pessoa: `revisar-codigo` com o eixo de testes.

## Pré-requisitos

- Critério de aceite escrito, com entrada e saída esperada.
- Nível de teste previsto na página do sistema e em
  `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` (limiar e pirâmide são do documento).
- Ferramenta disponível: `cargo test`, alvos `make rust-test-*`, `make next-test-*`, `npm` do portal e `make py-test` da automação Python.

## Passos

1. **Nomeie a prova.** Uma frase: "dado X, a operação devolve Y" ou "com o dado inválido, a rota responde
   400". Sem essa frase, o teste ainda não sabe o que prova.
2. **Escolha o nível mínimo que prova.**
   - **unidade** — função pura, regra, parser, DTO; sem rede, banco, relógio real ou arquivo temporário;
   - **integração** — crate/CLI com PostgreSQL, Compose ou árvore real; marcada como tal;
   - **contrato** — API, migration, pacote ou schema que outro sistema consome;
   - **qualidade** — guarda estática do código (teto de 300 linhas, camadas, pureza, nomenclatura): mora em `tests/qualidade/` em todos os projetos, nunca em `tests/contrato/` ou `tests/unidade/`; não testa comportamento de negócio;
   - **ponta a ponta** — fluxo completo com cliente ou navegador; só quando o risco está na integração.
3. **Rust.** `#[cfg(test)]` no módulo para unidade; `crates/<crate>/tests/` quando o `Cargo.toml` já
   declara o alvo; guardas estáticas no alvo `tests/qualidade.rs` com os assuntos em `tests/qualidade/`. Teste que exige PostgreSQL usa a feature `pg` e roda no PostgreSQL local já
   atualizado (Compose `db`): exporte os DSNs das variáveis do `.env` (`WYD_DB_TEST_URL`/
   `WYD_DB_TEST_DSN`, `WYD_ADMIN_TEST_URL`, `WYD_DB_URL_ADMIN`, `WYD_SERVER_TEST_URL`, `DATABASE_URL`)
   sem imprimir valores; não suba ambiente descartável. Teste destrutivo (`TRUNCATE`, `down/up` de
   migrations) usa uma base local separada no mesmo PostgreSQL (ou o alvo pede banco vazio/cluster
   sem papéis); nunca aponte o `down/up` para o banco `wyd` de desenvolvimento. Sem DSN, o alvo não
   roda e a falta é registrada, nunca `#[ignore]` silencioso.
   Testes de processo do `wyd-admin` e o E2E `fronteira-papel` herdam o ambiente do shell: rode-os
   com `RUST_TEST_THREADS=1` (o harness usa `TRUNCATE`) e sem `WYD_SERVER_CONTROL_URLS` herdado
   quando o valor não respeita o formato aceito pelo binário; o E2E real do portal usa
   `WYD_ADMIN_BIN` e as DSNs da base local separada (`DATABASE_URL`, `WYD_ADMIN_DB_URL`,
   `WYD_TEST_ADMIN_URL`, `SESSION_SECRET`).
4. **Python.** A automação do cliente mora em `wyd-client/automacoes/` e roda com `uv`/pytest:
   `make py-test` (unidade e contrato), `make py-test-windows` (suite completa no Windows) e
   `make py-cov` (piso de 80% total e 90% em `dominio/`). No WSL, use os alvos do Makefile em vez
   de `uv run pytest` direto no shell de login: eles trocam `TMPDIR`/`--basetemp` do DrvFs para
   `/var/tmp/wyd-pytest` (ext4, fora do repositório) e limpam o resíduo. Scripts Python fora dessa pasta seguem a skill
   `escrever-codigo-python`. Teste que dirige o cliente real registra o que não rodou; não
   simule a tela para chamar de E2E real.
5. **Next.js.** Use os alvos do Makefile: `make next-test-unit`, `make next-test-integration` e
 `make next-test-e2e`; o build é `make next-build`. A suíte mora em `wyd-portal/tests/`.
6. **Um comportamento por teste.** Arrange/act/assert curto; nome descreve o comportamento, não o método.
   Teste que verifica cinco coisas falha uma vez e esconde quatro.
7. **Falhe sem a correção.** Rode o teste antes do conserto e confirme a mensagem; depois da correção,
   confirme o verde. Teste que nasce verde não prova a mudança.
8. **Torne determinístico.** Sem `sleep`, sem ordem implícita de `HashMap`/`set`, sem data real. Sorteio,
   relógio e id entram por parâmetro ou semente fixa; porta e arquivo temporário são únicos.
9. **Cubra a fronteira.** Entrada vazia, inválida, limite, sem permissão e repetição idempotente. O caso
   triste é o que o bug usa.
10. **Deixe a evidência.** Comando, saída e o que não rodou (PostgreSQL, cliente, navegador). "Testei
    localmente" não é prova; cobertura só vale com o limiar do documento dono.

## Prova por item

<!-- prova-por-item: testes -->
| Critério | Norma dona | Prova |
|---|---|---|
| unidade Rust | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §2 | `make rust-test-unit` |
| integração Rust | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §2 | `make rust-test-integration` |
| contrato | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §3 | `crates/wyd-db/tests/contrato/` |
| qualidade | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §3.1 | `crates/<crate>/tests/qualidade/` |
| Next.js | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §3 | `make next-test-unit` / `make next-test-integration` / `make next-test-e2e` |
| determinismo | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §8 | duas execuções de `cargo test --workspace --exclude wyd-launcher-ui` com o mesmo resultado |
| fixture e factory | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §4 | `crates/<crate>/tests/` (factory do sistema) |
| falha sem a correção | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §8 | teste vermelho antes, verde depois, no PR |
| rastreabilidade do DoD | `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §2 | `gh issue view` |
| cobertura | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §6 | `make rust-cov` |
| não executado | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §11 | lista no PR/comentário da issue |

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `cargo test` (e `cargo llvm-cov` para cobertura) | unidade, integração e doc Rust | `--locked` no CI; workspace na raiz; sem `nextest` |
| `make rust-test-unit` / `make rust-test-integration` | atalhos do Makefile | integração usa o PostgreSQL local via DSN do ambiente; sem credencial, registre |
| `make next-test-*` / `make next-cov` | unidade, integração, e2e e cobertura do portal | requer o ambiente do portal |
| `uv run pytest` em `wyd-client/automacoes/` | unidade, contrato e Windows da automação (`make py-test`, `make py-cov`) | testes Windows exigem host Windows; registre o que não rodou |
| `provar-contra-cliente` | pacote contra cliente real | fora do escopo desta skill |
| `freebuff-sequential-thinking` | decidir nível de prova com trade-off | plano no PR |

Contrato completo em `usar-ferramentas`.

## Como verificar

| Alegação | Prova |
|---|---|
| teste prova a mudança | vermelho antes, verde depois, com a mensagem |
| nível certo | sem banco/rede na unidade; integração marcada |
| determinístico | duas execuções seguidas com o mesmo resultado |
| no lugar previsto | arquivo na pasta de teste do sistema |
| suíte inteira | comando do crate/CLI com saída e código de retorno |
| o que faltou | alvo não executado nomeado, com o motivo |

## Quando parar e perguntar

- A prova exige PostgreSQL, cliente, navegador ou serviço que não está disponível.
- O critério de aceite não existe ou é ambíguo: é requisito, não teste.
- O teste exige runner, dependência ou fixture nova no projeto.
- A mudança de comportamento é tão ampla que o nível de prova vira decisão de arquitetura.

## Armadilhas

- **Teste que espelha a implementação** e passa mesmo com a regra errada.
- **`sleep` e polling** para "esperar" assíncrono.
- **Mock do que se quer provar**: mockar o banco e chamar de teste de migration.
- **Teste no root** ou fora da pasta prevista pelo sistema.
- **Pular teste** e chamar de verde; `#[ignore]` sem issue e motivo é dívida escondida.
- **Cobertura como meta** sem caso de fronteira.
