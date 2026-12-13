> Pergunta: "quais unidades de código o `wyd-portal` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-portal`
> Dono: equipe do wyd-portal
> Base: [fronteira.md](fronteira.md); [rotas-e-permissoes.md](rotas-e-permissoes.md); [consumo-do-banco.md](consumo-do-banco.md); [monitoramento.md](monitoramento.md); `wyd-admin/docs/arquitetura/componentes.md` (molde, não conteúdo)
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-25); implementado em 2026-12-04 (`V`, PR #336). O portal é Next.js
(TypeScript) e a árvore abaixo descreve unidades de responsabilidade; os arquivos reais estão em
`wyd-portal/src/`.

## `auth`

- **Responsabilidade:** autenticar pessoa no portal (e-mail/senha, sessão revogável, token de cerimônia) e manter a conta de jogo ligada à pessoa; aplicar segundo fator TOTP para staff.
- **API:** `login(email, senha)`, `logout(session_id)`, `verify_token(token, purpose)`, `require_role(role, mínimo)`, `require_mfa(person)`.
- **Invariantes:** senha nunca aparece em log; sessão só nasce depois do segundo passo para `admin`/`moderator`; `X-Staff-Person-Id` sem token válido é `401`; papel nunca vem do corpo; recuperação de segundo fator é ato de staff, nunca autoatendimento.
- **Depende de:** `banco` (`portal.person`, `person_session`, `person_token`, `person_authenticator`).
- **Testes:** token inválido, papel `member` em rota staff, reuso de token consumido, segundo fator ausente.
- **Risco de alteração:** alto — é a única barreira entre o navegador e o estado.

## `aplicacao`

- **Responsabilidade:** um caso de uso por operação; valida a entrada, chama as portas e devolve o DTO.
- **API:** função nomeada por caso de uso (`createListing`, `bid`, `externalMetrics`); a rota só despacha.
- **Invariantes:** nenhum SQL; toda escrita passa pelo cliente do gateway (`@/adaptadores/saida/gateway`); erro de entrada vira `DomainError` com código estável.
- **Depende de:** `dominio` e `auth`; fala com o `wyd-admin` pela porta de saída.
- **Testes:** unidade por regra e E2E contra o gateway; nenhum `pg` em `src/`.
- **Risco de alteração:** médio — o fio HTTP do gateway é contrato e não acompanha renomeação interna.

## `admin`

- **Responsabilidade:** cliente do `wyd-admin` (HTTP/JSON interno, contrato C4): kick, broadcast, ajuste de saldo, custódia de item.
- **API:** `kick(session_id)`, `broadcast(scope, message)`, `escrow(character_id, item)`, `deliver(escrow_id)`, `return(escrow_id)`, `cancel(escrow_id)`, com prazo de 1,5 s.
- **Invariantes:** sem ack não há escrita em `game.session`; timeout não é sucesso; toda chamada leva `Idempotency-Key` e `X-Actor-Account-Id`.
- **Depende de:** contrato C4 do `wyd-admin` (ainda proposto).
- **Testes:** dublê que não responde, ack atrasado, ack duplicado, erro tipado `409`.
- **Risco:** alto — o endpoint do `wyd-admin` ainda não tem plano; o cliente é escrito contra o contrato decidido e testado com dublê, nunca “aproximado”.

## `cache`

- **Responsabilidade:** cache de página e de consulta (ISR, cache de 60 s nos rankings, janela declarada na armaria).
- **API:** `revalidate(tag)`, `get_or_set(key, ttl, loader)`.
- **Invariantes:** ranking informa o instante de leitura/atualização e o limite aplicado; armaria declara a janela de cache; nenhum cache esconde escrita — escrita aparece no carregamento seguinte.
- **Depende de:** `banco`.
- **Testes:** TTL expirado recarrega; escrita aparece no próximo carregamento; cache não vaza entre contas.
- **Risco:** médio — cache stale dá número velho sem aviso.

## `monitoramento`

- **Responsabilidade:** cliente das fontes externas (Prometheus, Loki, Grafana) e agregação para o NOC.
- **API:** `query(promql)`, `query_range(...)`, `logs(service, level, text)`, `dashboards()`.
- **Invariantes:** fonte fora deixa **só** os cartões dela em “não medido”, sem zerar os demais; credencial e URL interna nunca chegam ao navegador (`RNF-POR-007`); nenhum card de CPU/RAM/latência vem de tabela de `portal`/`ops`.
- **Depende de:** `wyd-ops` (URL, credencial, intervalo, retenção).
- **Testes:** fonte fora → “não medido”; `limit` fora de 1–1.000 → `422`; metacaractere de LogQL → `422`.
- **Risco:** médio — fonte externa é ponto único de falha do NOC.

## `observabilidade`

- **Responsabilidade:** log estruturado, `trace_id` e métricas de rota.
- **API:** `log_action(ctx, action, outcome, duration_ms)`.
- **Invariantes:** sem corpo sensível, sem PII, sem segredo; `trace_id` sempre presente; varredura de log sem `password_hash`/`pin_hash`/`token_hash`.
- **Depende de:** nenhum módulo de negócio.
- **Testes:** captura de log em teste de contrato; varredura de segredo.
- **Risco:** baixo — mas log com PII é incidente, não bug cosmético.

## Implementação em 2026-12-04 (`V`)

| Unidade | Arquivo real | O que existe |
|---|---|---|
| `auth` | `wyd-portal/src/auth/{auth,password,session,staff,totp,validation}.ts` | login/logout, Argon2id, sessão JWT, staff e TOTP |
| `aplicacao` | `wyd-portal/src/aplicacao/caso_de_uso/*.ts` e `mercado/*.ts` | um caso de uso por operação de conta, conteúdo, armaria, mercado, CMS e admin |
| `dominio` | `wyd-portal/src/dominio/*.ts` e `mercado/*.ts` | regra pura, sem IO e sem SQL |
| `adaptadores` | `src/adaptadores/entrada/http/` e `src/adaptadores/saida/{gateway,admin}/` | rotas, cliente do gateway e cliente do `wyd-admin` |
| `admin` | `wyd-portal/src/adaptadores/saida/admin/cliente.ts` | cliente HTTP do `wyd-admin` com timeout e idempotência |
| `monitoramento` | `src/aplicacao/caso_de_uso/admin.ts` (`externalMetrics`) | consulta externa server-side e estado “não medido” quando a fonte falha |
| `observabilidade` | log estruturado na borda HTTP | `trace_id` por ação e ausência de PII/segredo |

O portal não fala com o PostgreSQL: o SQL vive no gateway `wyd-admin` e o portal só chama rotas
`/portal-*`. `cache` usa `force-dynamic` e `revalidate` do Next.js. Não há módulo `monitoramento`
próprio: a consulta externa vive no caso de uso `admin`.

```text
wyd-portal/
├── src/app/              # 19 páginas e 22 rotas de API
├── src/app/admin/_components/  # uma seção administrativa por arquivo; a rota só despacha
├── src/auth/             # sessão, senha, staff e TOTP
├── src/dominio/          # regra pura de conta, conteúdo, armaria, mercado, CMS e admin
├── src/aplicacao/        # casos de uso e portas
├── src/adaptadores/      # HTTP, gateway do portal e cliente do wyd-admin
├── src/bootstrap/        # ambiente e composição
└── tests/e2e/            # planejamento.mjs (PostgreSQL real + wyd-admin real)
```

*Página de arquitetura. O código existe em `wyd-portal/`; a árvore acima é a realizada, não a planejada.*
