# Skills — roteador e registro

Uma skill por tipo de tarefa. **Comum** serve a qualquer sistema e mora em `comuns/`; **de sistema**
mora em `wyd-<sistema>/` e fala do artefato daquele sistema. Escolha uma principal por tarefa; a
segunda é verificação, não reescrita.

O inventário de quem existe, onde vive e como é verificado é de
`planejamento-1.0.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md`; a regra de uso e o
registro no PR são de `wyd-docs/docs/sistemas/wyd-ops/arquitetura/ia-e-skills.md` §4. Este arquivo só
roteia.

## Comuns (`comuns/`)

| Tarefa | Skill | Quando não usar |
|---|---|---|
| executar issue de ponta a ponta | [`executar-issue`](comuns/executar-issue/SKILL.md) | issue bloqueada por dado ou decisão |
| revisar antes do merge | [`revisar-entrega`](comuns/revisar-entrega/SKILL.md) | revisão de conteúdo de uma página específica (`revisar-documentacao`) |
| provar com teste no nível certo | [`provar-mudanca`](comuns/provar-mudanca/SKILL.md) | prova de DDL (`provar-schema`) ou de cliente (`provar-contra-cliente`) |
| ler/gravar a memória do agente | [`usar-memoria`](comuns/usar-memoria/SKILL.md) | armazenar decisão: o dono é o planejamento |
| decompor trabalho em etapas | [`pensar-em-etapas`](comuns/pensar-em-etapas/SKILL.md) | tarefa de um passo |
| auditar página, contagem, ADR | [`auditar-planejamento`](comuns/auditar-planejamento/SKILL.md) | revisar código ou CI |
| abrir sistema novo | [`planejar-sistema`](comuns/planejar-sistema/SKILL.md) | escrever página dentro de sistema já aberto |

### Revisão especializada (`comuns/`)

Estas skills são complementares ao `revisar-entrega`: carregue a que corresponde ao risco do diff,
não todas de uma vez. Elas também podem ser declaradas no campo `skill_principal` ou em
`skills_complementares` de uma issue.

| Trabalho | Skill | Quando não usar |
|---|---|---|
| complexidade, code smells e refatoração | [`avaliar-qualidade-de-codigo`](comuns/avaliar-qualidade-de-codigo/SKILL.md) | formatação que o lint resolve |
| segurança, authz, entrada, segredo e CVE | [`revisar-seguranca`](comuns/revisar-seguranca/SKILL.md) | estilo sem superfície de ataque |
| fronteira, dependências e design patterns | [`avaliar-arquitetura-e-padroes`](comuns/avaliar-arquitetura-e-padroes/SKILL.md) | bug local sem impacto estrutural |
| SOLID, coesão e acoplamento | [`avaliar-solid-e-acoplamento`](comuns/avaliar-solid-e-acoplamento/SKILL.md) | script descartável |
| casos, fixtures, cobertura e determinismo | [`revisar-testes`](comuns/revisar-testes/SKILL.md) | DDL (`provar-schema`) ou cliente (`provar-contra-cliente`) |
| nome, pasta, template, branch e commit | [`revisar-convencoes`](comuns/revisar-convencoes/SKILL.md) | conteúdo técnico do domínio |
| criar, revisar ou superseder ADR | [`manter-adr`](comuns/manter-adr/SKILL.md) | decisão sem aprovação do dono |
| cabeçalho, links, contagens e órfãs | [`auditar-documentacao`](comuns/auditar-documentacao/SKILL.md) | redação nova (`documentation-writer`) |
| workflow, action, permissão e deploy | [`revisar-ci-cd`](comuns/revisar-ci-cd/SKILL.md) | código sem impacto no pipeline |
| logs, métricas, alertas e dashboards | [`revisar-observabilidade`](comuns/revisar-observabilidade/SKILL.md) | bug sem sinal novo |
| versão, licença, duplicata e supply chain | [`revisar-dependencias`](comuns/revisar-dependencias/SKILL.md) | mudança sem dependência |
| requisito, rastreabilidade e DoD | [`revisar-requisitos`](comuns/revisar-requisitos/SKILL.md) | bug com causa já provada |
| baseline, perfil e ganho medido | [`revisar-performance`](comuns/revisar-performance/SKILL.md) | micro-otimização sem impacto |
| Rust, Python, TypeScript/JavaScript e SQL | [`revisar-linguagem`](comuns/revisar-linguagem/SKILL.md) | estilo que o formatador resolve |

`executar-issue` substitui `implementar-issue` (antes só no `wyd-db`) e `entregar-mudanca` (antes só
no `wyd-ops`). Não recrie nenhuma das duas: o fluxo é um só e o dono do conteúdo vem da página.

## Por sistema

| Sistema | Skill | Quando carregar |
|---|---|---|
| `wyd-db` | [`escrever-migration`](wyd-db/execution/escrever-migration/SKILL.md) | arquivo da série de migrations e a página dele |
| `wyd-db` | [`levantar-requisito`](wyd-db/plan/levantar-requisito/SKILL.md) | pedido vago sem RF/RN numerado |
| `wyd-db` | [`planejar-onda`](wyd-db/plan/planejar-onda/SKILL.md) | várias issues da mesma frente com ordem |
| `wyd-db` | [`revisar-schema`](wyd-db/review/revisar-schema/SKILL.md) | DDL nova ou alterada, antes do merge |
| `wyd-db` | [`revisar-documentacao`](wyd-db/review/revisar-documentacao/SKILL.md) | página contra cabeçalho, marca e o que reprova |
| `wyd-db` | [`provar-schema`](wyd-db/test/provar-schema/SKILL.md) | fechar migration, reproduzir CI com Postgres |
| `wyd-db` | [`provisionar-dados-de-teste`](wyd-db/test/provisionar-dados-de-teste/SKILL.md) | teste que precisa de personagem, clã ou conteúdo |
| `wyd-admin` | [`implementar-rota-admin`](wyd-admin/implementar-rota-admin/SKILL.md) | painel, ação administrativa, relatório |
| `wyd-portal` | [`implementar-rota-portal`](wyd-portal/implementar-rota-portal/SKILL.md) | tela de conta, personagem, mercado |
| `wyd-core` | [`implementar-regra-de-dominio`](wyd-core/execution/implementar-regra-de-dominio/SKILL.md) | dano, XP, drop, refino, cooldown |
| `wyd-net` | [`implementar-transporte`](wyd-net/implementar-transporte/SKILL.md) | conexão, enquadramento, backpressure, reconexão |
| `wyd-server` | [`implementar-tick`](wyd-server/execution/implementar-tick/SKILL.md) | laço principal, fila de entrega, `/health` |
| `wyd-protocol` | [`escrever-spec-de-pacote`](wyd-protocol/execution/escrever-spec-de-pacote/SKILL.md) | opcode, layout de campo, evidência de captura |
| `wyd-protocol` | [`provar-contra-cliente`](wyd-protocol/test/provar-contra-cliente/SKILL.md) | handshake ou pacote novo contra o cliente |
| `wyd-client` | [`medir-cliente`](wyd-client/execution/medir-cliente/SKILL.md) | tamanho, hash, contagem de registro do cliente |
| `wyd-client` | [`decodificar-binario`](wyd-client/execution/decodificar-binario/SKILL.md) | layout de arquivo binário sem fonte texto |
| `wyd-launcher` | [`atualizar-manifesto`](wyd-launcher/atualizar-manifesto/SKILL.md) | patch, hash divergente, arquivo novo |
| `wyd-bots` | [`implementar-bot`](wyd-bots/implementar-bot/SKILL.md) | cenário de carga e limite de taxa |
| `wyd-sim` | [`implementar-simulacao`](wyd-sim/execution/implementar-simulacao/SKILL.md) | cenário reproduzível de balanceamento |
| `wyd-docs` | [`publicar-pagina`](wyd-docs/execution/publicar-pagina/SKILL.md) | página nova, pasta movida, órfã apontada |
| `wyd-docs` | [`revisar-pagina-publicada`](wyd-docs/review/revisar-pagina-publicada/SKILL.md) | site montado, link, navegação, censo |
| `wyd-ops` | [`operar-ci-e-imagem`](wyd-ops/execution/operar-ci-e-imagem/SKILL.md) | job, action, imagem, rollback |
| `wyd-ops` | [`revisar-workflow`](wyd-ops/review/revisar-workflow/SKILL.md) | PR que mexe em workflow, Compose ou imagem |

## Onde falta skill de sistema

Nem todo sistema tem skill própria de revisão e de teste. Onde ela não existe, vale a comum:
`revisar-entrega` traz o checklist por sistema e `provar-mudanca` o nível de prova. Skill de sistema
nova só nasce quando a tarefa se repete e o critério muda de verdade — não para preencher tabela.

## Regra de escrita

Toda skill tem **quando usar**, **pré-requisitos**, **passos**, **como verificar** e **quando parar e
perguntar**. Passo que não pode ser verificado não entra; exemplo é real do repositório.

Contrato do arquivo, cobrado por `wyd-ops/tests/test_skill_contract.py`:

- `SKILL.md` com frontmatter `name` igual ao nome da pasta e `description` que diz quando usar;
- pasta nova entra neste roteador no mesmo commit;
- **skill de sistema nova entra na tabela dos carregadores** no mesmo commit: toda skill fora da lista
  fechada é recurso interno e precisa de linha `Skill | Carregador nomeado` na §2.1 de
  `planejamento-1.0.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md`; sem ela o gate
  `skills` reprova (`recursos_internos`), e skill sem carregador existe no disco sem chegar a agente
  nenhum;
- **o carregador cita a skill que carrega**, por nome ou por este roteador (`.agents/skills/README.md`):
  linha na tabela sem citação é promessa, não caminho — o agente que abre o carregador não descobre a
  skill que ele deveria puxar. O gate `skills` lê o `SKILL.md` do carregador e reprova o par sem
  citação (`recursos_internos`);
- skill citada na lista fechada de `template-de-issue.md` §3 existe aqui ou é cloud skill declarada;
- nenhum nome de skill duplicado na árvore.

O agente monta o registro na abertura da sessão. Skill criada ou movida no meio da sessão só aparece
na lista depois de reabrir; o índice acima é a conferência que não depende disso.

## Fronteiras

- **Skill** = como executar, com passos e critério de parada.
- **Prompt** (`.agents/prompts/`) = o que pedir a um agente, com entrada e saída.
- **Memória** = grafo do MCP `server-memory` (`usar-memoria`); não há mais arquivo local.
- **Planejamento** (`planejamento-1.0.0/<sistema>/`) = conteúdo oficial do sistema.
