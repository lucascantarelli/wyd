---
name: implementar-rota-portal
description: Implementa página ou rota do portal WYD em Next.js com sessão, DTO mínimo e chamada server-side ao gateway `wyd-admin`, sem expor credencial nem PII ao navegador. Use ao criar tela de conta, personagem, mercado ou ao corrigir rota que vaza dado.
---

# Implementar rota portal

## Quando usar

- Tela, rota ou server action nova no `wyd-portal`.
- Rota existente devolve campo a mais, chama o gateway pelo cliente ou ainda fala com o banco.

## Pré-requisitos

- Página de spec do portal e a de segurança do `wyd-db`.
- Saber qual rota do gateway atende a tela (`/portal-*` do `wyd-admin`); o portal não tem papel de
  banco nem credencial PostgreSQL.

## Passos

1. **Sessão no servidor**: middleware/rota valida a sessão; sem sessão, redireciona ou `401`.
2. **Acesso só pelo gateway**: o caso de uso em `src/aplicacao/caso_de_uso/` chama
   `src/adaptadores/saida/gateway/portal.ts`; nenhuma DSN, `pg` ou SQL no servidor nem no bundle.
3. **DTO explícito**: a rota monta o contrato da tela a partir da resposta do gateway; repassar o
   objeto inteiro do gateway é proibido.
4. **Sem PII desnecessária**: e-mail, IP e hash não vão para a tela nem para o log.
5. **Mutação**: valide origem e idempotência; a chave vai para o gateway e a ação repetida não
   duplica efeito.
6. **Estados de erro**: carregando, vazio, erro e sem permissão têm tela — não só o caminho feliz.

## Recursos do projeto

| Recurso | Caminho | Papel |
|---|---|---|
| Dashboard | `planejamento-0.1.0/wyd-portal/wyd-portal-0.1.0.md` | estado e checklist do sistema |
| Páginas | `wyd-docs/docs/sistemas/wyd-portal/` | contrato, telas, requisitos e `wyd-portal-prompt.md` |
| Plano do sistema | `planejamento-0.1.0/wyd-portal/docs/planos/reorganizacao-em-camadas.md` | camadas, fases e critério de saída |
| Lacunas | `planejamento-0.1.0/wyd-portal/lacunas.md` §1 | o que bloqueia a execução |
| Código | `wyd-portal/` (Next.js): `src/dominio/`, `src/aplicacao/`, `src/adaptadores/` | aplicação do portal |
| Gateway | `wyd-portal/src/adaptadores/saida/gateway/` e `crates/wyd-admin/src/adaptadores/entrada/http/portal/` | contrato HTTP que a tela consome |
| Teste | junto do componente; E2E conforme `docs/planos/plano-de-testes.md` do sistema | prova |
| Documentação | `make doc-build` | build estrito do site (links e âncoras) |

Fluxo de issue, prova de teste e revisão vêm de `executar-issue`, `escrever-testes` e
`revisar-entrega`; esta skill só cobre o que é próprio da rota do portal.

## Como verificar

- `npm run build` sem erro e sem credencial no bundle (`grep` no `.next`).
- `grep -rn 'from "pg"\|\.query(\|@/banco' wyd-portal/src` = 0.
- Rota com sessão inválida devolve `401`/redirect; com sessão válida, o DTO esperado.
- Teste de componente ou de rota verde.

## Quando parar e perguntar

- A tela exige dado novo: a rota nasce no `wyd-admin` (caso de uso e porta) e o SQL no `wyd-db`.
- A funcionalidade muda fronteira portal × admin.

## Armadilhas

- **Importar `pg` ou abrir DSN no portal**, mesmo no servidor.
- **Repassar o objeto do gateway** para o componente.
- **Confiar em checagem feita só na UI.**
