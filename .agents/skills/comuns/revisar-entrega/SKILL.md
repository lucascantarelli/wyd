---
name: revisar-entrega
description: Revisa uma entrega do WYD antes do merge — escopo, evidência, teste, documentação dona, segredo e CI — com o checklist do sistema tocado. Use ao revisar PR próprio ou de outra pessoa, antes de squash merge e ao investigar check vermelho.
---

# Revisar entrega

Revisão comum a todos os sistemas. O que muda por sistema é o dono do fato, não o critério: escopo
fechado, prova executada, documento dono atualizado e nada de segredo.

## Quando usar

- Antes de mergear qualquer PR (o autor revisa o próprio diff antes de pedir revisão).
- Ao revisar PR de outra pessoa.
- Ao investigar check vermelho antes de mexer no código.

## Pré-requisitos

- PR aberto, com issue linkada e corpo do template preenchido.
- Diff completo à mão (`gh pr diff <n>`) — não só a lista de arquivos.
- Página dona da issue aberta.

## Passos

1. **Escopo.** Cada arquivo do diff serve à issue? Mudança de passagem é issue nova, não commit.
   Arquivo de outro sistema no diff pede justificativa no corpo do PR.
2. **Fato e dono.** Número, regra, DDL, contagem e limiar aparecem em um único dono. Repetir valor em
   outra página é defeito mesmo quando o valor está certo.
3. **Evidência.** Toda afirmação do PR tem comando e saída, ou link de run/artefato. "Testei
   localmente" não é prova; "rodei X e a saída foi Y" é.
4. **Teste.** Existe teste para o comportamento novo ou corrigido? Está na pasta prevista pelo
   sistema? Teste que só compila não cobre. Use `provar-mudanca` quando a prova for frágil.
   Se o diff tocar segurança, arquitetura, SOLID, qualidade, testes, convenções, ADR, documentação,
   CI/CD, observabilidade, dependências, performance, requisito ou uma linguagem específica, carregue
   a skill de revisão especializada da tabela abaixo antes do veredito.
5. **Documentação dona.** Página da issue, dashboard, dicionário, censo ou `<sistema>/lacunas.md` mudaram na
   mesma entrega quando o fato mudou? Documentação "depois" é dívida que o gate cobra.
6. **Segredo.** Nenhum DSN, token, hash, senha ou PIN no diff, no log, no PR ou na descrição. Valor
   de `.env` nunca é lido nem citado.
7. **CI.** Checks obrigatórios verdes (`gh pr checks <n>`), run conferido e desfecho do job de
   notificação visto no Slack. Check ignorado, `continue-on-error` novo ou teste desabilitado reprova
   a revisão.
8. **Skill, MCP e integração.** O PR registra a skill obrigatória da issue, as complementares, o MCP
   realmente usado e as integrações tocadas. Campo vazio não é resposta: `nenhum`/`nenhuma` é.
9. **Gate.** `make gate-fast` no ciclo e `make gate` antes de fechar. Falha que virou supressão de
   lint, `#[ignore]` ou relaxamento de asserção reprova.
10. **Veredito.** Comente com o que falta (arquivo e linha) ou registre o que foi conferido. Revisão
    sem veredito explícito não fecha a etapa.

## Skills de revisão especializada

| Sinal no diff ou na issue | Skill |
|---|---|
| muitos ramos, duplicação, arquivo difícil de testar | `avaliar-qualidade-de-codigo` |
| autenticação, autorização, entrada, segredo, criptografia | `revisar-seguranca` |
| fronteira, dependência entre sistemas, pattern ou anti-padrão | `avaliar-arquitetura-e-padroes` |
| responsabilidade misturada, coesão, acoplamento, contrato de trait | `avaliar-solid-e-acoplamento` |
| teste novo, cobertura, fixture, determinismo | `revisar-testes` |
| nome, pasta, cabeçalho, template, branch, commit | `revisar-convencoes` |
| decisão estrutural, ADR, índice de ADR | `manter-adr` |
| página publicada, link, nav, contagem, órfã | `auditar-documentacao` |
| workflow, action, permissão, cache, deploy | `revisar-ci-cd` |
| log, métrica, alerta, dashboard, health | `revisar-observabilidade` |
| versão, licença, duplicata, CVE, supply chain | `revisar-dependencias` |
| requisito, rastreabilidade, dependência de issue | `revisar-requisitos` |
| lentidão, memória, consulta, cache, hot path | `revisar-performance` |
| Rust, Python, TypeScript/JavaScript, SQL | `revisar-linguagem` |

## Checklist por sistema

| Sistema | O que a revisão olha além do comum | Dono do critério |
|---|---|---|
| `wyd-db` | DDL, `GRANT`, série contígua, dicionário gerado, ciclo up/down/up | `docs/convencoes.md`, `revisar-schema`, `provar-schema` |
| `wyd-protocol` | opcode, layout de campo, evidência de captura | `escrever-spec-de-pacote`, `provar-contra-cliente` |
| `wyd-net` | enquadramento, backpressure, sessão e reconexão | `implementar-transporte` |
| `wyd-core` | regra pura, sem I/O, invariante nomeada | `implementar-regra-de-dominio` |
| `wyd-server` | tick sem I/O, fila de entrega, shutdown e `/ready` | `implementar-tick` |
| `wyd-admin` | papel mínimo, auditoria, resposta sem PII | `implementar-rota-admin` |
| `wyd-portal` | sessão, DTO mínimo, chamada server-side | `implementar-rota-portal` |
| `wyd-launcher` | manifesto com hash medido, sem binário de terceiro | `atualizar-manifesto` |
| `wyd-client` | medida com procedência, layout provado pela estrutura | `medir-cliente`, `decodificar-binario` |
| `wyd-bots` | conta isolada, limite de taxa, relatório estável | `implementar-bot` |
| `wyd-sim` | seed fixa, entrada versionada, saída comparável | `implementar-simulacao` |
| `wyd-docs` | link, âncora, navegação, censo e página órfã | `publicar-pagina`, `revisar-pagina-publicada`, `revisar-documentacao` |
| `wyd-ops` | permissão mínima, action fixada, gate único, custo do plano gratuito | `revisar-workflow`, `operar-ci-e-imagem` |

## Como verificar

| Alegação | Prova |
|---|---|
| diff dentro do escopo | `gh pr diff <n>` arquivo por arquivo contra o `## Fora de escopo` da página |
| teste cobre a mudança | teste novo/alterado no diff, na pasta do sistema, com saída |
| documentação em dia | página dona alterada no mesmo PR quando o fato mudou |
| sem segredo | busca no diff por nome de variável e padrão de chave; nada colado no PR |
| checks verdes | `gh pr checks <n>` sem `fail`/`pending` |
| gate verde | `make gate-fast` no ciclo, `make gate` no fechamento |

## Quando parar e perguntar

- A correção exige decisão de arquitetura, fronteira, nomenclatura ou escopo.
- O PR mistura dois assuntos: peça divisão em vez de revisar o pacote.
- A prova depende de ambiente que você não controla (cliente real, produção, runner).

## Armadilhas

- **Revisar só o título e o check verde.** O check prova o que o gate mede, não o escopo.
- **Aceitar `#[ignore]`, `continue-on-error` ou asserção enfraquecida** para "destravar".
- **Aprovar sem veredito** e deixar o autor adivinhar o que falta.
- **Revisar depois do merge** — aí já é correção, não revisão.
