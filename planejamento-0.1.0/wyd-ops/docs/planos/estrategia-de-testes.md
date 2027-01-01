# Estratégia de testes — planejamento transversal

> Pergunta: "quais padrões de teste, fixtures, mocks, stubs, cobertura e integração com CI o projeto precisa para provar capacidade, não só linha?"
> Público: Desenvolvimento, QA, arquitetura e agentes
> Dono: frente `wyd-ops` (padrão transversal); cada sistema é dono de seu `plano-de-testes.md`
> Base: `AGENTS.md` §5 e §8; `wyd-ops/docs/specs/requisitos.md` (`RF-OPS-001`, `RF-OPS-003`, `RF-OPS-004`, `RF-OPS-007`, `RNF-OPS-005`); `wyd-ops/docs/arquitetura/componentes.md`; `wyd-ops/docs/planos/plano-de-testes.md`; `wyd-ops/auditoria-de-organizacao.md` §2–§3
> Revisado em: 2026-12-23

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

| Sistema | Plano de teste | Estrutura medida (`V`, 2026-12-11) |
|---|---|---|
| `wyd-db` | `wyd-db/docs/guia-teste/` e `wyd-db/docs/planos/plano-de-testes.md` | 6 alvos (`unidade`, `contrato`, `sistema`, `provision`, `runner`, `reversibilidade`); o `Cargo.toml` não tem `[[test]]` |
| `wyd-launcher` | `wyd-launcher/docs/planos/plano-de-testes.md` | 3 alvos (`unidade`, `contrato`, `integracao`) |
| `wyd-admin` | `wyd-admin/docs/planos/plano-de-testes.md` | 1 alvo (`sistema`); feature `pg` com `#![cfg]` em cada assunto; `contrato` é skeleton |
| `wyd-server` | `wyd-server/docs/planos/plano-de-testes.md` | 4 alvos (`contrato`, `integracao`, `sistema`, `e2e`) |
| `wyd-core` | `wyd-core/docs/planos/plano-de-testes.md` | 1 alvo (`unidade`) com três assuntos |
| `wyd-net` | `wyd-net/docs/planos/reorganizacao-em-camadas.md` §5 | 2 alvos (`integracao`, `carga`) |
| `wyd-sim` | `wyd-sim/docs/planos/plano-de-testes.md` | 2 alvos (`contrato`, `propriedade`) |
| `wyd-bots` | `wyd-bots/docs/planos/reorganizacao-em-camadas.md` §5 | 2 alvos (`contrato`, `sistema`) |
| `wyd-protocol` | `wyd-protocol/docs/planos/plano-de-testes.md` | 2 alvos (`contrato`, `integracao`) |
| `wyd-client/tools` | `wyd-client/docs/specs/requisitos.md` (`RNF-CLI`); o plano de teste saiu na poda de 2026-12-14 (`o corte documental` §8.20) | crate `wyd-captura`, membro do workspace; 1 alvo (`integracao`) |
| `wyd-launcher-ui` | `estado`, `comando`, `qualidade` (Windows-only; 66 testes em 3 arquivos, `V` 2026-12-23) | `tests/qualidade/guardas.rs`; sem alvo em Linux |
| `wyd-ops` | `wyd-ops/docs/planos/plano-de-testes.md` | scripts Node em `wyd-ops/scripts/`; contrato, integração e sistema planejados, sem arquivo |

A contagem de testes de cada sistema mora em `ajustes-devops.md` §5.6, com a data da medição; esta
tabela descreve estrutura, que muda com o código, não com a suíte.

Além dos alvos de nível, todo crate Rust membro do workspace tem o alvo `tests/qualidade.rs` com
assuntos em `tests/qualidade/` (teto de 300 linhas, camadas, pureza e nomenclatura). Essas guardas
são qualidade de código, não contrato: não ficam em `tests/contrato/` nem em `tests/unidade/`. Em
Python moram em `wyd-client/automacoes/tests/qualidade/` e no portal em `wyd-portal/tests/qualidade/`.

### 3.1 Estrutura de `tests/` — o padrão

Um alvo = um nível de teste. O arquivo mora em `tests/<nível>.rs`, e o Cargo o descobre sem `[[test]]`.

| Caminho | Papel |
|---|---|
| `tests/<nível>.rs` | alvo do nível; declara os assuntos com `#[path] mod` |
| `tests/<nível>/<assunto>.rs` | um assunto do nível, nomeado pelo domínio que testa |
| `tests/comum/` | harness compartilhado (DSN, pool, factory, helpers) |
| `tests/fixtures/` | dado versionado: golden, schema, tabela binária |

Regras que fecham a organização:

1. **Nível com um assunto só** não ganha pasta: `tests/<nível>.rs` é o próprio teste. Nível com dois ou mais
   assuntos ganha a pasta e o agregador.
2. **Assunto tem nome de domínio** (`ecap`, `controle_http`, `tick`, `custodia`), nunca o nome do nível nem o
   do crate. Um arquivo por assunto.
3. **Alvo extra só com estado próprio**: banco vazio (`reversibilidade`), papel de migração (`runner`),
   cluster sem papéis (`provision`), carga (`carga`) ou processo real (`e2e`). Sem estado próprio, o teste é
   assunto do nível.
4. **Feature vira `#[cfg]` no assunto**, e não `required-features` no manifesto: é o que permite um alvo só
   com vários assuntos condicionados (`pg` do `wyd-admin` e do `wyd-server`).
5. **Suporte comum não é alvo**: `tests/comum/` e `tests/fixtures/` não entram em `[[test]]` nem em alvo.
6. **Skeleton existe antes do teste**: nível já planejado tem o arquivo com `//!` dizendo o que vai provar e
   a página que o descreve. Skeleton sem teste é permitido; teste sem página de plano, não.

### 3.2 Estrutura por crate

| Crate | Alvos | Assuntos |
|---|---|---|
| `wyd-admin` | `sistema`; `contrato` (skeleton) | `sistema/{auditoria,canais,conta,custodia,economia,integracao_pg,kick_broadcast,papel}` |
| `wyd-bots` | `contrato`, `sistema` | um assunto por nível |
| `wyd-core` | `unidade` | `unidade/{classes,skills_quests,tick}` |
| `wyd-db` | `unidade`, `contrato`, `sistema`, `provision`, `runner`, `reversibilidade` | `unidade/{identidade,migrate,repo}`; `contrato/{contrato_api_migrate,contrato_api_provision,contrato_catalogo,contrato_migrations}`; `sistema/{sistema_pg,sistema_sessoes,sistema_requisitos,sistema_stack_caps,seeds_pg,repo_casos}`; `provision/provision_pg`; `runner/runner_pg`; `reversibilidade/reversibilidade_pg` |
| `wyd-launcher` | `unidade`, `contrato`, `integracao` | `unidade/{ciclo-assinatura,rfc8785,wyt}`; `contrato/{assinatura,manifesto,schema,serverlist_golden}`; `integracao/{assinador,atualizacao,patch,serverlist_integracao}` |
| `wyd-launcher-ui` | `estado`, `comando`, `guardas` (Windows-only) | `tests/estado.rs` (13), `tests/comando.rs` (50), `tests/qualidade/guardas.rs` (3); 66 testes no total, sem alvo em Linux |
| `wyd-net` | `integracao`, `carga` | um assunto por nível |
| `wyd-protocol` | `contrato`, `integracao` | `contrato/{pacotes,limites}`; `integracao/roundtrip` |
| `wyd-server` | `contrato`, `integracao`, `sistema`, `e2e` | `contrato/{status,monitoramento,dominio}`; `integracao/{controle_http,http_status,ecap,peer_a1}`; `sistema/{delivery_pg,pin_pg,pin_processo_pg,sessao_pg,sessao_processo_pg,troca_canal_pg}`; `e2e/{processo,composicao,login_do_binario,login_dois_canais,login_com_dsn,pin_sem_log}` |
| `wyd-sim` | `contrato`, `propriedade` | `contrato/{formulas,fixtures}`; `propriedade.rs` (um assunto, sem pasta) |
| `wyd-client/tools` | `integracao` | um assunto por nível |

O padrão antigo misturava três dimensões no mesmo nome de arquivo: nível (`integracao.rs`), assunto (`ecap.rs`)
e entrega (`hardening.rs`). A tabela acima deixa o nível no arquivo do alvo e o domínio no assunto.

## 4. Centralização de fixtures, mocks e stubs

- Fixtures e factories moram em um ponto central por sistema (`tests/comum/` e `tests/fixtures/`), não espalhadas em cada teste.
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
- **Teste que exige banco reprova sem a DSN; ele não pula.** O `make rust-test-integration` roda
  `wyd-ops/scripts/ci/testes-de-integracao.sh`: o script lista a suíte inteira
  (`cargo nextest list --workspace --all-features -E 'kind(test)'`) e separa o que fica fora dos alvos
  de banco do que está dentro deles (`wyd-db` sistema/runner/reversibilidade/provision, `wyd-admin`
  sistema, `wyd-server` sistema). Sem `WYD_DB_TEST_URL` e `WYD_ADMIN_TEST_URL` ele não executa nada —
  sai com 2 e mostra como subir aqui (`docker compose up -d db` e `db-schema-local.sh`). Nenhum teste
  é filtrado, desligado ou reclassificado por isso.
- **A contagem é derivada, não escrita à mão.** O script   mede total e divisão a cada execução; nenhuma contagem escrita
  à mão no texto dele. Quantos dos alvos de banco reprovam sem DSN depende do código de
  cada teste e só aparece rodando: a última medição dessa divisão mora em `ajustes-devops.md` §5.6,
  com a data, e em nenhum outro lugar.

## 6. Cobertura e checks

- Cobertura mínima de 85% por sistema, medida na verificação do sistema.
- No `ci.yml`, a cobertura de `wyd-db` passou a ser **bloqueante** no job `coverage-db` em 2026-12-07 (PostgreSQL 17, todos os alvos por estado de banco, piso de 85% de linha), com a verificação do sistema fechado — `D-02 = B` executada; a medição de então ficou em 61,90% sem os dois `bin/`, e o job reprovava até a cobertura subir. A lacuna fechou em 2026-12-07 com o alvo `unidade` e o caso de recusa de grant em `sistema_pg`: **88,28%** (2320 de 2628, remedido depois das seeds) no mesmo recorte, com `bin/` e `tests/` fora e o filtro aplicado no relatório do job — o recorte é só código de produção de `crates/wyd-db/src`. O arquivo `src/identidade.rs`, que só tinha `#[cfg(test)]` inline (fora do recorte de integração), passou a ser coberto por `tests/unidade/identidade.rs`. O `wyd-launcher` aplica o mesmo piso desde 2026-11-27 (`wyd-launcher/docs/planos/plano-de-testes.md` §Cobertura).
- `cargo audit` e `cargo deny` são bloqueantes desde já.
- Para as dependências Python do site (Zensical), usar `pip-audit`/hash em item separado; não entra em `cargo audit`.
- Verificação de documentação (`make doc-build`) continua obrigatório e independente de cobertura.
- Cobertura de linha não substitui capacidade provada: 12 de 39 capacidades do `wyd-db` ainda não têm teste executado (2026-12-02).

## 7. Integração com CI

| Etapa | Onde | O que roda |
|---|---|---|
| PR | `ci.yml` | verificação editorial e censos (`gate-docs`); fmt e `clippy+unit` por crate, cobertura (`wyd-db` e `wyd-launcher` com piso de 85% de linha) e audit/deny; build e fumaça da imagem do site (`imagem-docs`) |
| sistema | verificação do sistema (a fechar) | cobertura bloqueante, capacidades e rastreabilidade |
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
| `wyd-ops/docs/specs/requisitos.md` (`RF-OPS-001`, `RF-OPS-003`, `RF-OPS-004`, `RF-OPS-007`, `RNF-OPS-005`) | CI, ambiente efêmero, monitoramento, verificação e cobertura |
| `wyd-ops/docs/arquitetura/componentes.md` (`ci`, `ambiente`, `monitoramento`, `verificação`) | unidades e invariantes de teste de infraestrutura |
| `wyd-ops/docs/planos/plano-de-testes.md` | alvos de teste por nível no `wyd-ops` |
| `wyd-db/docs/guia-teste/` | padrão de teste do piloto (parcial) |
| `AGENTS.md` §8 | cobertura mínima, pirâmide, proibições e E2E |

## 11. Decisões abertas (não decididas por este documento)

1. **Escopo da cobertura bloqueante** — respondida em 2026-12-07: `D-02 = B` executada no job `coverage-db` (por sistema, ao declarar a verificação fechado), com o `wyd-launcher` já fechando o piso no próprio crate desde 2026-11-27.
2. **Dono da fixture central** — quem mantém `tests/common/`.
   - Opções: A) sistema dono do domínio; B) `wyd-ops` como padrão transversal; C) biblioteca compartilhada em crate comum.
   - Recomendação: A para dado de domínio; B para padrão e convenção.
   - **Decisão (2026-12-23): A domínio + B padrão.** O sistema dono mantém o dado de domínio; `wyd-ops` mantém o padrão e a convenção transversal. Ainda não há fixture central criada nesta rodada.
3. **E2E** — ferramenta e dono.
   - Opções: A) Playwright para portal/cliente e Rust para os demais; B) tudo em Rust; C) tudo em Playwright.
   - Recomendação: A, conforme `AGENTS.md` §8.
   - **Decisão (2026-12-23): A.** Playwright no portal e Rust nos demais E2E; o cliente real continua na automação Windows local, fora de CI Linux.
4. **Teste de propriedade** — quando introduzir.
   - Opções: A) apenas fórmulas determinísticas do `wyd-sim`; B) também parser/protocolo; C) todos os sistemas.
   - Recomendação: A primeiro, depois B.
   - **Decisão (2026-12-23): A primeiro, depois B.** Começar pelas fórmulas determinísticas do `wyd-sim`; estender ao parser/protocolo depois, sem ampliar para todos os sistemas.

## 12. O que esta página não cobre

- Plano de teste específico de cada sistema.
- Implementação de teste, fixture, mock ou stub.
- Verificação de documentação em si.
- Baseline de segurança, monitoramento e deploy: ver `baseline-seguranca-monitoramento-deploy.md`.
- Pipeline de CI/CD detalhado: ver `pipeline-ci-cd.md`.
