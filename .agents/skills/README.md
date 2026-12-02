# Skills — roteador e registro

Uma skill por **produto de trabalho**, não por adjetivo. Comum serve a qualquer sistema e mora em
`comuns/`; de sistema mora em `wyd-<sistema>/` e fala do artefato daquele sistema.

Regra de carga: **uma principal por tarefa** e no máximo uma complementar, escolhida pelo risco real.
Carregar três skills de revisão "por garantia" é o defeito que este roteador existe para evitar.

O inventário de quem existe, onde vive e como é verificado é de
`planejamento-1.0.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md`; a regra de uso e o
registro no PR são de `wyd-docs/docs/sistemas/wyd-ops/arquitetura/ia-e-skills.md` §4.

## Escrever e entregar (`comuns/`)

| Tarefa | Skill | Quando não usar |
|---|---|---|
| executar issue de ponta a ponta, roteando pelo tipo | [`executar-issue`](comuns/executar-issue/SKILL.md) | issue bloqueada por dado ou decisão |
| abrir ou fechar sistema, contrato e roadmap | [`planejar-sistema`](comuns/planejar-sistema/SKILL.md) | página dentro de sistema já aberto |
| desenhar fronteira, fluxo, padrão e diagrama | [`projetar-arquitetura`](comuns/projetar-arquitetura/SKILL.md) | bug local sem impacto estrutural |
| escrever Rust do projeto | [`escrever-codigo-rust`](comuns/escrever-codigo-rust/SKILL.md) | regra de jogo (`implementar-regra-de-dominio`) |
| escrever Python do projeto | [`escrever-codigo-python`](comuns/escrever-codigo-python/SKILL.md) | workflow ou Dockerfile (`escrever-infra`) |
| escrever Next.js do portal | [`escrever-codigo-nextjs`](comuns/escrever-codigo-nextjs/SKILL.md) | backoffice Rust (`implementar-rota-admin`) |
| escolher nível de prova e escrever teste | [`escrever-testes`](comuns/escrever-testes/SKILL.md) | DDL (`provar-schema`) ou cliente (`provar-contra-cliente`) |
| escrever Makefile, Compose, workflow, imagem e sinal | [`escrever-infra`](comuns/escrever-infra/SKILL.md) | código de aplicação |
| escrever página, fluxo e diagrama | [`escrever-documentacao`](comuns/escrever-documentacao/SKILL.md) | auditoria de planejamento (`auditar-planejamento`) |
| auditar página, contagem, ADR e afirmação | [`auditar-planejamento`](comuns/auditar-planejamento/SKILL.md) | revisar código ou CI |
| criar, revisar ou superseder ADR | [`manter-adr`](comuns/manter-adr/SKILL.md) | decisão sem aprovação do dono |

## Revisar (`comuns/`)

Revisão tem quatro donos. Carregue o que corresponde ao artefato; a entrega chama a profunda, não a
substitui.

| Artefato | Skill | Quando não usar |
|---|---|---|
| diff de código — corretude, design, segurança, teste, performance, dependência, observabilidade | [`revisar-codigo`](comuns/revisar-codigo/SKILL.md) | formatação que o lint resolve |
| página, link, navegação, contagem e site montado | [`revisar-documentacao`](comuns/revisar-documentacao/SKILL.md) | redação nova (`escrever-documentacao`) |
| workflow, Compose, imagem, log, métrica e alerta | [`revisar-infra`](comuns/revisar-infra/SKILL.md) | código sem impacto no pipeline |
| PR antes do merge — escopo, DoD, evidência, CI, issue e board | [`revisar-entrega`](comuns/revisar-entrega/SKILL.md) | revisão de conteúdo (`revisar-codigo`) |

## Apoio (`comuns/`)

Estas chegam pelo ciclo, não pelo campo `skill_principal` da issue.

| Tarefa | Skill | Carregada por |
|---|---|---|
| ler e gravar a memória entre sessões | [`usar-memoria`](comuns/usar-memoria/SKILL.md) | `executar-issue` |
| decompor trabalho em etapas revisáveis | [`pensar-em-etapas`](comuns/pensar-em-etapas/SKILL.md) | `executar-issue` |
| escolher MCP, integração e ferramenta de prova | [`usar-ferramentas`](comuns/usar-ferramentas/SKILL.md) | `executar-issue` |

## Por sistema

Toda skill de sistema é carregada junto de `usar-ferramentas` quando precisar de MCP, integração ou
medição: o contrato de ferramenta é um só, e a skill de sistema não repete configuração.

| Sistema | Skill | Quando carregar |
|---|---|---|
| `wyd-db` | [`escrever-migration`](wyd-db/execution/escrever-migration/SKILL.md) | arquivo da série de migrations e a página dele |
| `wyd-db` | [`levantar-requisito`](wyd-db/plan/levantar-requisito/SKILL.md) | pedido vago sem RF/RN numerado |
| `wyd-db` | [`planejar-onda`](wyd-db/plan/planejar-onda/SKILL.md) | várias issues da mesma frente com ordem |
| `wyd-db` | [`revisar-schema`](wyd-db/review/revisar-schema/SKILL.md) | DDL nova ou alterada, antes do merge |
| `wyd-db` | [`provar-schema`](wyd-db/test/provar-schema/SKILL.md) | fechar migration, reproduzir CI com Postgres |
| `wyd-db` | [`provisionar-dados-de-teste`](wyd-db/test/provisionar-dados-de-teste/SKILL.md) | teste que precisa de personagem, clã ou conteúdo |
| `wyd-admin` | [`implementar-rota-admin`](wyd-admin/implementar-rota-admin/SKILL.md) | painel, ação administrativa, relatório |
| `wyd-portal` | [`implementar-rota-portal`](wyd-portal/implementar-rota-portal/SKILL.md) | tela de conta, personagem, mercado |
| `wyd-core` | [`implementar-regra-de-dominio`](wyd-core/execution/implementar-regra-de-dominio/SKILL.md) | dano, XP, drop, refino, cooldown |
| `wyd-core` | [`provar-regra-de-dominio`](wyd-core/test/provar-regra-de-dominio/SKILL.md) | fechar combate, comparar com o sim |
| `wyd-net` | [`implementar-transporte`](wyd-net/implementar-transporte/SKILL.md) | conexão, enquadramento, backpressure, reconexão |
| `wyd-net` | [`provar-transporte`](wyd-net/test/provar-transporte/SKILL.md) | fechar transporte, reproduzir falha de frame |
| `wyd-server` | [`implementar-tick`](wyd-server/execution/implementar-tick/SKILL.md) | laço principal, fila de entrega, `/health` |
| `wyd-server` | [`provar-tick`](wyd-server/test/provar-tick/SKILL.md) | fechar tick, drenagem e `/ready` |
| `wyd-protocol` | [`escrever-spec-de-pacote`](wyd-protocol/execution/escrever-spec-de-pacote/SKILL.md) | opcode, layout de campo, evidência de captura |
| `wyd-protocol` | [`provar-contra-cliente`](wyd-protocol/test/provar-contra-cliente/SKILL.md) | handshake ou pacote novo contra o cliente |
| `wyd-client` | [`medir-cliente`](wyd-client/execution/medir-cliente/SKILL.md) | tamanho, hash, contagem de registro do cliente |
| `wyd-client` | [`decodificar-binario`](wyd-client/execution/decodificar-binario/SKILL.md) | layout de arquivo binário sem fonte texto |
| `wyd-launcher` | [`atualizar-manifesto`](wyd-launcher/atualizar-manifesto/SKILL.md) | patch, hash divergente, arquivo novo |
| `wyd-bots` | [`implementar-bot`](wyd-bots/implementar-bot/SKILL.md) | cenário de carga e limite de taxa |
| `wyd-bots` | [`provar-carga`](wyd-bots/test/provar-carga/SKILL.md) | fechar cenário de estresse e medir saturação |
| `wyd-sim` | [`implementar-simulacao`](wyd-sim/execution/implementar-simulacao/SKILL.md) | cenário reproduzível de balanceamento |
| `wyd-sim` | [`provar-simulacao`](wyd-sim/test/provar-simulacao/SKILL.md) | fechar golden e provar determinismo |
| `wyd-docs` | [`publicar-pagina`](wyd-docs/execution/publicar-pagina/SKILL.md) | página nova, pasta movida, órfã apontada |
| `wyd-ops` | [`operar-ci-e-imagem`](wyd-ops/execution/operar-ci-e-imagem/SKILL.md) | job, action, imagem, rollback |

## Onde falta skill de sistema

Nem todo sistema tem skill própria de revisão e de prova. Onde ela não existe, vale a comum:
`revisar-codigo` cobre o código do diff, `revisar-documentacao` a página, `revisar-infra` o pipeline e
`escrever-testes` o nível de prova. Skill de prova de sistema nova só nasce quando o harness muda de
verdade (transporte, tick, domínio, simulação e carga) — não para preencher tabela. `wyd-admin`,
`wyd-portal`, `wyd-launcher`, `wyd-docs` e `wyd-ops` continuam com a comum.

## Regra de escrita

Toda skill tem **quando usar**, **quando não usar**, **pré-requisitos**, **passos**, **ferramentas**,
**como verificar** e **quando parar e perguntar**. Passo que não pode ser verificado não entra; exemplo é
real do repositório.

Contrato do arquivo, cobrado por `wyd-ops/tests/test_skill_contract.py`:

- `SKILL.md` com frontmatter `name` igual ao nome da pasta e `description` que diz quando usar;
- pasta nova entra neste roteador no mesmo commit;
- **skill de sistema nova entra na tabela dos carregadores** no mesmo commit: toda skill fora da lista
  fechada é recurso interno e precisa de linha `Skill | Carregador nomeado` na §2.1 de
  `planejamento-1.0.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md`; sem ela o gate
  `skills` reprova (`recursos_internos`), e skill sem carregador existe no disco sem chegar a agente
  nenhum;
- **o carregador cita a skill que carrega**, por nome ou por este roteador (`.agents/skills/README.md`):
  linha na tabela sem citação é promessa, não caminho;
- skill citada na lista fechada de `template-de-issue.md` §3 existe aqui ou é cloud skill declarada;
- **toda referência por nome resolve**: token em crase com prefixo de verbo de skill
  (`revisar-…`, `escrever-…`) em documento, prompt ou configuração tem de ser exatamente uma skill
  em disco ou uma cloud declarada; o gate `skills` reprova nome renomeado. Nome aposentado só é
  aceito se estiver em `.agents/skills/aposentadas.md`, com `atual` existente em disco e
  evidência real; não há isenção por marcador no texto;
- nenhum nome de skill duplicado na árvore.

O agente monta o registro na abertura da sessão. Skill criada ou movida no meio da sessão só aparece na
lista depois de reabrir; o índice acima é a conferência que não depende disso.

## Fronteiras

- **Skill** = como executar, com passos e critério de parada.
- **Prompt** (`.agents/prompts/`) = o que pedir a um agente, com entrada e saída.
- **Ferramenta** (`usar-ferramentas`) = qual MCP, integração ou medição prova o resultado.
- **Memória** = grafo do MCP `server-memory` (`usar-memoria`); não há mais arquivo local.
- **Planejamento** (`planejamento-1.0.0/<sistema>/`) = conteúdo oficial do sistema.
