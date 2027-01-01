# Senha numérica (a "segunda senha") — pesquisa e plano

> **Estado da implementação (2026-12-20):** o handler `_MSG_AccountSecure` (`0x0FDE`) e a
> validação real do PIN estão implementados no CPSock atual com a mudança de escopo aprovada pelo
> dono do produto; ver §6. A persistência do hash, do bloqueio e da auditoria no PostgreSQL entrou
> em §7. O fluxo real de troca do cliente 7662 foi medido no mesmo dia (`Alterar` na tela atual,
> `Alterar` na nova senha, repetir e `Alterar` envia `change_numeric=1`). As seções 3–5 preservam o
> histórico e o plano original de 2026-11-09.

Investigação de 2026-11-09 sobre a segunda credencial que o cliente 7662 pede **depois** do login,
na tela de personagem. É o que o jogador chama de "senha de números" e o cliente chama de
*lock password*. Este documento é a base do item `0x0FDE` do mapa
`docs/rust/08-checklist-funcionalidades.md` §1 (fora deste repositório).

## 1. O que é, quando aparece e como o jogador vive com ela

| Pergunta | Resposta (com fonte) |
|---|---|
| O que é | Uma segunda credencial **por conta**, só de dígitos, separada da senha de login. |
| Quando é pedida | Depois de escolher o canal e chegar à tela de personagem — **antes** de escolher o personagem que vai jogar. |
| Primeira vez | O jogador **cadastra** a senha ali mesmo, na primeira entrada; nas seguintes só valida. |
| Troca | Pelo painel da conta no site, informando a senha numérica atual e confirmando a nova. |
| Recuperação | Pelo "esqueceu login ou senha?" do site: o e-mail vinculado recebe a senha do jogo **e** a senha numérica. |

Fontes:
- Guia para novatos do WYD Global (RaidHut): "Após escolher o servidor você será levado a tela de
  personagem onde precisará **cadastrar uma senha numérica** antes de escolher seu personagem.
  Lembre bem da senha adicionada, pois você precisará dela sempre que for entrar no jogo."
  <https://feedback.kersef.com/en/knowledge-bases/21/articles/58185-guia-para-novatos>
- FAQ de recuperação de dados do WYD Global: como alterar a senha numérica (informando a atual) e
  como recuperá-la por e-mail junto com a senha do jogo.
  <https://feedback.kersef.com/en/knowledge-bases/21/articles/64301-recuperacao-de-dados>
- `Wyd2Client` (cliente C# alternativo que loga no servidor oficial): a tela de login recebe
  "nome de usuário, senha e **senha numérica**" — a segunda credencial viaja no login.
  <https://github.com/kevinkouketsu/Wyd2Client>
- `W2.Server.Node` (emulador privado em Node/TS): lista entre as entregas a live
  "senha numérica feita" — confirma que a implementação é do **servidor**, não do cliente.
  <https://github.com/Rechdan/W2.Server.Node>

## 2. No fio (cliente 7662)

O catálogo já portado tem o pacote e o tamanho; o handler foi implementado no CPSock em
2026-12-20 (ver §6).

| Opcode | Nome | Direções | Papel |
|---|---|---|---|
| `0x0FDE` | `_MSG_AccountSecure` | C→J tentativa · J→C aceite | leva a senha numérica |
| `0x0FDF` | `_MSG_AccountSecureFail` | J→C | recusa da senha numérica |

Corpo de 32 B, medido na referência (`docs/arquitetura/protocolo.md` §5, `Basedef.h:1586`):
`numeric_token[6]` no `+12`, `unknown[10]` no `+18`, `change_numeric: i32` no `+28`.
Já existe tipo Rust com teste de tamanho: `crates/wyd-protocol/src/payload/auth.rs`
(`AccountSecure::WIRE_LEN == 32`, opcode 4062/`0x0FDE` em `crates/wyd-protocol/src/lib.rs:90`).

Confirmação independente dos dois opcodes, com pacotes de exemplo (tentativa, recusa e aceite):
`wyd2encdec` — "Lock Password packets: try a password (Client → Server) `0xFDE`; wrong password
(Server → Client) `0xFDF`; correct password `0xFDE`".
<https://github.com/raphaelts3/wyd2encdec>

**UNVERIFIED (não inventar):** quantos dígitos o campo aceita (6 bytes dão de 1 a 6 dígitos, com
NUL de padding); o significado de `unknown[10]`; e se `change_numeric` significa "estou trocando a
senha" ou "primeiro cadastro". Nada disso vira regra antes da captura da CLIENT-06.

## 3. Estado no nosso servidor (2026-11-09; histórico)

| Peça | Estado | Onde |
|---|---|---|
| Coluna de hash | existe | `crates/wyd-db/migrations/0001_contas.sql` → `accounts.pin_hash TEXT` |
| Tipo de fio (32 B) | existe | `crates/wyd-protocol/src/payload/auth.rs` |
| Repositório de conta lê/escreve PIN | **não** | `crates/wyd-db/src/repo/accounts.rs` só expõe `id`/`login`/`role` |
| Handler `0x0FDE` no canal | **não** | `crates/wyd-server/src/cpsock.rs` atende `0x020D`, `CreateCharacter`, `DeleteCharacter`, `CharacterLogin` |
| Fluxo do cliente | **quebra aqui** | após `CNFAccountLogin` o cliente pede a senha numérica; sem resposta ele não chega à seleção |

Consequência prática: hoje o caminho de entrada termina no login (e na cerca de sessão). A tela de
seleção de personagem do cliente oficial só é alcançável porque o cliente 7662 tolera não receber
o pedido de PIN em alguns fluxos — o que **não** é o comportamento do servidor oficial e precisa ser
fechado com a implementação abaixo.

## 4. Plano de implementação (com as regras que não podem ser quebradas)

1. **Ordem**: `_MSG_AccountLogin` (`0x020D`) → `_MSG_CNFAccountLogin` → **exigir**
   `_MSG_AccountSecure` (`0x0FDE`) e só então aceitar `CreateCharacter`/`DeleteCharacter`/
   `CharacterLogin`. Timeout curto entre o `CNF` e o PIN, rate-limit por conta **e** por IP
   (`docs/rust/06-observabilidade-runbooks.md`), recusa sempre com `0x0FDF`.
2. **Primeira vez** (`pin_hash IS NULL`): o mesmo pacote cadastra. Grava **Argon2id**
   (`AGENTS.md` §3 invariante 6), audita em `ops.audit_log` (a trilha chamada `admin_audit` no plano
   original daquela data), e a sessão só abre depois.
3. **Verificação** com `argon2id verify` (tempo constante); PIN **nunca** entra em log, métrica,
   resposta de erro ou `tracing` span.
4. **Tentativas**: 5 falhas em 10 min por conta → bloqueio temporário com auditoria e métrica;
   a resposta ao cliente não distingue "conta sem PIN" de "PIN errado".
5. **Cerca de sessão**: hoje `claim_session` abre no login (`cpsock::handshake` →
   `session.rs`). Mover a abertura para **depois** do PIN fecha o bypass de "entrar sem a segunda
   senha" e continua garantindo uma sessão viva por conta entre canais (`0030_sessao_unica.sql`).
6. **Portal** (`wyd-portal`): troca da senha numérica pelo painel da conta, informando a atual,
   passando por `adminCall` (sessão de staff/`moderator_id`), gravando só hash e auditando —
   o browser nunca vê PIN nem DSN.
7. **Testes** (na issue que implementar): golden de 32 B; PIN certo, errado e ausente; cadastro na
   primeira vez; bloqueio após N falhas; `change_numeric`; e um teste que falha se o PIN aparecer
   em qualquer linha de log ou resposta de erro.

## 5. Por que isso é prioridade do caminho de entrada

Sem PIN o fluxo do cliente oficial para na tela de personagem, e a seleção de personagem que já
temos (resultado no banco, corpo UNVERIFIED) nunca é alcançada em condições reais. É o primeiro item
⬜ do mapa de funcionalidades e depende só de nós — não de captura nova, porque o layout de 32 B já
está medido na referência.

## Persistência do bloqueio (2026-11-09)

`pin_failures` e `pin_locked_until` agora vivem em `accounts` (0001 consolidada): reiniciar o
canal não zera tentativas. 5 falhas → 10 minutos (`auth.rs`), zerado por PIN correto.
Teste: `crates/wyd-server/tests/sistema/pin_persistencia.rs` (novo `Authenticator` continua bloqueado).

Desbloqueio manual (staff, auditado pela operação):

```bash
docker compose exec -T db sh -c 'psql -U "$POSTGRES_USER" -d "${POSTGRES_DB:-wyd}" \
  -c "UPDATE accounts SET pin_failures = 0, pin_locked_until = NULL WHERE login = '"'"'LOGIN'"'"';"'
```

## Troca de PIN em duas etapas (decisão nossa, 2026-11-09)

> **Atualização 2026-12-20:** o cliente 7662 real envia `change_numeric=0` com o PIN atual e, na
> mesma conexão, `change_numeric=1` com o PIN novo depois da tela `Repita Nova Senha(2)`. O CPSock
> atual implementa esse contrato (`aplicacao/validar_pin.rs` e `cpsock/pin.rs`); o esquema 1/2
> abaixo foi uma decisão nossa sem fonte e não é o que o cliente 7662 envia. Fica como histórico.

O `0x0FDE` traz `change_numeric: i32` em +28. Sem fonte sobre a semântica do 7662, o fluxo é:

| Passo | `change_numeric` | `numeric_token` | Servidor faz |
|---|---|---|---|
| 1 | `1` | PIN **atual** | confere via `secure_pin` (conta falhas), responde `0x0FDE` e arma a troca; **não abre sessão** |
| 2 | `2` | PIN **novo** | grava o hash novo (`change_pin`), zera falhas, responde `0x0FDE` e abre a sessão |

`change_numeric = 2` sem o passo 1, ou passo 1 com PIN errado, recebem `0x0FDF`.
Prova: `crates/wyd-server/tests/sistema/pin_troca.rs::troca_de_pin_exige_o_atual_e_invalida_o_antigo`
(inclui o PIN antigo recusado no banco e no fio depois da troca).
Se o cliente 7662 real usar outro caminho (a fonte diz que o WYD Global troca pelo site),
este fluxo é o nosso, não uma imposição do protocolo.

## Mesmo fluxo pelo portal (2026-11-09)

O portal não fala com o banco nem reimplementa o protocolo: a tela de conta chama
`POST /api/panel/pin` (BFF), que chama `account_web/change_pin` no gateway; o gateway abre
uma conexão CPSock **real** e executa `0x0FDB` (login com a senha da conta) seguido das
duas etapas do `0x0FDE` descritas acima (`crates/wyd-admin/src/service/pin.rs`).

- O `login` vem da conta da sessão do portal (`getPanelAccount`), nunca do corpo do browser.
- A senha da conta é exigida porque o `0x0FDE` só existe depois do `AccountLogin`; ela não é
  guardada em cookie nem em log.
- `0x0FDF` no passo 1 vira "PIN atual incorreto ou conta bloqueada por tentativas" — o
  servidor usa o mesmo opcode para os dois casos, então a tela não promete distingui-los.
- Prova: `crates/wyd-server/tests/sistema/portal_pin.rs::troca_de_pin_pelo_portal_funciona_e_invalida_o_antigo`
  (troca pelo caminho do portal, PIN antigo recusado e novo aceito no fio, hash conferindo só
  o novo) e `wyd-portal/src/app/api/panel/pin/route.test.ts` (sessão, validação e recusa).

## Senha de login definida no cadastro do portal (2026-11-14)

Não existe um "primeiro acesso" separado para a senha de login: ela é definida **quando a conta é
criada** em `/contas`. O formulário pede login, senha e papel; a senha vale para o portal e para o
cliente, porque as duas bordas comparam o mesmo `accounts.password_hash` (Argon2id).

- Limite do **jogador**: 8 a 12 **bytes** UTF-8 — o campo `account_password[12]` do
  `_MSG_AccountLogin`. Acento conta dois; medir caractere aceitaria senha que o cliente trunca.
- O portal recusa antes de chamar o gateway (`src/lib/senha.ts`), o gateway revalida
  (`create_account` → `valid_game_password`) e a conta só é gravada com o hash já calculado.
  Não há truncamento em nenhum ponto.
- **Staff** (moderador/admin) mantém o mínimo de 8 bytes e **não** tem o teto de 12: essa senha
  nunca é digitada no cliente.
- O **PIN** continua sendo cadastrado no primeiro login do cliente (seções acima); não é
  coletado no portal.
- Conta criada fora do portal (seed de staff, import) continua passando por `set_credentials`.

Provas: `crates/wyd-admin/src/api/accounts.rs`
(`senha_do_jogo_cabe_em_doze_bytes`, `teto_de_doze_bytes_vale_so_para_jogador`),
`crates/wyd-admin/tests/contrato/transporte.rs::moderator_cannot_create_staff` e
`wyd-portal/tests/unidade/lib/senha.test.ts`.

## O botão "Alterar" e o fluxo real de troca do cliente 7662 (medido em 2026-12-20)

A captura real completa (sessão `pin-novo6-164733`, mais as sessões `pin-novo6-165821` e
`pin-volta-165942` com o CPSock corrigido) mostra que a troca de PIN do cliente 7662 acontece em
três telas usando o botão **Alterar**:

| Tela | Ação | Efeito observado |
|---|---|---|
| `Insira Senha(2)` | digitar o PIN atual e clicar `Alterar` | envia `_MSG_AccountSecure` (`0x0FDE`, 32 B) com `change_numeric=0` e o PIN atual em `numeric_token[6]` (dígitos + NUL); aceite abre `Insira Nova Senha(2)` localmente |
| `Insira Nova Senha(2)` | digitar a nova senha e clicar `Alterar` | avança para `Repita Nova Senha(2)` sem enviar frame; o título exibe os dígitos como `*` |
| `Repita Nova Senha(2)` | repetir a nova senha e clicar `Alterar` | envia `_MSG_AccountSecure` com `change_numeric=1` e a nova senha em `numeric_token[6]`; o cliente fecha o diálogo e vai para a seleção |

O botão `Confirmar` na tela `Insira Nova Senha(2)` não avançou nem enviou frame nas sondas
(`pin-novo`, `pin-novo2`, `pin-novo3`); `Cancelar` fecha o diálogo sem enviar `0x0FDE`.

Layout do frame (32 B, header de 12 B em LE): `Size` @0, `KeyWord` @2, `CheckSum` @3,
`Type` @4 (**ofuscado**, decodificar antes de ler), `ID` @6, `ClientTick` @8,
`numeric_token[6]` @12, `unknown[10]` @18, `change_numeric: i32` @28. Nas capturas de
2026-12-20, `numeric_token` veio com 4 dígitos e dois NULs (sem duplicação) e `unknown[10]` todo
zero nas duas etapas.

A referência oficial do WYD Global descreve a mesma sequência (informar a atual, clicar Alterar;
escolher a nova, clicar Alterar; repetir e clicar Alterar) e o handler `CFileDB.cpp` da referência
da comunidade aceita `ChangeNumeric=1` depois da verificação na mesma sessão. A medição anterior
de 2026-11-15 (proxy TCP/UDP, `tools/client/captura-live.mjs`) registrou um único `0x0FDE` com
`change_numeric=0` e o valor duplicado em `numeric_token[6]` (`8642` → `864286`); a captura real
de 2026-12-20 não repetiu a duplicação, e a tolerância a prefixo duplicado em
`dominio/pin.rs::candidatos` permanece para compatibilidade. Com `pin_hash` nulo, o primeiro
`0x0FDE` continua cadastrando o PIN; a troca completa grava o hash novo na fonte de contas.

**Implementado no CPSock (2026-12-20):** `crates/wyd-server/src/aplicacao/validar_pin.rs` mantém
`verificado` por conexão (`change_numeric=0` confere/cadastra; `change_numeric=1` só grava o PIN
novo depois disso); `crates/wyd-server/src/adaptador/entrada/cpsock/pin.rs` responde ao primeiro
aceite e continua no loop de PIN para processar o segundo `0x0FDE` (ou devolver o próximo frame à
seleção). O README do cliente registra o roteiro visual e a evidência das sondas.

## Reset auditado da segunda senha (jogador que esqueceu o PIN)

- Gateway: `POST /admin/v1/account_admin/reset_numeric_pin` com `{"login","reason"}`; staff
  obrigatório (`authorization: Bearer <token>` + `x-wyd-actor: <id>:<papel>`), motivo com 3 a 200
  caracteres. Apaga `pin_hash` e zera `pin_failures`/`pin_locked_until` (`clear_pin_hash`), e
  grava `accounts.pin_reset` na trilha com alvo `account:<id>` e o motivo.
- Portal: botão **Redefinir 2ª senha** no painel de contas (`contas/moderation-panel.tsx` →
  `moderation-actions.ts` → `server/accounts.ts::resetAccountPin`), com motivo obrigatório.
- O jogador então abre o cliente, faz login com a senha da conta e digita o PIN novo no diálogo
  (Confirmar ou Alterar): a conta está em "primeira entrada" e o canal grava o valor.

## Autoatendimento: link de uso único por e-mail

O reset por staff não escala para o jogador que esqueceu o PIN. O caminho de autoatendimento usa
o **e-mail da conta** como fator de prova:

1. Na área **Minha conta**, o jogador cadastra o e-mail (`POST /api/panel/email` →
   `account_web/set_email`); o gateway valida a forma e audita `panel.email`.
2. "Enviar link de reset" (`POST /api/panel/pin-reset`): o **portal** gera um token de 256 bits,
   manda ao gateway só o `sha256` (64 hex) e envia o link por e-mail. O gateway grava em
   `pin_reset_token` com validade de **15 minutos**, invalidando links anteriores da conta, e
   audita `accounts.pin_reset_request`.
3. O jogador abre `/conta/pin-reset?token=…` (exige sessão do portal) e confirma
   (`POST /api/panel/pin-reset/confirmar` → `account_web/confirm_pin_reset`): o token é
   consumido **uma vez** (`used_at`), o PIN é apagado com o mesmo `clear_pin_hash` do reset por
staff e a trilha recebe `accounts.pin_reset_self`.
4. No próximo acesso ao cliente, o diálogo da segunda senha cadastra o PIN novo.

O token em claro só existe na URL entregue por e-mail: não é logado, não é gravado (só o hash) e
não volta em resposta. Token expirado, já usado ou desconhecido respondem a mesma recusa.

Verificado num navegador real (Chromium) com o portal em container e `PIN_RESET_MAIL_ENDPOINT`
apontando para um coletor local: cadastro do e-mail, envio com destino mascarado
(`qa*****@example.com`), abertura do link capturado, confirmação com `pin_hash` indo para NULL e
`accounts.pin_reset_self` na trilha, recusa do token já usado (“link inválido ou expirado”),
token ausente/malformado sem quebrar a página e **503** com mensagem honesta quando o provedor
não está configurado. Detalhes em `docs/rust/evidencias/pin-reset-portal-2026-11-15.md`.

Configuração do envio (portal): `RESEND_API_KEY` e `PIN_RESET_FROM` (remetente verificado no
provedor). Sem as duas, a rota responde **503** — o portal nunca reporta envio que não houve.
`PORTAL_BASE_URL` define o domínio do link. `PIN_RESET_MAIL_ENDPOINT` permite apontar para um
coletor local em desenvolvimento/teste.

## 6. Implementação no CPSock atual e mudança de escopo aprovada (2026-12-20)

**Mudança de escopo aprovada pelo dono do produto no pedido de 2026-12-20.** O plano original desta
página foi escrito para o banco/portal de 2026-11-09 (PostgreSQL `game.account.pin_hash`,
`admin_audit` — hoje `ops.audit_log` —, persistência de bloqueio, portal e abertura de
`claim_session` depois do PIN). A fatia aprovada para o CPSock atual é a validação real do PIN no
`contas.dev`, sem migrar o login do CPSock para o PostgreSQL nem alterar o portal; a persistência
no PostgreSQL foi fechada em §7. O que fica fora desta fatia continua pendente e nomeado no fim
desta seção.

| Peça entregue (`V`, 2026-12-20) | Onde |
|---|---|
| Fonte de contas com PIN opcional no terceiro campo (`login:senha_hash:pin_hash`, ambos Argon2id); linha de duas colunas continua aceita | `crates/wyd-server/src/adaptador/saida/arquivo/contas.rs` |
| Verificação Argon2id, cadastro na primeira entrada, troca e tentativas em memória (5 falhas → 600 s; PIN certo zera) | `crates/wyd-server/src/adaptador/saida/arquivo/contas/pin.rs` |
| Regras puras de PIN (4 a 6 dígitos ASCII; tolerância histórica a prefixo duplicado; motivos e rótulos sem dígitos) | `crates/wyd-server/src/dominio/pin.rs` |
| Caso de uso `AccountSecure`: conferir, cadastrar, validar `verificado` na conexão e gravar PIN novo com `change_numeric=1` depois de `change_numeric=0` | `crates/wyd-server/src/aplicacao/validar_pin.rs` |
| Handler `0x0FDE` depois do `CNFAccountLogin`: aceite `AccountSecure` header-only de 12 B (ID 1); recusa `AccountSecureFail` de 13 B (motivo 1 B) e fecha; mantém o loop de PIN após o aceite para receber a troca real `change_numeric=1` e devolve o próximo frame à seleção; `CharacterLogin`/`CreateCharacter`/`DeleteCharacter` antes do PIN recebem `AccountSecureFail`; conta sem PIN segue para a seleção e o primeiro `0x0FDE` cadastra em memória | `crates/wyd-server/src/adaptador/entrada/cpsock/pin.rs`; `servidor.rs`; `resposta.rs`; `conexao.rs` |
| CLI/bootstrap geram e conferem `contas.seed`/`contas.dev` com `pin_hash`; `WYD_SERVER_LOGIN_PIN` e `WYD_ADMIN_ACCOUNTS_PIN` documentados | `wyd-client/tools/src/contas.rs`; `crates/wyd-server/src/bootstrap/contas.rs`; `.env.example` |
| Testes de fio e unidade: PIN certo/errado/ausente, `CreateCharacter`/`DeleteCharacter`/`CharacterLogin` antes do PIN, duplicado do Alterar, primeiro cadastro, 5 falhas, troca real `change_numeric=0` → `change_numeric=1` (PIN atual confere, PIN novo grava, antigo recusado e novo aceito), troca sem verificar, `change_numeric` fora de 0/1, PIN novo inválido mantém o PIN atual, formato inválido, EOF antes de verificar PIN exigido não vira aceite, EOF em conta sem PIN ou depois do aceite vira aceite, `alterar_pin` inválido/conta ausente, resposta/rótulos sem PIN; teste e2e do binário real captura log do CPSock em PIN errado, correto e troca (`mode=alterado change=1`) e falha se o PIN aparecer em log, resposta ou rótulo | `crates/wyd-server/src/adaptador/entrada/cpsock/testes_pin.rs`; `cpsock/testes_pin_encerramento.rs`; `contas/testes.rs`; `aplicacao/validar_pin.rs`; `dominio/pin.rs`; `bootstrap/contas/testes.rs`; `crates/wyd-server/tests/e2e/pin_sem_log.rs` |
| Suite real contra o cliente 7662 e o CPSock: PIN-04 recusa, PIN-05 aceite, PIN-06 Alterar, PIN-07/07B Cancelar; fluxo completo de troca medido em sondas reais (`pin-novo6-164733`, `pin-novo6-165821`, `pin-volta-165942`) com log `mode=alterado change=1` e PIN restaurado | `wyd-client/automacoes/client/login/README.md`; evidência `testes-login-20261220-125213` (`52/44/0/4/3/1`) e `testes-login-20261220-130450` (PIN-07B PASS) |

**Regras mantidas:** o PIN nunca entra em log, métrica, resposta de erro, span nem detalhe de
auditoria; os logs usam só rótulos estáveis (`pin_incorreto`, `pin_bloqueado`, `troca_nao_armada`).
O rate-limit de rede continua sendo o `consumir_taxa()` do `wyd-net`; sem DSN o bloqueio por conta
é o estado em memória acima e, com `WYD_DB_URL_GAME`, fica em `game.account` (§7). Não foi criado
timeout curto adicional entre o `CNFAccountLogin` e o PIN: o cliente 7662 digita o PIN na tela e a
conexão só termina por EOF/ociosidade da camada de rede. A sessão persistida continua abrindo antes
do `CNFAccountLogin` e é liberada com `Disconnect` quando o PIN é recusado.

**Fora do escopo desta fatia (permanece pendente):** mover a abertura de `claim_session` para depois
do PIN, troca pelo portal (`POST /api/panel/pin`) e reset/autoatendimento. O fluxo real de troca do
cliente 7662 foi confirmado em 2026-12-20: `change_numeric=0` com o PIN atual (tela
`Insira Senha(2)` + `Alterar`), depois `change_numeric=1` com o PIN novo (tela
`Repita Nova Senha(2)` + `Alterar`), com o servidor gravando o hash novo e respondendo
`AccountSecure`; `Confirmar` na tela `Insira Nova Senha(2)` não avança e o roteiro visual está em
`wyd-client/automacoes/client/login/README.md`.

## 7. Persistência do PIN no PostgreSQL (2026-12-20)

**Plano registrado antes do código e executado (V, 2026-12-20):** com `WYD_DB_URL_GAME` configurada,
o login continua conferindo a senha no arquivo de contas (`contas.dev`), mas o PIN passa a ser lido
e gravado em `game.account`: `pin_hash`, `pin_failure_count` e `pin_locked_until`. O SQL fica em
`crates/wyd-db/src/adaptador/postgres/pin.rs` e é exposto por `AdaptadorCore`
(`pin_configurado`, `conferir_pin`, `alterar_pin`), em transação com `SELECT ... FOR UPDATE` na
conta para incremento atômico de falhas, bloqueio de 5 falhas por 600 s, reset no PIN correto ou na
expiração, cadastro na primeira entrada e troca. Cada cadastro, troca e disparo do bloqueio grava
`ops.audit_log` (a trilha que o plano de 2026-11-09 chamava de `admin_audit`) na mesma transação,
com ator `account`, alvo `account:<id>` e detalhe sem PIN nem hash; as ações são
`account.pin.register`, `account.pin.change` e `account.pin.lockout`. Não houve migration nova: as
colunas já existiam em `0005_game_account.sql` e a trilha em `0002_ops_audit.sql`.

No `wyd-server`, `crates/wyd-server/src/adaptador/saida/postgres/contas.rs` (`ContasComPin`)
delega senha/contagem ao arquivo e o PIN ao banco quando há DSN; sem DSN o bootstrap usa direto o
adaptador em arquivo e mantém as tentativas em memória. Falha de leitura ou conta ausente no banco
fecham a entrada (`pin_configurado` devolve `true`; `conferir_pin` recusa) em vez de liberar o login
sem o segundo fator.

**Provas medidas (V):** `cargo test -p wyd-server --features pg --test sistema pin_pg` passou 1
teste real contra PostgreSQL 17 cobrindo cadastro, 1 falha e reset, 5 falhas com bloqueio, nova
instância do adaptador ainda bloqueada, expiração do bloqueio, troca de PIN com PIN antigo recusado,
auditoria sem PIN/hash no detalhe e conta ausente; `cargo test -p wyd-server --features pg --test
sistema pin_processo_pg` passou 1 teste do processo real `wyd-server` com cadastro pelo fio `0x0FDE`,
5 recusas (`PinIncorreto` até a 5ª, `PinBloqueado`), auditoria e reinício do processo ainda recusando
o PIN correto como `PinBloqueado`. Também passaram `cargo fmt -p wyd-db -p wyd-server -- --check`,
`cargo clippy -p wyd-db -p wyd-server --all-targets -- -D warnings` (com e sem `--features pg`),
`cargo test -p wyd-server --all-targets` e `cargo test -p wyd-db --test qualidade` (teto de 300 linhas,
2 testes); a suíte PostgreSQL completa `--test sistema` teve 10/16 verdes e 6 falhas preexistentes
fora do PIN (4 asserções de `equip[0].effect` em `troca_canal`/`sessao_processo` e 2 testes antigos
que esperam `result=aceito` após fechar sem PIN; comportamento restabelecido para conta sem PIN em
`lacunas.md` §29, complemento de 2026-12-22).

**Ajuste de 2026-12-20 (V):** `ContasComPin::conferir_pin` deixou de gerar o hash Argon2id antes de
consultar o banco. O hash do PIN novo agora é gerado somente no ramo `pin_hash IS NULL` de
`crates/wyd-db/src/adaptador/postgres/pin.rs` (primeiro cadastro), dentro da transação com
`SELECT ... FOR UPDATE` na conta: isso serializa tentativas concorrentes de primeiro cadastro, e só
a transação que vê `pin_hash` nulo gera o hash e grava um único `account.pin.register`; as demais
esperam a trava e conferem o hash já gravado. Falha ao gerar o hash é recusa sem escrita
(`Incorreto`). `AdaptadorCore::conferir_pin`/`pin_sql::conferir` recebem só os candidatos
normalizados; o último candidato é o PIN novo usado no primeiro cadastro, sem parâmetro duplicado
(`novo` removido). Contas com PIN cadastrado só verificam o hash existente, inclusive quando o hash
gravado não é parseável (recusa sem sobrescrever). `alterar_pin` continua recebendo o hash gerado
pelo servidor no momento da troca. Medido em PostgreSQL 17 descartável: `pin_pg` 3/3 (hash
permanece o mesmo após tentativa errada e correta, sem nova auditoria de cadastro; cadastro
concorrente com um único hash e uma única auditoria; hash inválido no banco é recusado e
preservado) e `pin_processo_pg` 1/1; `cargo test -p wyd-server --lib pin` 26/26, `cargo test -p
wyd-db --test qualidade` 2/2, `cargo fmt -p wyd-db -p wyd-server -- --check`, `cargo clippy -p wyd-db -p
wyd-server --all-targets -- -D warnings` (com e sem `--features pg`) e `git diff --check` verdes.
Sem commit/push.
