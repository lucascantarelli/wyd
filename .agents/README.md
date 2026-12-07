# `.agents/` — arquivos de IA do projeto

> Pergunta: "onde ficam as skills, os prompts e a memória do agente, e o que é versionado?"
> Público: agentes de IA e quem mantém o repositório
> Dono: `wyd-ops` (organização) + arquitetura
> Base: `AGENTS.md` §7–§10; `wyd-docs/docs/sistemas/wyd-ops/arquitetura/ia-e-skills.md`
> Revisado em: 2026-12-01

**Estado:** proposto (2026-11-25; skills consolidadas na árvore única em 2026-11-29; revisão reduzida a
quatro donos e geração por linguagem em 2026-12-01). A organização canônica — quais skills existem,
quando carregar cada uma e o que fica fora do git — é de
`wyd-docs/docs/sistemas/wyd-ops/arquitetura/ia-e-skills.md` §1–§4; este arquivo só orienta quem abre a
pasta.

## Pastas

| Pasta | O que tem | Versionado |
|---|---|---|
| `skills/` | skills do projeto: `comuns/` (ciclo de issue, geração, revisão, teste, memória, raciocínio, auditoria, arquitetura e ferramentas) e `wyd-<sistema>/` (o artefato daquele sistema); o `README.md` de `skills/` é o roteador | sim |
| `prompts/` | prompts de cenário e o `README.md` de uso | sim |
| `memory/` | **não existe mais** — a memória do agente é o grafo do MCP `server-memory`, fora do repositório | n/a |

## Como usar

1. Comece pela skill comum da tarefa: `executar-issue` para issue, `revisar-entrega` para o merge,
   `escrever-codigo-rust`/`python`/`nextjs` para código, `escrever-testes` para prova,
   `escrever-infra` para pipeline, `escrever-documentacao` para página, `projetar-arquitetura` para
   fronteira. Carregue **uma principal** e, no máximo, uma complementar.
2. A skill de sistema entra quando a tarefa toca o artefato daquele sistema (`escrever-migration`,
   `implementar-tick`, `publicar-pagina`…). O roteador de `skills/README.md` diz qual.
3. Ferramenta, MCP e integração têm um contrato só: `usar-ferramentas`. Nenhuma skill repete
   configuração de cliente.
4. Skills da conta (fora do repositório) são carregadas com `cloud_read_skill`; elas não são copiadas
   para cá.
5. Memória: leia antes de executar e grave no fim com `usar-memoria`. Nada que precise valer como
   fonte de verdade mora na memória — o fato vai para `planejamento-0.1.0/` e o dono é o documento do
   sistema.
6. Regras que valem para qualquer agente — invariantes, evidência `V`/`H`/`P`, o que não se escreve
   fora do pedido — estão em `AGENTS.md`, não aqui.

## Limites

- Este arquivo não define skill nova nem decide fronteira de sistema; isso é proposta com aprovação do
  dono (`AGENTS.md` §5.8).
- Nenhum segredo mora em `.agents/`: DSN, token e chave são descritos por tipo e lugar
  (`AGENTS.md` §5.7).
- Skill é instrução de execução, não fonte de fato: ela cita o dono e não publica número, contagem ou
  comando que tenha documento dono.
