# Estratégia de testes — planejamento transversal

> Pergunta: "quais padrões de teste, fixtures, mocks, stubs, cobertura e integração com CI o projeto precisa para provar capacidade, não só linha?"
> Público: Desenvolvimento, QA, arquitetura e agentes
> Dono: frente `wyd-ops` (padrão transversal); cada sistema é dono de seu `plano-de-testes.md`
> Base: `AGENTS.md` §5 e §8; `wyd-ops/docs/specs/requisitos.md` (`RF-OPS-001`, `RF-OPS-003`, `RF-OPS-004`, `RF-OPS-007`, `RNF-OPS-005`); `wyd-ops/docs/arquitetura/componentes.md`; `wyd-ops/docs/planos/plano-de-testes.md`; `wyd-ops/auditoria-de-organizacao.md` §2–§3
> Revisado em: 2026-12-02

**Estado:** proposto (2026-11-25). Planejamento; nenhum teste, fixture, mock, stub ou código foi criado por este documento.

## 1. Escopo e dono

Este documento define o padrão transversal de testes. Ele não substitui o `plano-de-testes.md` de cada sistema, que continua dono de alvos, dado, isolamento e comando. Ele também não implementa teste, não cria pasta de teste e não fecha lacuna de organização por si só.

## 2. Pirâmide e níveis

| Nível | O que prova | Dono típico | Dado |
|---|---|---|---|
| Unitário | função pura, regra, parsing, validação | sistema dono | dado construído em memória |
| Contrato | fronteira entre sistemas, schema, pacote, API | sistema dono + consumidor | golden, fixture ou contrato versionado |
| Integração | colaboração entre componentes e banco/ambiente | sistema dono | ambiente efêmero e seed controlado |
| Sistema | fluxo ponta a ponta, deploy, rollback, carga | `wyd-ops` + sistema dono | ambiente descartável por execução |
| E2E | portal e cliente em navegador real | `wyd-portal`, `wyd-client` | Playwright |
| Propriedade | invariantes e casos aleatórios quando houver regra determinística | sistema dono | gerador reproduzível |

Regra: teste de linha não substitui capacidade provada. A matriz de rastreabilidade do `wyd-db` é o modelo de como ligar requisito, página, capacidade e teste.

## 3. Alvos por sistema (referência)

| Sistema | Plano de teste | Estado medido |
|---|---|---|
| `wyd-db` | `wyd-db/docs/guia-teste/` e `wyd-db/docs/planos/plano-de-testes.md` | 10 alvos no `Cargo.toml`, **23 testes de sistema** (13 `sistema_pg`, 7 `runner_pg`, 3 `reversibilidade_pg`) e **13 de contrato sem banco** (9 `contrato_migrations`, 1 `contrato_api_migrate`, 3 `contrato_api_provision`); **27 de 39** capacidades cobertas (2026-12-02) |
| `wyd-launcher` | `wyd-launcher/docs/planos/plano-de-testes.md` | **6 alvos e 30 testes** em `crates/wyd-launcher/tests/` (descoberta automática, sem `[[test]]`) |
| `wyd-ops` | `wyd-ops/docs/planos/plano-de-testes.md` | **26 arquivos e 319 casos Python** e **2 arquivos Node com 40 casos** (`notificacao.test.mjs` e `e2e-fronteira.test.mjs`), medidos em 2026-12-07; a quebra por arquivo é da página dona; contrato, integração e sistema planejados, sem arquivo |
| demais 10 sistemas | `docs/planos/plano-de-testes.md` por sistema | `wyd-admin` tem **4** testes unitários e `wyd-server` **5**, ambos em `src/`; os outros 8 seguem planejados, com **0 testes implementados** e nenhum `[[test]]` |

Medido em 2026-11-29: `grep -c '^\[\[test\]\]' crates/<sistema>/Cargo.toml`, `find crates/<sistema>/tests -name '*.rs'` e
`grep -c '#\[test\]\|#\[tokio::test'` nos alvos. Fonte de organização: `wyd-ops/auditoria-de-organizacao.md` §2–§3;
o estado de suíte é desta medição.

## 4. Centralização de fixtures, mocks e stubs

- Fixtures e factories moram em um ponto central por sistema (`tests/common/` ou equivalente), não espalhadas em cada teste.
- Dados de teste têm factory; proibido ID mágico, `sleep` como sincronização e estado global entre testes.
- Mocks/stubs são usados para isolar fronteira, não para esconder regra de negócio.
- Contratos entre sistemas usam golden ou fixture versionada; mudança de contrato exige atualização explícita do golden.
- Dado externo (captura, cliente, seed) não entra no repositório como segredo; entra como artefato documentado e curado.
- Cada teste declara o que prova, o dado usado e o comando que o executa.

## 5. Isolamento e dados

- Ambiente efêmero por execução em CI.
- Banco de teste com seed aplicado e descartado ao fim.
- Proibido dependência de ordem entre testes.
- Proibido estado global mutável compartilhado.
- Teste que falha por ambiente instável deve ser corrigido ou removido; não pode virar `SKIP` silencioso.
- Evidência de teste é saída de comando, não afirmação de intenção.

## 6. Cobertura e gates

- Cobertura mínima de 85% por sistema, medida no gate do sistema.
- No `ci.yml`, a cobertura de `wyd-db` passou a ser **bloqueante** no job `coverage-db` em 2026-12-07 (PostgreSQL 17, todos os alvos por estado de banco, piso de 85% de linha), com o gate do sistema fechado — `D-02 = B` executada; a medição de então ficou em 61,90% sem os dois `bin/`, e o job reprovava até a cobertura subir. A lacuna fechou em 2026-12-07 com o alvo `unidade` e o caso de recusa de grant em `sistema_pg`: **88,28%** (2320 de 2628, remedido depois das seeds) no mesmo recorte, com `bin/` e `tests/` fora e o filtro aplicado no relatório do job — o recorte é só código de produção de `crates/wyd-db/src`. O arquivo `src/identidade.rs`, que só tinha `#[cfg(test)]` inline (fora do recorte de integração), passou a ser coberto por `tests/unidade/identidade.rs`. O `wyd-launcher` aplica o mesmo piso desde 2026-11-27 (`wyd-launcher/docs/planos/plano-de-testes.md` §Cobertura).
- `cargo audit` e `cargo deny` são bloqueantes desde já.
- Para Python do site (`mkdocs==2.0.dev6`), usar `pip-audit`/hash em item separado; não entra em `cargo audit`.
- Gate de documentação (`docker compose --profile gate run --rm gate`) continua obrigatório e independente de cobertura.
- Cobertura de linha não substitui capacidade provada: 12 de 39 capacidades do `wyd-db` ainda não têm teste executado (2026-12-02).

## 7. Integração com CI

| Etapa | Onde | O que roda |
|---|---|---|
| PR | `ci.yml` | gate editorial e censos (`gate-docs`); fmt e `clippy+unit` por crate, cobertura (`wyd-db` e `wyd-launcher` com piso de 85% de linha) e audit/deny; build e fumaça da imagem do site (`imagem-docs`) |
| sistema | gate do sistema (a fechar) | cobertura bloqueante, capacidades e rastreabilidade |
| release | a definir | deploy em staging, rollback e smoke |

Fonte: `pipeline-ci-cd.md` §3–§4.

## 8. Anti-padrões proibidos

- Teste que apenas aumenta porcentagem sem provar capacidade.
- `sleep` como sincronização.
- ID mágico sem factory.
- Estado global entre testes.
- `SKIP` silencioso.
- Mock de regra de negócio para fazer teste passar.
- Segredo em fixture, log ou artefato de teste.
- Teste que depende de dado externo não curado.

## 9. Skills que o agente deve carregar

| Trabalho | Skill | Quando |
|---|---|---|
| Planejar sistema ou frente | `planejar-sistema` | antes de escrever teste ou plano |
| Auditar página ou plano antes de aceitar | `auditar-planejamento` | antes de declarar `aceito` |
| Redação de documentação de teste | `escrever-documentacao` | ao redigir guias e planos |

Fonte: `wyd-ops/docs/arquitetura/ia-e-skills.md`.

## 10. Cruzamento com auditoria e especificação

| Referência | Relação com este documento |
|---|---|
| `wyd-ops/auditoria-de-organizacao.md` §2–§3 | 13 sistemas organizados; `wyd-ops` tem os contratos O1–O5 aprovados; este padrão não fecha a organização por si só |
| `wyd-ops/docs/specs/requisitos.md` (`RF-OPS-001`, `RF-OPS-003`, `RF-OPS-004`, `RF-OPS-007`, `RNF-OPS-005`) | CI, ambiente efêmero, monitoramento, gate e cobertura |
| `wyd-ops/docs/arquitetura/componentes.md` (`ci`, `ambiente`, `monitoramento`, `gate`) | unidades e invariantes de teste de infraestrutura |
| `wyd-ops/docs/planos/plano-de-testes.md` | alvos de teste por nível no `wyd-ops` |
| `wyd-db/docs/guia-teste/` | padrão de teste do piloto (parcial) |
| `AGENTS.md` §8 | cobertura mínima, pirâmide, proibições e E2E |

## 11. Decisões abertas (não decididas por este documento)

1. **Escopo da cobertura bloqueante** — respondida em 2026-12-07: `D-02 = B` executada no job `coverage-db` (por sistema, ao declarar o gate fechado), com o `wyd-launcher` já fechando o piso no próprio crate desde 2026-11-27.
2. **Dono da fixture central** — quem mantém `tests/common/`.
   - Opções: A) sistema dono do domínio; B) `wyd-ops` como padrão transversal; C) biblioteca compartilhada em crate comum.
   - Recomendação: A para dado de domínio; B para padrão e convenção.
3. **E2E** — ferramenta e dono.
   - Opções: A) Playwright para portal/cliente e Rust para os demais; B) tudo em Rust; C) tudo em Playwright.
   - Recomendação: A, conforme `AGENTS.md` §8.
4. **Teste de propriedade** — quando introduzir.
   - Opções: A) apenas fórmulas determinísticas do `wyd-sim`; B) também parser/protocolo; C) todos os sistemas.
   - Recomendação: A primeiro, depois B.

## 12. O que esta página não cobre

- Plano de teste específico de cada sistema.
- Implementação de teste, fixture, mock ou stub.
- Gate de documentação em si.
- Baseline de segurança, monitoramento e deploy: ver `baseline-seguranca-monitoramento-deploy.md`.
- Pipeline de CI/CD detalhado: ver `pipeline-ci-cd.md`.
