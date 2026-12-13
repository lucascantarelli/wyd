# Threat model — autenticação e portal (wyd-portal)

> Pergunta: "quais são as ameaças, fronteiras de confiança e casos de abuso do auth/portal, e quais já têm teste automatizado?"
> Público: arquitetura, segurança, equipe do wyd-portal
> Dono: wyd-portal
> Base: `wyd-portal/src/auth/*`, `wyd-portal/src/aplicacao/*`, `wyd-portal/src/adaptadores/*`, `wyd-portal/src/app/api/*`, E2E `tests/e2e/planejamento.mjs`
> Revisado em: 2026-12-06
>
> **Estado:** aceito (2026-12-06)

## 1. Escopo e ativos

- **Ativos:** credenciais (senha, TOTP), sessão (`wyd_session`), dados de conta/personagem, carteira de mercado, PII (e-mail), ações administrativas (canal, moderação, economia, conteúdo, launcher).
- **Superfícies:** rotas públicas (`/`, `/login`, `/cadastro`, `/noticias`, `/rankings`, `/wydpedia/*`, `/atlas`, `/busca`, `/personagem/*`), BFF autenticado (`/conta/*`, `/mercado/*`), admin (`/admin/*`, `/api/admin/*`), APIs (`/api/auth/*`, `/api/conta/*`, `/api/mercado/*`, `/api/admin/*`).
- **Fora de escopo:** infraestrutura (DB, rede), cliente de jogo (wyd-client), launcher (coberto por ADR de assinatura).

## 2. Fronteiras de confiança

| # | Fronteira | Confiança | Controle |
|---|---|---|---|
| FB-1 | Navegador ↔ BFF (Next.js) | não confiável → confiável | HTTPS, cookie httpOnly/sameSite, CSRF via sameSite lax |
| FB-2 | BFF ↔ PostgreSQL | confiável → confiável | conexão interna, SQL parametrizado, least privilege por papel |
| FB-3 | BFF ↔ wyd-admin (HTTP) | confiável → confiável | token de job (Bearer), MFA para staff, idempotência |
| FB-4 | Staff ↔ ações admin | elevada | sessão + TOTP (replay protegido por step) |
| FB-5 | Pessoa ↔ própria conta/dados | parcial | autorização por person_id da sessão, nunca do cliente |

## 3. STRIDE — ameaças

### Spoofing (S)
- S-1: falsificação de sessão (cookie forjado) → mitigado por assinatura HS256 + registro vivo em `portal.person_session` (revogação no banco derruba o cookie).
- S-2: brute force de senha → mitigado por lockout (5 tentativas, 15 min) + `ops.login_attempt`.
- S-3: replay de código TOTP → mitigado por `last_used_step` (replay recusado).
- S-4: session fixation → cookie é emitido só após autenticação (login), não aceita jti externo.

### Tampering (T)
- T-1: alteração de payload (IDOR) → mitigado por autorização server-side por person_id da sessão.
- T-2: manipulação de parâmetros (preço, qty, delta) → validação server-side + constraints de DB.
- T-3: CSRF em mutações → mitigado por sameSite=lax + cookie httpOnly (mutações cross-site bloqueadas).

### Repudiation (R)
- R-1: negação de ação admin → mitigado por `ops.audit_log` (action, target, actor, timestamp).
- R-2: negação de transação de mercado → mitigado por `portal.market_ledger` + idempotency_key.

### Information Disclosure (I)
- I-1: vazamento de hash de senha → ficha admin não expõe `$argon2`.
- I-2: vazamento de PII (e-mail) em perfil público → perfil não exibe e-mail/moeda.
- I-3: token de verificação/reset em produção → só retornado em dev (NODE_ENV != production).
- I-4: erro verboso → DomainError com mensagem controlada.

### Denial of Service (D)
- D-1: lockout abusivo (DoS por bloqueio de conta) → identificador normalizado; risco residual (sem CAPTCHA).
- D-2: exaustão de sessões → TTL 8h, revogação em massa disponível.
- D-3: flood de login → rate limit não implementado (gap).

### Elevation of Privilege (E)
- E-1: membro acessando /admin → 403 (requireStaff).
- E-2: staff sem MFA executando ação → 401 (confirmStaffMfa).
- E-3: auto-compra no mercado → recusada (409).
- E-4: outsider criando disputa → 403.
- E-5: alteração de role via cliente → role vem do DB, nunca do payload.

## 4. Casos de abuso enumerados

| ID | Caso de abuso | Ameaça | Teste automatizado | Status |
|---|---|---|---|---|
| AB-01 | Login com senha errada 5x bloqueia conta | S-2 | `tests/e2e/planejamento.mjs` (fluxo login) | coberto |
| AB-02 | Cookie revogado no banco derruba sessão | S-1 | `tests/e2e/run.mjs` (afterRevocation) | coberto |
| AB-03 | Logout invalida cookie | S-1 | `tests/e2e/run.mjs` (afterLogout) | coberto |
| AB-04 | Membro acessa /admin → 403 | E-1 | `tests/e2e/planejamento.mjs` (memberAdmin) | coberto |
| AB-05 | Staff sem MFA → 401 | E-2 | `tests/e2e/planejamento.mjs` (noMfa) | coberto |
| AB-06 | Replay de código TOTP → 401 | S-3 | `tests/e2e/planejamento.mjs` (staffMfa/resetMfa) | coberto |
| AB-07 | IDOR: outsider cria disputa → 403 | E-4 | `tests/e2e/planejamento.mjs` (outsider) | coberto |
| AB-08 | IDOR: auto-compra → 409 | E-3 | `tests/e2e/planejamento.mjs` (selfBuy) | coberto |
| AB-09 | Ficha admin não expõe hash | I-1 | `tests/e2e/planejamento.mjs` (detail) | coberto |
| AB-10 | Perfil público não expõe PII | I-2 | `tests/e2e/planejamento.mjs` (profile) | coberto |
| AB-11 | Personagem apagado → 404 | I-2 | `tests/e2e/planejamento.mjs` (deletedChar) | coberto |
| AB-12 | Rascunho não aparece no público | I-2 | `tests/e2e/planejamento.mjs` (home) | coberto |
| AB-13 | Token de reset inválido/expirado → false | S-1 | `resetPassword` (unit, a adicionar) | parcial |
| AB-14 | IDOR em /api/conta/personagens (outro person_id) | E-5 | a adicionar | gap |
| AB-15 | Rate limit de login (DoS) | D-3 | não implementado | gap |

## 5. Gaps e recomendações

- **G-AB-1 (alto):** rate limit de login ausente (D-3). Recomendação: adicionar limite por IP + identificador (ex.: 10 tentativas/15min) antes de produção.
- **G-AB-2 (médio):** AB-14 (IDOR em personagens) não tem teste automatizado explícito; o E2E cobre parcialmente via listagem. Adicionar teste de acesso cruzado.
- **G-AB-3 (baixo):** AB-13 (token inválido) coberto indiretamente; adicionar teste unitário de `verifyEmail`/`resetPassword` com token inválido/expirado.
- **G-AB-4 (baixo):** CAPTCHA/anti-enumeração de e-mail no cadastro (cadastro retorna 201 mesmo para e-mail existente? verificar).

## 6. Testes automatizados adicionados

- `wyd-portal/tests/contrato/abuso-auth-portal.mjs` — testes de unidade para `normalizeEmail`, `sha256Hex` e comportamento de hashing de token (sem DB), documentando os casos AB-13 e a invariante de que o token é armazenado apenas como hash.
- Os casos AB-01..AB-12 já são exercitados pelo E2E `tests/e2e/planejamento.mjs` (listados acima).

## 7. Referências

- `wyd-portal/src/auth/auth.ts`, `session.ts`, `staff.ts`, `password.ts`, `totp.ts`, `validation.ts`
- `wyd-portal/src/aplicacao/*` e `wyd-portal/src/adaptadores/*`
- OWASP ASVS v4 (autenticação, sessão, autorização)
- `wyd-ops/docs/planos/estrategia-de-testes.md`
