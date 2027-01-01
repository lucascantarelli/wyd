# Reorganização de skills — análise e decisão

> Pergunta: "quais problemas a organização de skills do agente tem hoje, o que foi decidido e o que fica para depois?"
> Público: Desenvolvimento, arquitetura e agentes
> Dono: `wyd-ops` (organização) + arquitetura
> Base: `.agents/skills/`; `wyd-ops/docs/arquitetura/ia-e-skills.md`; `wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md`; `AGENTS.md` §7
> Revisado em: 2026-12-01

**Estado:** aceito (2026-12-01, `Q-SKILL-3`; aplicado na mesma data). Planejamento; nenhum segredo,
integração de produção ou configuração de cliente foi alterada.

## 1. Diagnóstico

A árvore chegou a 2026-12-01 com **44 `SKILL.md`** e uma lista fechada de **28 nomes**. O problema não era
o número absoluto: era a **fragmentação por adjetivo**. Sintomas medidos:

| # | Problema | Efeito |
|---|---|---|
| 1 | 14 skills de revisão, uma por eixo (qualidade, SOLID, arquitetura, linguagem, segurança, teste, convenção, ADR, documentação, CI/CD, observabilidade, dependência, requisito, performance) | o agente tinha de escolher entre skills que repetem o mesmo procedimento; a escolha não é verificável por verificação; carregar cinco "por garantia" custava contexto sem achado |
| 2 | nenhuma skill de **geração** de código | a tarefa mais frequente do projeto não tinha padrão antes do edit; o critério só aparecia na revisão, depois do erro |
| 3 | duas fontes para o mesmo trabalho (`documentation-writer` × `auditar-documentacao`; `github-actions-docs` × `revisar-ci-cd`; `python-testing-patterns` × `revisar-testes`) | a página declarava a referência cloud e a regra do WYD ficava fora do caminho |
| 4 | configuração de MCP e integração descrita em cada skill | 20 cópias para corrigir quando o cliente muda; nenhum verificação olha o cloud |
| 5 | 23 skills de sistema declaradas "recurso interno" | uma página de `wyd-server` não podia pedir `implementar-tick`; o campo `skill_principal` só aceitava a lista fechada |
| 6 | revisão de entrega com tabela de 14 skills especializadas | a mesma decisão em dois lugares, com donos diferentes |
| 7 | skills de teste e de revisão de documento duplicadas por sistema (`revisar-documentacao` no `wyd-db`, `revisar-pagina-publicada` no `wyd-docs`) | critério igual, arquivo diferente, correção em dobro |

O que estava certo e foi preservado: skill única por fluxo (`executar-issue`), skill de sistema para
artefato realmente próprio (`escrever-migration`, `implementar-tick`, `provar-contra-cliente`), verificação que
compara lista e formulários, e a regra de que skill é instrução e não fonte de fato.

## 2. Contraproposta adotada

**Uma skill por produto de trabalho.** O eixo de revisão vira seção do parecer, não skill. A geração
entra como skill própria por linguagem/artefato. Ferramenta vira contrato único. O total cai de 44 para
38 arquivos e a lista de 28 para 19 nomes.

| Família | Skills | Por quê |
|---|---|---|
| Ciclo e planejamento | `executar-issue`, `planejar-sistema`, `projetar-arquitetura` | um fluxo, uma decisão estrutural com dono |
| Geração | `escrever-codigo-rust`, `escrever-codigo-python`, `escrever-codigo-nextjs`, `escrever-testes`, `escrever-infra`, `escrever-documentacao` | é o que o agente faz o dia inteiro; o padrão precisa existir **antes** do edit |
| Revisão | `revisar-codigo`, `revisar-documentacao`, `revisar-infra`, `revisar-entrega` | quatro artefatos, quatro pareceres; eixo é seção |
| Auditoria e decisão | `auditar-planejamento`, `manter-adr` | auditoria de planejamento não é revisão de código; ADR tem ciclo próprio |
| Apoio | `usar-memoria`, `pensar-em-etapas`, `usar-ferramentas` | chegam pelo ciclo, não pelo formulário |
| Sistema | 25 skills em `wyd-<sistema>/` | o artefato é daquele sistema; carregadas por `executar-issue` via roteador |

### 2.1 O que foi removido e para onde foi

| Removida | Destino |
|---|---|
| `avaliar-qualidade-de-codigo`, `avaliar-solid-e-acoplamento`, `avaliar-arquitetura-e-padroes`, `revisar-linguagem` | `revisar-codigo` (eixos linguagem e design) + `projetar-arquitetura` |
| `revisar-seguranca`, `revisar-dependencias`, `revisar-performance` | `revisar-codigo` (eixos segurança, dependência e performance) |
| `revisar-testes`, `provar-mudanca` | `escrever-testes` + eixo de teste de `revisar-codigo` |
| `revisar-convencoes`, `revisar-requisitos` | `revisar-entrega` |
| `revisar-ci-cd`, `revisar-observabilidade`, `revisar-workflow` | `revisar-infra` |
| `auditar-documentacao`, `revisar-documentacao` (do `wyd-db`), `revisar-pagina-publicada` | `revisar-documentacao` (comum) |
| `documentation-writer`, `github-actions-docs`, `python-testing-patterns` da lista fechada | seguem no cloud como referência citada em `escrever-documentacao`, `escrever-infra` e `escrever-testes` |

O confronto critério a critério, com dono e prova, está na §7; ele cobre cada uma das 17 removidas e
registra o que não tem norma dona.

## 3. O que **não** foi feito, de propósito

- **Não** criar skill de revisão por sistema: o critério é o mesmo e a página já traz o artefato.
- **Não** colocar MCP/integração em cada skill: `usar-ferramentas` é o contrato; cada skill diz apenas
  qual ferramenta prova o passo.
- **Não** transformar `executar-issue` em 14 skills: o tipo de issue é uma tabela de roteamento dentro
  de um fluxo só.
- **Não** apagar história de issue: as issues substituídas continuam no GitHub com destino registrado em
  `verificacao-de-skills-e-integracoes.md` §2.2.

## 4. Prioridade

| Ordem | Trabalho | Critério de pronto |
|---|---|---|
| P0 | geração por linguagem e revisão consolidada | skill carregada antes do edit, parecer com arquivo:linha e prova |
| P0 | contrato único de ferramenta | nenhuma skill repete configuração de MCP |
| P1 | fechar as issues substituídas no GitHub | issue com comentário de destino e estado coerente |
| P1 | remover do cloud as referências que viraram dono duplicado | lista fechada igual em template e formulários |
| P2 | skill de sistema nova quando a tarefa repetir | linha no roteador e carregador nomeado |
| P2 | medir adoção | PR registra skill e MCP usados; auditoria trimestral |

## 5. Risco e mitigação

| Risco | Mitigação |
|---|---|
| consolidação esconder eixo (segurança, dependência) | eixo é passo obrigatório de `revisar-codigo`, com prova no parecer |
| skill de geração virar receita genérica | cada uma cita crate, CLI, portal, verificação e caminho reais |
| página declarar skill que não existe | verificação `skills` compara lista, formulários, disco e carregador |
| agente carregar tudo | roteador manda uma principal e no máximo uma complementar |
| referência cloud divergir | regra do projeto fica no disco; cloud é citado como referência, não como fonte |

## 6. Como verificar

```bash
make doc-build                                   # Zensical --strict: link e âncora do site
```

A verificação de documento é `make doc-build`; a carga de skill é ato do agente e continua cobrada pelo registro no PR.

## 7. Auditoria de critérios — confronto com as removidas

A verificação de documento hoje é `make doc-build`.

Método: `git show HEAD:<caminho da skill removida>` para as 17 apagadas nesta consolidação e
`git show 78e84722^:...` para `implementar-issue` e `entregar-mudanca`, absorvidas antes por
`executar-issue`. O texto atual das donas foi confrontado com o repositório, não com a memória de quem
escreveu. A coluna **Prova** é o comando, arquivo ou página que o parecer cita; **restaurado** é critério
que voltou ao texto nesta rodada (2026-12-01) e **coberto** é o que já estava antes dela. As três
referências cloud que saíram da lista fechada não foram apagadas e seguem como referência citada; elas
não entram neste confronto.

### 7.1 Código, qualidade e design

| Critério | Origem | Onde vive | Prova | Situação |
|---|---|---|---|---|
| complexidade, aninhamento e ramos | `avaliar-qualidade-de-codigo` | `revisar-codigo`, eixo de qualidade | lint do crate sem `allow` novo e ramos contados no diff | restaurado |
| duplicação que já divergiu | `avaliar-qualidade-de-codigo` | `revisar-codigo`, eixo de qualidade | busca da sequência e teste que cobre as duas cópias | restaurado |
| código morto | `avaliar-qualidade-de-codigo` | `revisar-codigo`, eixo de qualidade | compilador/lint sem aviso e busca por uso | restaurado |
| refatoração preserva comportamento | `avaliar-qualidade-de-codigo` | `revisar-codigo`, eixo de qualidade | teste antes/depois ou teste novo que falha sem a mudança | restaurado |
| classificação bloqueia/melhora/observação | `avaliar-qualidade-de-codigo` | `revisar-codigo` passo 9 | P0–P3 no parecer, com cenário | coberto |
| armadilhas por linguagem (Rust, Python, TS, SQL) | `revisar-linguagem` | `revisar-codigo` passo 2 + `escrever-codigo-<linguagem>` | diff, `clippy`/`ruff`/`tsc` e o item da skill dona; SQL em `escrever-migration` e `revisar-schema` | restaurado (referência) |
| SRP, OCP, LSP, ISP, DIP | `avaliar-solid-e-acoplamento` | `revisar-codigo`, eixo de qualidade | cenário de mudança e teste de contrato por implementação | restaurado |
| coesão, acoplamento, fan-in e fan-out | `avaliar-solid-e-acoplamento` | `revisar-codigo` + `projetar-arquitetura` | imports/consumidores nomeados e grafo | restaurado |
| fronteira, dependência invertida e ciclo | `avaliar-arquitetura-e-padroes` | `projetar-arquitetura` + `revisar-codigo` | contrato publicado e `cargo tree`/imports antes e depois | restaurado |
| padrão real e anti-padrões | `avaliar-arquitetura-e-padroes` | `projetar-arquitetura`, prova por item | cenário concreto que demonstra o problema | restaurado |
| alternativa mais simples e custo | `avaliar-arquitetura-e-padroes` | `projetar-arquitetura`, prova por item | comparação e custo de build, deploy, teste e falha | restaurado |
| superfície pública mínima | `avaliar-solid-e-acoplamento` | `revisar-codigo` + `projetar-arquitetura` | itens públicos e consumidores nomeados | restaurado |
| performance com baseline e ganho medido | `revisar-performance` | `revisar-codigo`, eixo de performance | perfil/benchmark com ambiente, amostra e antes/depois (`LAC-SKILL-04`) | restaurado |
| dependência: versão, CVE, duplicata, licença e upgrade | `revisar-dependencias` | `revisar-codigo`, eixo de dependência | `cargo audit`, `cargo deny`, `cargo tree --duplicates` e política de `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §5.1 | restaurado |

### 7.2 Testes

| Critério | Origem | Onde vive | Prova | Situação |
|---|---|---|---|---|
| caso feliz, limite, erro e regressão | `revisar-testes` | `escrever-testes` passo 9 | arquivo do teste com o caso triste | coberto |
| nível por linguagem (unidade, integração, contrato, e2e) | `revisar-testes`, `provar-mudanca` | `escrever-testes` passos 2–5 e prova por item | `cargo test`, `node --test`, `npm run build` | restaurado |
| determinismo | `revisar-testes`, `provar-mudanca` | `escrever-testes` passo 8 | duas execuções seguidas, sem `sleep` | coberto |
| fixture, factory e isolamento | `revisar-testes` | `escrever-testes` passo 4 e prova por item | dado nomeado, limpeza e ausência de estado global | restaurado |
| falha sem a correção | `revisar-testes` | `escrever-testes` passo 7 | vermelho antes, verde depois, com a mensagem | coberto |
| cobertura versus capacidade | `revisar-testes` | `escrever-testes` passo 10 + `revisar-codigo` | critério do DoD mapeado; limiar de `estrategia-de-testes.md` §6 | restaurado |
| prova na pasta prevista | `provar-mudanca` | `escrever-testes` + `executar-issue` | caminho `crates/<crate>/tests/` ou `tests/` do sistema | coberto |
| comando por stack, inclusive Node | `provar-mudanca` | `escrever-testes`, prova por item | `node --test`, `cargo test`, `npm run build` | restaurado |
| limite declarado (PostgreSQL, cliente, navegador) | `provar-mudanca` | `escrever-testes` passo 10 | alvo não executado nomeado com motivo | coberto |

### 7.3 Documentação

| Critério | Origem | Onde vive | Prova | Situação |
|---|---|---|---|---|
| cabeçalho e estado | `auditar-documentacao`, `revisar-documentacao` (wyd-db) | `revisar-documentacao`, prova por item | molde de `wyd-docs/docs/sistemas/wyd-db/convencoes.md` | restaurado |
| evidência `V`, `H` e `P` | `auditar-documentacao` | `revisar-documentacao`, prova por item | comando/arquivo com data, ID de lacuna e `P` no trecho | restaurado |
| link e âncora | `auditar-documentacao` | `revisar-documentacao` | `make doc-build` no domínio `links` e alvo inspecionado | coberto |
| mapa e navegação | `auditar-documentacao` | `revisar-documentacao` | entrada no mapa e página na navegação montada | coberto |
| página órfã | `auditar-documentacao` | `revisar-documentacao` | busca por links de entrada; a verificação não acusa órfã | restaurado |
| duplicação de valor | `auditar-documentacao` | `revisar-documentacao` | busca no repositório e dono único | coberto |
| censo e contagem | `auditar-documentacao` | `revisar-documentacao` | número do dashboard dono, não da citação | coberto |
| página publicada, rota e URL | `revisar-pagina-publicada` | `revisar-documentacao` + `publicar-pagina` | `build`/`links` PASS e URL conferida | restaurado (referência) |
| artefato gerado | `revisar-documentacao` (wyd-db) | `revisar-documentacao` | correção na fonte, nunca no `.build` | restaurado |

### 7.4 DevOps e observabilidade

| Critério | Origem | Onde vive | Prova | Situação |
|---|---|---|---|---|
| gatilho, permissão, concorrência, timeout e matriz | `revisar-ci-cd`, `revisar-workflow` | `revisar-infra`, prova por item | YAML por job e permissão mínima | restaurado |
| action e imagem pinadas | `revisar-ci-cd` | `revisar-infra` | SHA de 40 hex ou digest com versão comentada | coberto |
| check obrigatório e `paths:` | `revisar-workflow` | `revisar-infra` | nome do check no ruleset e ausência de `paths:` que o deixe *Expected* | restaurado |
| cache, artefato, retenção e custo | `revisar-ci-cd` | `revisar-infra` | chave por lockfile, retenção e plano gratuito | restaurado |
| falha e reprodução | `revisar-ci-cd` | `revisar-infra` | primeiro erro do log e reprodução local | coberto |
| Docker, Compose e Make | `revisar-ci-cd` | `escrever-infra` + `revisar-infra` | `docker compose config` e Makefile como fachada | restaurado |
| deploy, smoke e rollback | `revisar-ci-cd` | `revisar-infra` | tag/SHA, smoke HTTP e `make rollback` | coberto |
| notificação Slack | `revisar-ci-cd` | `revisar-infra` + `executar-issue` | action `resultado` e mensagem lida no canal | coberto |
| sintaxe do workflow | `revisar-workflow` | `revisar-infra` | actionlint no job `workflow-lint` | restaurado |
| log, métrica, trace e health | `revisar-observabilidade` | `revisar-infra` + `escrever-infra` | amostra com serviço, nível e correlação | restaurado |
| sinal e dono | `revisar-observabilidade` | `revisar-infra` | sinal, dono e condição de medição decididos em `Q-CAP-3` | restaurado |
| dashboard e pergunta operacional | `revisar-observabilidade` | `revisar-infra` | painel e consulta que respondem à pergunta | restaurado |
| PII ou segredo no sinal | `revisar-observabilidade` | `revisar-infra` | busca na amostra, valor nunca citado | coberto |

### 7.5 Requisitos, execução e convenções

| Critério | Origem | Onde vive | Prova | Situação |
|---|---|---|---|---|
| requisito, comportamento observável e rastreabilidade | `revisar-requisitos` | `revisar-entrega`, prova por item | ID `RF`/`RN`/`RNF`, página e matriz requisito → teste | restaurado |
| dependência, bloqueio, escopo e DoD | `revisar-requisitos` | `revisar-entrega`, prova por item | link da issue, `## Fora de escopo` e DoD item a item | restaurado |
| lacuna com dono em vez de regra inventada | `revisar-requisitos` | `revisar-entrega` | `<sistema>/lacunas.md` §1 citado | restaurado |
| segurança (oito critérios) | `revisar-seguranca` | `revisar-codigo`, eixo de segurança | tabela de prova por item da skill | restaurado em 2026-12-01 (rodada anterior) |
| convenções (nove critérios) | `revisar-convencoes` | `revisar-entrega`, eixo de convenções | tabela de prova por item da skill | restaurado em 2026-12-01 (rodada anterior) |
| branch, commit, escopo, teste, doc, verificação, PR, checks, merge, board, memória e árvore | `implementar-issue`, `entregar-mudanca` | `executar-issue`, passos 4–12 e prova por item | `git`, `gh pr checks`, `make doc-build`, cartão e `add_observations` | coberto |
| série de migration íntegra | `implementar-issue` | `provar-schema` (referência) | alvo `sistema_pg` sem `NotContiguous` | coberto (referência) |

### 7.6 Lacunas de norma dona

Lacuna aqui é critério que sobrevive na revisão mas não tem página que fixe número, formato ou
execução para citar. A skill mede e nomeia o que falta; não inventa o limite. O conjunto é travado no
manifesto `LACUNAS_ABERTAS`/`LACUNAS_FECHADAS` de `make doc-build`: lacuna
nova, lacuna que some do manifesto e lacuna fechada sem a linha de prova que a substitua reprovam no
verificação. Fechar uma lacuna é escrever a prova e remover o id dos dois lugares, nunca só apagar a linha.

| ID | Critério | O que falta | Dono | Status |
|---|---|---|---|---|
| `LAC-SKILL-02` | assunto do commit | falta uma norma que fixe o formato do assunto; `wyd-docs/docs/contribuir/padroes-de-engenharia.md` §4 se chama "Commit, PR e MR", mas só descreve PR — o formato `<tipo>(<escopo>): <assunto>` é apenas o praticado no histórico | `wyd-ops` | aberta |
| `LAC-SKILL-04` | orçamento de performance | falta orçamento/SLO por sistema; `planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` mede `LNET-01` e `LBOT-03`, mas não fixa teto de latência nem p95 por sistema | arquitetura | aberta |
| `LAC-SKILL-05` | prova E2E do portal | `wyd-portal/tests/e2e/` tem só `.gitkeep` e `wyd-portal/package.json` não tem script de teste nem `@playwright/test`; falta o runner e o primeiro cenário E2E | `wyd-portal` | aberta |

Estas lacunas vivem nesta página porque são de skill, não de sistema. Quando o dono decidir o número ou
o formato, a linha vira prova e a entrada sai da tabela.

### 7.7 Resultado

Zero critério perdido: as 17 skills removidas têm destino, dono e prova nas tabelas 7.1–7.5, incluindo
as duas absorvidas antes por `executar-issue`. Dois critérios foram restaurados por **referência**
(`operar-ci-e-imagem` para workflow e imagem, `provar-schema` para a série de migration) para não
duplicar catálogo; os demais foram escritos na skill dona. Nenhum critério foi restaurado como texto
solto sem dono, e as lacunas acima estão nomeadas em vez de preenchidas com regra inventada. As
lacunas 01 e 03 fecharam com a norma que já existia: a §3 de `praticas-de-engenharia.md` exige teste
preservado e lint verde para complexidade, e a §8 de `retencao-e-capacidade.md` decide sinal, dono e
condição sem limiar numérico; o critério de revisão passou a citar essas normas em vez de pedir um
número que o repositório não tem.

As tabelas 7.1–7.5 não são mais prosa: cada tabela de prova das skills donas tem um marcador
`<!-- prova-por-item: <eixo> -->` e o domínio `provas` da verificação resolve a norma, a âncora e a prova linha
a linha, no `make doc-build` e no `make doc-build`. A contagem medida aparece no resumo do domínio — esta
página não a repete.

## 8. O que esta página não cobre

- Conteúdo integral de cada `SKILL.md`: ler o arquivo.
- Configuração de MCP do cliente: `ia-e-skills.md` §4.2–§4.3.
- Lista fechada e dono do valor: `template-de-issue.md` §3.
- Inventário e casos de aceitação: `verificacao-de-skills-e-integracoes.md` §2 e §5.1.

## 9. Análise crítica da taxonomia (2026-12-02)

> Pergunta: "a taxonomia atual está inflada, sem dono e sem cobertura? o que removar, mesclar, criar ou
> só padronizar?"
> Público: `wyd-ops`, arquitetura, desenvolvimento e agentes
> Dono: `wyd-ops` (organização) + arquitetura (decisão estrutural)
> Base: `.agents/skills/`; `template-de-issue.md` §3; `verificacao-de-skills-e-integracoes.md` §2;
> `AGENTS.md` §7; `make doc-build`
> Revisado em: 2026-12-02

**Estado:** proposta (2026-12-02). Análise medida; nenhuma skill foi removida, mesclada ou renomeada
por esta seção. As decisões D1–D6 são do usuário/arquitetura, não desta página.

### 9.1 O que está medido

| Medida | Valor | Como foi medido |
|---|---|---|
| `SKILL.md` em disco | **38** | `find.agents/skills -name SKILL.md | wc -l` |
| nomes declaráveis | **19** (15 em disco + 4 cloud) | `template-de-issue.md` §3 |
| recursos internos | **28** (3 de apoio + 25 de sistema) | `verificacao-de-skills-e-integracoes.md` §2.1 |
| linhas de skill | **3.139**, mediana 66,5, máximo 150 | `wc -l` em cada `SKILL.md` |
| skills acima de 100 linhas | **12 de 38** | contagem por faixa |
| referências de skill | **1014 medidas**: 923 ao vivo, 91 aposentadas mapeadas, **0 isentas por marcador**; **18** nomes no artefato | domínio `skills`, resumo do `make doc-build` |
| skills sem caminho de norma dona | **4** | nenhuma citação a `wyd-docs/` ou `planejamento-0.1.0/` no `SKILL.md` |
| skills de sistema em pasta plana | **5** | `wyd-admin/`, `wyd-bots/`, `wyd-launcher/`, `wyd-net/`, `wyd-portal/` |
| skills de sistema em pasta por etapa | **15** | `execution/`, `plan/`, `review/`, `test/` |

A árvore tem 18 skills comuns (15 declaráveis + 3 de apoio) e 25 de sistema. O `wyd-db` concentra
**6 das 20** de sistema (30%): `escrever-migration`, `levantar-requisito`, `planejar-onda`,
`revisar-schema`, `provar-schema` e `provisionar-dados-de-teste`.

### 9.2 Problemas, com evidência

| # | Problema | Evidência | Efeito |
|---|---|---|---|
| P0.1 | referência de skill não era resolvida | a rodada anterior achou **14 nomes/71 ocorrências** em duas tabelas de auditoria e os isentou por marcador; esta rodada ampliou os prefixos de verbo avaliar e entregar e achou **18 nomes/91 ocorrências** — os quatro nomes fora do prefixo antigo também eram referência | renomear uma skill deixava ponteiro morto na prosa e nos prompts |
| P0.2 | a isenção era auto-concedida pelo texto | qualquer arquivo podia envolver um nome em `<!-- skill-refs: historico -->` e a verificação aceitava, sem mapa nem resolução; a única prova era o comentário que o próprio autor escrevia | o arquivo checado decidia a própria exceção; nome inexistente passava |
| P0.3 | a aposentadoria deixou de ser dado versionado | o mapa `nome → atual → evidência` e o checker foram removidos na limpeza de 2026-12-14 | referências a skills removidas são históricas e não são mais cobradas por verificação |
| P1.1 | oito sistemas têm prova planejada e zero teste | a matriz da §3 mede casos Python, 30 do launcher e 5 do server; os outros oito têm **0 arquivo de teste** e **nenhum `[[test]]`**. O harness muda em cinco (transporte, tick, domínio, simulação e carga), então receberam skill própria de prova; admin, portal, launcher, docs e ops seguem nas comuns | "mais uma skill por sistema" infla o catálogo sem provar nada; a skill de prova só nasce onde o harness é próprio |
| P1.2 | o contrato de sete seções não é cobrado | `.agents/skills/README.md:88` promete quando usar, quando não usar, pré-requisitos, passos, ferramentas, como verificar e quando parar; medido: `## Quando não usar` em **13/38**, `## Ferramentas` em **11/38**, `## Como verificar` em 37/38 e `## Pré-requisitos` em 37/38; `test_skill_contract.py` só confere `name`, `description` e duplicidade | skill “padronizada” no índice e irregular no arquivo |
| P1.2 | segurança não tem dono de geração | `revisar-codigo:57` tem o eixo de segurança com oito critérios, mas `escrever-codigo-rust` e `escrever-codigo-python` não citam segurança nenhuma vez e `escrever-codigo-nextjs` cita duas; não existe nome de skill de segurança na lista fechada | o agente sabe revisar segurança e não sabe escrever segurança |
| P1.3 | teste por linguagem é uma decisão em aberto, não conteúdo ausente | `escrever-testes:42–47` já separa Rust, Python e Next.js; o repositório mede **testes Rust, **307** Python e **0** Next.js; `LAC-SKILL-05` registra que o portal não tem runner E2E | dividir em três skills pode duplicar o que uma só já cobre; não dividir deixa o eixo explícito só por seção |
| P1.4 | carregador de `revisar-schema` é impróprio e há norma dona ausente | `verificacao-de-skills-e-integracoes.md:87` diz que `revisar-schema` é carregada por `revisar-documentacao`; `provar-schema` e `provisionar-dados-de-teste` se carregam em círculo; **4** skills não citam nenhum caminho de `wyd-docs/` ou `planejamento-0.1.0/` (`manter-adr`, `decodificar-binario`, `provar-schema`, `provar-contra-cliente`) | revisão de DDL chega pelo dono errado e quatro skills não têm página que lhes cobre o critério |
| P1.5 | a sobreposição de revisão é de fronteira, não de quantidade | as quatro donas de revisão somam **510 linhas**; com `auditar-planejamento` (121) e `revisar-schema` (63) são **694**, 22% das 3.139; `executar-issue` e `revisar-entrega` cobrem PR, CI e board; 8 skills repetem a mesma frase de fluxo e 9 repetem “Contrato completo em `usar-ferramentas`” | cortar uma dona perde eixo; manter sem fronteira explícita duplica passo |
| P2.1 | profundidade de pasta é inconsistente | 5 skills de sistema ficam em `wyd-<sistema>/<skill>/` e 15 em `wyd-<sistema>/<etapa>/<skill>/`; o teste aceita as duas | o agente não prevê onde a skill de sistema mora |
| P2.2 | não há limite de tamanho | máximo 150 linhas, 12 skills acima de 100; nenhuma regra diz quando uma seção deve virar skill própria | crescimento volta a criar skill por acúmulo, não por produto |
| P2.3 | a distribuição por sistema é desigual | `wyd-db` tem 6 skills de sistema contra 1 na maioria dos sistemas | o peso do piloto é confundido com padrão para todos |

O que **não** é problema, apesar da impressão de inflação: a lista declarável tem 19 nomes, não 38; os
outros 23 são recursos internos com carregador nomeado. O menu que a issue oferece já foi consolidado
de 28 para 19 em `Q-SKILL-3`, e as quatro donas de revisão substituíram 14 skills de eixo. O excesso
está na **estrutura** (sete seções não cobradas, carregador impróprio, profundidade variável), não em
uma fila de skills de revisão concorrentes.

### 9.3 Contraproposta de taxonomia

Taxonomia alvo, em camadas — sem renomear nenhuma skill existente, porque há 1014 referências medidas em jogo e
os nomes atuais são verbo + produto:

| Camada | Quantas | Donas | Papel |
|---|---|---|---|
| ciclo | 1 | `executar-issue` | executa a issue e roteia o tipo |
| planejamento | 2 | `planejar-sistema`, `manter-adr` | abre/fecha sistema e registra decisão |
| produto | 7 | `escrever-codigo-rust`, `escrever-codigo-python`, `escrever-codigo-nextjs`, `escrever-testes`, `escrever-infra`, `escrever-documentacao`, `projetar-arquitetura` | gera o artefato |
| revisão | 5 | `revisar-codigo`, `revisar-documentacao`, `revisar-infra`, `revisar-entrega`, `auditar-planejamento` | veredito por artefato |
| sistema | 20 | as `implementar-*`, `provar-*`, `escrever-migration`, `publicar-pagina` etc. | regra que só aquele sistema tem |
| apoio | 3 | `usar-ferramentas`, `usar-memoria`, `pensar-em-etapas` | MCP e raciocínio |

Ações propostas, com o que **não** fazer:

| Ação | Objeto | Proposta | Por que | Depende |
|---|---|---|---|---|
| remover | nenhuma | não remover as quatro donas de revisão nem `auditar-planejamento` | cada uma cobre artefato distinto; a soma de linhas é 22%, não uma duplicação de 14 skills | decisão D3 |
| mesclar | `usar-memoria` + `pensar-em-etapas` | uma skill de apoio a MCP, com duas seções | 94 + 68 linhas, ambas carregadas só por `executar-issue`; reduz 38→37 | D3 |
| mesclar | `levantar-requisito` + `planejar-onda` | seções de `planejar-sistema` | 48 + 47 linhas, ambas já carregadas por `planejar-sistema` | D3 |
| mesclar | `provisionar-dados-de-teste` | seção de `provar-schema` | 57 linhas; remove o carregador circular | D3 |
| renomear | nenhuma | manter os nomes atuais | 1014 referências e lista fechada estável; renomear não melhora o produto | — |
| criar | segurança | **não** criar skill agora; incluir seção obrigatória de segurança nas três skills de código e manter o eixo em `revisar-codigo` | o critério de revisão já existe; falta o de geração, que cabe no produto | D1 |
| criar | teste por linguagem | **não** criar três skills agora; manter `escrever-testes` com seções por linguagem e só dividir se o runner Next.js criar critério próprio | o texto já separa as três linguagens; a lacuna real é o runner do portal, `LAC-SKILL-05` | D2 |
| mover | `revisar-schema` | carregador `revisar-codigo` ou seção de `provar-schema`; nunca `revisar-documentacao` | DDL não é documentação; o carregador atual manda o agente ao dono errado | D6 |

Resultado alvo se D3 for aprovado: **35 skills** (38 − 3 mesclagens), **19 declaráveis** preservadas e
**20 → 19** de sistema. Se D3 for rejeitado, a taxonomia fica em 38 e o ganho é só padronização; não há
perda de cobertura.

### 9.4 Priorização

| Prioridade | Ação | Justificativa | Precisa de decisão? |
|---|---|---|---|
| **P0 — feito nesta rodada** | resolução exata de toda referência + artefato versionado de aposentadas | era o único ponto em que uma skill renomeada passava sem reprova; 1014 referências agora são 923 ao vivo + 91 mapeadas, com **0 isentas** | não |
| **P0 — feito nesta rodada** | conferir a lista fechada contra disco + cloud | nome renomeado no template fazia a issue pedir skill morta sem a verificação ver | não |
| **P1** | cobrar as sete seções do `README.md:88` em todas as 38 (ou só nas 19 declaráveis) | 25 skills não têm “Quando não usar” e 27 não têm “Ferramentas”; é a maior distância entre o contrato publicado e o arquivo | D4 |
| **P1** | dono de geração de segurança | segurança é revisada em oito critérios e não é gerada nas skills de código | D1 |
| **P1** | decidir teste por linguagem | 363/307/nenhum teste mostram que o conteúdo existe; a divisão é escolha de taxonomia | D2 |
| **P1** | corrigir carregador de `revisar-schema` e as quatro skills sem norma dona | carregador errado é caminho de carga errado; skill sem norma dona não tem critério externo | D6 |
| **P2** | mesclar as três duplas e padronizar profundidade | reduz 38→35 e elimina pasta plana vs. por etapa | D3, D5 |
| **P2** | limite de tamanho e regra de criação | 12 skills acima de 100 linhas; sem limite, a inflação volta | D5 |

### 9.5 Decisões que são do usuário

Estas escolhas não foram tomadas por esta análise:

- **D1 — segurança:** (A) seção obrigatória nas três skills de código + eixo em `revisar-codigo`, sem
  skill nova; ou (B) criar uma skill de geração de segurança. A análise recomenda A pelo custo e pela
  sobreposição; B só se o projeto passar a ter modelagem de ameaça recorrente.
- **D2 — teste por linguagem:** (A) manter uma `escrever-testes` com seções Rust/Python/Next; ou (B)
  criar três skills de teste. A análise recomenda A enquanto o portal não tiver runner; `LAC-SKILL-05`
  é o bloqueio real, não a ausência de texto.
- **D3 — consolidação:** aprovar ou rejeitar as três mesclagens (apoio MCP, requisito/onda, prova/dado).
  Sem aprovação, nenhuma skill sai do disco.
- **D4 — contrato de estrutura:** cobrar as sete seções em todas as 38 ou só nas 19 declaráveis. A
  primeira opção exige editar 25 arquivos; a segunda deixa recurso interno fora do padrão.
- **D5 — limite de tamanho:** 160 linhas (folga de 10 sobre o máximo atual) ou 120 (força divisão de
  três skills). A análise recomenda 160 e uma regra de “nova skill só quando o critério muda”, não por
  tamanho.
- **D6 — `revisar-schema`:** mover o carregador para `revisar-codigo` ou absorver a skill em
  `provar-schema`. A primeira preserva a revisão de DDL como assunto próprio; a segunda reduz uma
  skill.

### 9.6 O que esta análise não fez

Não removeu, mesclou, renomeou nem reescreveu skill; não alterou a lista fechada, o template ou os
formulários; não decidiu D1–D6. A mudança de conteúdo foi substituir o marcador por um artefato
versionado (`nome → atual → evidência`), remover os marcadores das duas tabelas e manter as 91
ocorrências históricas resolvidas ao vivo pelo mapa, não isentas pelo texto.

### 9.7 Decisões do dono aplicadas em 2027-01-01

O dono aprovou D1–D6 e a remoção completa do gate do `wyd-ops`. Aplicação:

| Decisão | Escolha | Aplicação |
|---|---|---|
| D1 — segurança | A | seção `## Segurança` em `escrever-codigo-rust`, `escrever-codigo-python` e `escrever-codigo-nextjs`; eixo de segurança mantido em `revisar-codigo`; nenhuma skill nova |
| D2 — teste por linguagem | A | `escrever-testes` única, com seções por linguagem; não dividida |
| D3 — consolidação | aprovar as três | `usar-memoria` + `pensar-em-etapas` → `usar-mcp`; `levantar-requisito` + `planejar-onda` → seções de `planejar-sistema`; `provisionar-dados-de-teste` → seção "Dados de teste" de `provar-schema`; as cinco pastas saíram do disco |
| D4 — contrato de estrutura | B | sete seções obrigatórias nas 19 declaráveis (15 disco + 4 cloud) e nas de apoio; skills de sistema internas mantêm estrutura enxuta; contrato conferido em leitura e revisão |
| D5 — limite de tamanho | 160 linhas | limite de 160 linhas por `SKILL.md`; regra "skill nova só quando o critério muda"; `usar-mcp`, `planejar-sistema` e `provar-schema` ficam dentro do teto |
| D6 — `revisar-schema` | carregador `revisar-codigo` | `revisar-schema` sai de `revisar-documentacao` e passa a ser carregada por `revisar-codigo`; `provar-schema` é escolhida por `executar-issue` pelo roteador; fim do carregador circular entre prova e dado |

Resultado: **39 `SKILL.md`** = 17 comuns + 22 de sistema; 19 declaráveis; recursos internos = 24
(2 de apoio: `usar-ferramentas`, `usar-mcp`; 22 de sistema). O roteador `.agents/skills/README.md` e a
tabela de carregadores de `verificacao-de-skills-e-integracoes.md` §2.1 foram atualizados no mesmo
movimento. O gate de domínios do `wyd-ops` (`gate full`) foi removido do action `docs-check`, dos
workflows e das referências vivas: a verificação documental é só `make doc-build` (Zensical `--strict`:
link e âncora), e o contrato de skill é leitura e revisão (`revisar-entrega`).
