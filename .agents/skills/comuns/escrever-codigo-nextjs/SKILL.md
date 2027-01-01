---
name: escrever-codigo-nextjs
description: Escreve ou altera a aplicação Next.js do portal WYD — Server Component por padrão, sessão e banco só no servidor, DTO explícito e nenhum segredo no bundle. Use ao criar rota, página, server action, BFF ou ao corrigir tela que vaza dado ou chama o banco pelo cliente.
---

# Escrever código Next.js

O portal é a única aplicação Next.js do projeto. A regra central não é de framework, é de fronteira: o
navegador recebe DTO mínimo; sessão, credencial e consulta vivem no servidor. O portal ainda é estrutura
inicial — a primeira rota é decisão registrada, não conveniência de scaffolding.

## Quando usar

- Página, layout, rota de BFF ou server action no `wyd-portal/`.
- Correção de tela que expõe campo a mais, chama URL interna sem autenticação ou quebra no build.
- Revisar Next.js antes do PR (com `revisar-codigo` no veredito).

## Quando não usar

- Backoffice em Rust: `implementar-rota-admin`.
- Regra de jogo: `implementar-regra-de-dominio`.
- Só teste: `escrever-testes`.
- Escolha de tema ou identidade visual: `frontend-design` com esta skill.

## Pré-requisitos

- `wyd-portal/package.json` e `wyd-portal/next.config.mjs` lidos: versão de Next e React são do arquivo.
- Página de contrato do portal e a de segurança do banco abertas.
- Papel do banco que atende a rota definido (`wyd_portal`, leitura onde couber).

## Passos

1. **Server Component por padrão.** `"use client"` só no componente que precisa de estado, evento ou
   API do navegador; o menor componente possível, não a página inteira.
2. **Sessão no servidor.** Layout, rota ou middleware valida a sessão antes de buscar dado; sem sessão,
   redireciona ou responde `401`. Checagem só na UI não é autorização.
3. **Banco só no servidor.** Nenhuma DSN, chave ou cliente de banco no bundle. Acesso por função de
   servidor ou rota de BFF; `fetch` do navegador só para rota autenticada e same-origin.
4. **DTO explícito.** Selecione coluna por coluna e monte o objeto da tela; `SELECT *` e repasse do
   registro do banco são proibidos. Campo novo entra no DTO por necessidade da tela, não por estar ali.
5. **Sem PII desnecessária.** E-mail, IP, hash e token não vão para HTML, log ou mensagem de erro. Quando
   inevitável, mascare e registre o motivo na página de segurança.
6. **Mutação com origem e idempotência.** Server action valida origem, papel e chave de repetição; ação
   repetida não duplica efeito. Erro de validação volta como estado, não como stack.
7. **Estados reais.** Carregando, vazio, erro, sem permissão e não encontrado têm tela; não só o caminho
   feliz. Tela de erro e de não encontrado entram junto com a primeira rota.
8. **Cache explícito.** `revalidate`, `dynamic` ou `fetch` com cache declarado no ponto da chamada; dado
   de jogador não é cacheado entre contas. Nada de confiar no default do framework.
9. **TypeScript sem `any`.** Quando o `tsconfig` existir, modo estrito; `any` novo é dívida, `unknown` +
   validação é a saída. Hoje o portal é scaffold: introduzir TypeScript é decisão, não efeito colateral.
10. **Build como prova mínima.** `npm run build` no `wyd-portal/` antes de dizer pronto; não há runner de
    teste configurado, e criar um é decisão separada.

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `npm run build` | prova de compilação e rota | não prova comportamento |
| `preview_*` / navegador | conferir tela e console quando o pedido for visual | não substitui teste de autorização |
| `code_search` | achar DTO, sessão e chamada de banco existentes | leitura |
| GitHub | issue e PR | deploy só com pedido explícito |
| `frontend-design` (cloud) | direção visual | não decide fronteira de dado |

Contrato completo em `usar-ferramentas`.

## Segurança

- **Autorização e validação no servidor**: route handler, server action ou middleware valida sessão,
  papel e entrada; checagem só na UI não é autorização.
- **Nenhum segredo no bundle**: chave, DSN e token ficam no servidor; só variável pública (`NEXT_PUBLIC_*`)
  chega ao navegador.
- **Sessão e cookie**: cookie `httpOnly`, `secure` e `sameSite`; sessão não vai para `localStorage`.
- **Entrada limitada**: valide tipo, tamanho e origem do corpo; mutação exige mesma origem e chave de
  repetição (idempotência).
- **Erro sem vazamento**: resposta e log não expõem stack, URL interna, DSN nem PII; DTO mínimo e
  `SELECT` por coluna.

## Como verificar

<!-- prova-por-item: codigo-nextjs -->
| Critério | Norma dona | Prova |
|---|---|---|
| compila | `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2.5 | `npm run build` |
| sessão obrigatória | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §Papéis do banco | `git grep -n "use client" -- wyd-portal/` |
| autorização no servidor | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §Papéis do banco | `git grep -n "401" -- wyd-portal/` |
| sem vazamento | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §O que nunca é gravado | `git grep -n "SELECT \*" -- wyd-portal/` |
| mutação idempotente | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §Ameaça considerada × controle | `git grep -n "revalidate" -- wyd-portal/` |
| estados cobertos | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `npm run build` |

## Quando parar e perguntar

- A tela exige dado novo do banco: é migration no `wyd-db`.
- A funcionalidade muda a fronteira portal × admin.
- Introduzir TypeScript, runner de teste ou dependência de UI nova.
- A rota precisa de serviço externo, chave ou sessão de terceiro.

## Armadilhas

- **`fetch` do cliente direto no banco** ou em URL interna sem autenticação.
- **Repassar o objeto do banco** para o componente "para economizar".
- **`"use client"` na página inteira** e segredo importado no topo.
- **Confiar em checagem feita só na UI.**
- **`any` para calar o compilador** e `Date`/locale dependente da máquina.
