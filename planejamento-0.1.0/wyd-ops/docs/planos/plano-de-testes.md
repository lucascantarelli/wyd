> Pergunta: "como o `wyd-ops` prova CI, imagem, ambiente e deploy sem inventar métrica?"
> Público: QA e desenvolvedor do `wyd-ops`
> Dono: equipe do wyd-ops
> Base: `AGENTS.md` §8; `wyd-ops/docs/index.md`; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-11-30

**Estado:** proposto (2026-11-25). Os testes unitários entraram em 2026-11-26 com o `notificacao` e a transição de estado; desde 2026-11-30 a transição roda em `pytest` (`tests/test_issue_status.py`) e o Node ficou só com o `notificacao`. Dos alvos da tabela, os três do nível unitário têm arquivo, e contrato, integração e sistema continuam sem arquivo.

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `gate`, `config`, `issue status` | comando, configuração e transição de estado da issue | funções puras; o da transição em `pytest` |
| Contrato | `tests/contrato/` | (n/a) | — |
| Integração | `tests/integracao/` | smoke de ambiente | ambiente efêmero |
| Sistema | `tests/sistema/` | deploy, rollback | GitHub Pages/servidor |
| E2E | (n/a) | — | — |
| Propriedade | (n/a) | — | — |

**Medido em 2026-12-06 (`V`):** a suíte Python tem **29 arquivos** e **365 casos**, em pastas que espelham o pacote (`tests/gate/checks/`, `tests/pr/`, `tests/issue/`, `tests/labels/`, `tests/docs/`) e um arquivo de teste por domínio do gate — `tests/test_skill_contract.py` (44, contrato de skills), `tests/test_github.py` (9, retry, `Retry-After` e escrita sem repetição), `tests/gate/checks/test_lacunas.py` (10, lacuna e bloqueio de decisão), `tests/gate/checks/test_hoje.py` (15, `hoje`), `tests/gate/checks/test_capacidades.py` (14, censo de capacidades), `tests/gate/checks/test_alvos.py` (13, alvos e comando do crate), `tests/gate/checks/test_antiskip.py` (10, marcador de pulo, guarda de ambiente, matriz ligada e `#[ignore]` fora do aceite), `tests/gate/checks/test_workflows.py` (13, workflow e job citados), `tests/issue/test_status.py` (16, transição de estado e retry na fronteira HTTP), `tests/gate/checks/test_censos.py` (12, censo de fontes e atos), `tests/pr/test_metadata.py` (15, metadados de PR), `tests/gate/checks/test_pinos.py` (11, política de pin), `tests/gate/checks/test_testes.py` (18, coleta, contagem de testes citada, coletor real e prova), `tests/gate/checks/test_caminhos.py` (8, caminho citado), `tests/gate/checks/test_links.py` (20, links, âncoras, cabeçalho e redirects), `tests/gate/test_comum.py` (5, `Workspace` e runner), `tests/gate/checks/test_layout.py` (6, árvore de arquivos), `tests/gate/checks/test_ide.py` (18, chave do editor com origem, formatador explícito, task/launch com alvo vivo e JSONC com chave repetida), `tests/gate/checks/test_ambiente.py` (14, variável lida e fora do modelo, chave sem README, nome órfão e modelo duplicado), `tests/test_config.py` (5, `Settings`, a raiz descoberta e o exit 2 do CLI), `tests/test_cli_saida.py` (14, saída do CLI escapa markup em todos os pontos que interpolam texto dinâmico: gate, docs, PR, labels, issue e prova — `[[test]]` e `[rust]` chegam intactos, a cor própria continua formatando), `tests/gate/checks/test_issues.py` (5, inventário de páginas de issue), `tests/gate/checks/test_contagens.py` (4, contagens e `RF`/`RNF`), `tests/gate/checks/test_skills.py` (9, skill no roadmap, referência e artefato de aposentadas), `tests/gate/checks/test_rotulos.py` (4, rótulo de área × pasta de topo e × crate), `tests/gate/checks/test_provas.py` (15, contrato das tabelas de prova e manifesto de lacunas), `tests/labels/test_drift.py` (14, deriva entre catálogo e GitHub) e `tests/docs/test_build.py` (21, preparação da área de trabalho, stubs, comando do Zensical, publicação por sobrescrita e arquivo em uso) —, e o Node tem **2 arquivos** com **40 casos** (`tests/node/notificacao.test.mjs`, relatório do run, e `tests/node/e2e-fronteira.test.mjs`, guarda de CI do harness de fronteira — medido em 2026-12-07). Contados como **alvos desta tabela**, os três do nível unitário têm arquivo — `gate` (`tests/gate/checks/test_*.py`), `config` (`tests/test_config.py`) e `issue status` (`tests/issue/test_status.py`) —; `tests/contrato/`, `tests/integracao/` e `tests/sistema/` são planejados, sem pasta. `pr metadata`, o contrato de skills e o relatório do run têm teste e não são linhas desta tabela.

O `frescor` entrou em 2026-12-06 com `tests/test_frescor.py` (3, data de hoje, item sem frescor e data vencida).

## O que cada teste precisa provar

1. **CI:** workflow verde em PR; permissões mínimas; pin por SHA.
2. **Imagem:** build reproduzível; sem segredo.
3. **Ambiente:** up/down; seed aplicado; sem estado global.
4. **Monitoramento:** métricas presentes; log sem payload/PII.
5. **Segredos:** varredura de segredo no repo.
6. **Deploy:** deploy em staging; rollback validado.
7. **Gate:** `docker compose --profile gate run --rm gate` verde; censos coincidem.
8. **Transição de issue:** `estado/*` trocada em uma requisição, `unlabeled` sem outra label e eco do
   próprio bot ignorado (`wyd-ops/tests/issue/test_status.py`).

## Isolamento

- Testes em ambiente efêmero por execução.
- Proibido `sleep` como sincronização.
- Cobertura mínima de 85% onde aplicável.

## Comandos

```bash
uv run --project wyd-ops --frozen pytest wyd-ops/tests -q
node --test wyd-ops/tests/node/*.test.mjs   # arquivos, não o diretório (Node 24)
docker compose --profile gate run --rm gate
make prova-testes   # prova do domínio `testes`: perturba cada citação e exige reprovação
```

## CI, cobertura e monitoramento

- **CI:** `.github/workflows/ci.yml` valida Compose e o job `gate-docs` roda o gate; o deploy continua manual e fora do CI até a implementação de F3/F4 e a aplicação de `OPS-04`.
- **Cobertura:** A cobertura é de gate e de artefato: pipeline, imagem, ambiente, monitoramento, segredo e rollback precisam de execução registrada; não há percentual de linha sem crate.
- **Monitoramento:** Status do gate, build da imagem, deploy, `ready` do servidor, Prometheus/Loki e alertas do baseline. A página `baseline-seguranca-monitoramento-deploy.md` é o dono dos limiares e do que ainda não foi executado.
- **Critério verificável:** o comando de teste e o gate de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

CI, imagem, ambiente, monitoramento, segredos e deploy verdes; gate verde; `RF-OPS` numerados; nenhuma lacuna de organização aberta. O dashboard existe e o registro de lacunas vive em `docs/lacunas.md`.
