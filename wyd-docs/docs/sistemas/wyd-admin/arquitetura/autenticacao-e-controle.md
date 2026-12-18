> Pergunta: "como o BFF do portal prova ao `wyd-admin` que o chamador é ele, e como o admin pede kick e broadcast ao `wyd-server`?"
> Público: Arquitetura, `wyd-ops`, `wyd-admin` e quem for planejar o `wyd-server`
> Dono: arquitetura (decisão); `wyd-admin` (forma do elo portal → admin)

**Estado:** aceito — **decidido pelo dono**, nas duas opções recomendadas: **token de serviço por ambiente com dois valores na rotação** (`LAC-ADM-04`, §2) e
**HTTP interno síncrono com ack** (`LAC-ADM-03`, §3). As duas lacunas fecharam em
`lacunas.md`; `ADM-02` e `ADM-08` deixaram de estar bloqueadas por decisão. Nenhuma das duas exige
tabela, `GRANT` ou migration — a série segue em 34 arquivos e 109 tabelas.

## 1. Os dois elos, e o que eles **não** são

| Elo | Quem chama | O que precisa provar | Onde a forma mora |
|---|---|---|---|
| portal → admin | BFF do portal | que **o chamador é o BFF daquele ambiente**; a pessoa é afirmada no cabeçalho e o portal é a autoridade dela | esta página (§2) + `contrato-c4.md` §1 |
| admin → `wyd-server` | `wyd-admin` | que **o comando vem do admin** e vale para o processo daquele canal | esta página (§3); o endpoint nasce no plano do `wyd-server` |

Os dois elos **não** autenticam jogador, não emitem sessão e não carregam segundo fator: isso é do
portal (`0003`/`0004`, `LAC-POR-05`). E nenhum dos dois é rota pública — o admin não é exposto à
internet e o endpoint de controle mora na rede interna (`wyd-ops`).

Fronteira de confiança, explicitada porque é o que a decisão compra: **o admin não autentica pessoa**. Ele
confia em `X-Staff-Person-Id` porque quem o envia é o único detentor do token de serviço — a decisão (A) não assina o ator; ela autentica o chamador. Se o token vazar, o atacante não ganha "ser o
staff 42": ganha "ser o BFF", que é mais amplo. Foi esse o risco ponderado na escolha, e é ele que
justifica a rotação em dois passos de §2.3.

## 2. `LAC-ADM-04` — autenticação portal → admin

### 2.1 O que a decisão precisa resolver

1. Recusar chamada de fora da rede interna (inclusive de outro ambiente de deploy).
2. Impedir que um token de outro serviço (`wyd_game`, `wyd_portal` do banco) sirva como credencial de API.
3. Permitir rotação de segredo **sem janela de erro** — portal e admin não sobem no mesmo instante.
4. Não guardar segredo em tabela, log, resposta ou repositório (`AGENTS.md` §5, item 7).
5. Caber no que já está fixo no contrato: `Authorization: Bearer`, `401` sem token válido, `403` por
   papel, `400` sem `X-Trace-Id` (`RN-ADM-002`, `RNF-ADM-002`).

### 2.2 Opções

| # | Forma | Custo de 0.1.0 | Impede | Não impede | Veredito |
|---|---|---|---|---|---|
| **A** | **Token de serviço estático por ambiente** em `Authorization: Bearer`, sobre TLS interno, com **dois valores aceitos** durante a rotação | um segredo por ambiente no `wyd-ops`; nenhuma infra nova; ~20 linhas no componente `auth` | chamada sem token; chamada de outro ambiente (token diferente); token de banco usado como API | nada contra token vazado, exceto a rotação; não amarra o corpo ao chamador | **decidida** |
| B | mTLS: o BFF apresenta certificado de cliente emitido por CA interna | PKI interna (emissão, distribuição, expiração e revogação) + validação no admin | tudo o que A impede, **e** não depende de segredo copiável | o mesmo: vazamento do certificado continua sendo "ser o BFF" | não escolhida: melhor tecnicamente, caro demais para o único chamador de 0.1.0 |
| C | HMAC por requisição (`X-Signature` sobre método + rota + `sha256(corpo)` + `X-Staff-Person-Id` + timestamp) | código nos dois lados + janela de relógio; para anti-replay de `GET`, cache com estado | token vazado sozinho não basta (falta a chave de assinatura); corpo e ator amarrados | ainda é um segredo compartilhado; acrescenta o cache de nonce que a 0.1.0 não tem | não escolhida: evolução de A, não substituto |
| D | OIDC client credentials com JWT verificado por JWKS | um provedor de identidade de serviço (novo componente e novo custo) | tudo de B, com rotação automática | — | recusada: fora de escopo — o stack é Postgres + 1 serviço por canal |

### 2.3 Decisão (opção A), com o que a torna defensável

- **Um token, um detentor:** `WYD_ADMIN_SERVICE_TOKEN` existe só no BFF e no admin, por ambiente
  (`dev`, `staging`, `prod`), com valor distinto em cada um. Ambiente trocado é `401`, não "funciona".
- **Rotação em dois passos:** o admin aceita `WYD_ADMIN_SERVICE_TOKEN` e `WYD_ADMIN_SERVICE_TOKEN_NEXT`;
  o portal passa a enviar o novo; no deploy seguinte o antigo vira o atual e o `NEXT` fica vazio. Nenhuma
  janela com `401`.
- **TLS obrigatório no elo**, mesmo em rede interna: sem ele o token trafega em claro e a opção A deixa
  de valer.
- **Comparação em tempo constante** e token de 32 bytes ou mais (base64url), gerado pelo `wyd-ops`; o
  valor nunca entra em log, resposta, issue ou documento (`AGENTS.md` §5, item 7).
- **O que o token autoriza é o papel, não a pessoa:** `RN-ADM-001` continua decidindo `moderator` ×
  `admin`, e nas rotas de custódia o ator é `X-Actor-Account-Id` com conferência de titular no banco.

### 2.4 O que a decisão mudou

`ADM-02` destravou (autenticação, papel mínimo e `trace_id`), `RNF-ADM-002` ganhou o mecanismo, o
componente `auth` de `componentes.md` deixou de depender de lacuna e o `wyd-ops` passa a emitir e
rotacionar `WYD_ADMIN_SERVICE_TOKEN` + `WYD_ADMIN_SERVICE_TOKEN_NEXT` por ambiente. **Nenhuma tabela,
`GRANT` ou contagem de série mudou** — a decisão é de transporte, não de schema.

## 3. `LAC-ADM-03` — canal de controle com o `wyd-server`

### 3.1 O que a decisão precisa resolver

1. `POST /sessions/{id}/kick` só grava `released_at`/`released_reason = 'admin'` **depois do ack**
   (`contrato-c4.md` §4.4) — sem canal, essa promessa não existe.
2. `POST /broadcasts` precisa de contagem de destinos (§4.5) e não escreve tabela de jogo.
3. Prazo de 1,5 s no elo admin → server (`RNF-ADM-001`); timeout é estado **incerto** e reconcilia por
   `GET /actions/{key}` (§6).
4. O destinatário é o **processo de um canal**, que pode estar fora do ar enquanto o resto do servidor
   responde.
5. O lado de lá não tem plano: `planejamento-0.1.0/wyd-server/` e `wyd-net/` estão **vazios** (verificado). Quem fecha a forma do endpoint é o plano do `wyd-server`; esta decisão define só o
   **modelo de transporte** que ele terá de cumprir.

### 3.2 Opções

| # | Forma | Ack | Custo | O que muda no banco | Veredito |
|---|---|---|---|---|---|
| **A** | **HTTP interno síncrono**: admin chama `POST /internal/v1/control` no processo do canal; `200` devolve `{delivered_to}`; o mapa canal → URL vem de **configuração do `wyd-ops`**, não de tabela | imediato, dentro de 1,5 s | um endpoint novo no `wyd-server`; nada de infra | **nada** — 34 arquivos / 109 tabelas continuam | **decidida** |
| B | **Fila de comando em `ops`** (`ops.server_command`), dreno com `SELECT … FOR UPDATE SKIP LOCKED` como `0012`; o processo confirma por `UPDATE` | no próximo tick (assíncrono) | tabela, dreno, expurgo e reconciliação | **+1 tabela e +1 arquivo** (110 / 35) e a promessa do C4 §4.4 vira "assíncrono com prazo" | não escolhida: fica como reserva se o processo precisar receber comando com o servidor HTTP fora; reabrir exige decisão nova no `wyd-db` |
| C | Broker externo (NATS/Redis pub-sub) | imediato | serviço novo, com portas, credencial e operação próprias | nada | recusada: o stack é Postgres + processos; free tier não paga mais uma dependência |

### 3.3 Decisão (opção A), com o que a torna defensável

- **"Sem ack, sem escrita"** continua literal: o admin chama, espera `200`, e só então abre a transação
  que grava `released_at` e a auditoria. Processo fora do ar é `503 ADM_SERVER_UNAVAILABLE` **sem
  escrita** — o jogador não fica preso em estado meio-liberado.
- **Destino é configuração, não dado:** o mapa canal → URL pertence ao deploy (`WYD_SERVER_CONTROL_URLS`,
  por grupo/canal), porque muda com a topologia, não com o jogador. Guardá-lo em `game.server_channel`
  faria o banco de jogo carregar endereço de processo.
- **Autenticação do elo, mesmo padrão de §2:** segredo próprio (`WYD_SERVER_CONTROL_TOKEN`), distinto do
  token portal → admin — audiências diferentes não compartilham segredo. O `wyd-server` recusa comando
  sem ele (o `401` é do processo do jogo, não do admin); o admin nunca manda `X-Staff-Person-Id` para o
  processo do jogo, só o resumo da ação.
- **Transporte mTLS obrigatório (`ADR-OPS-0022`):** o elo `admin → server` usa TLS 1.3 com certificado
  de cliente emitido por CA interna (`WYD_SERVER_CONTROL_TLS_CA`, `_CLIENT_CERT`, `_CLIENT_KEY` no admin;
  `_TLS_CERT`, `_TLS_KEY`, `_TLS_CA` no servidor). Sem handshake válido não há HTTP e nada entra na fila;
  o token continua autorizando o comando. As sondas `/health`/`/ready`/`/serv00.htm` seguem HTTP no bind
  separado (`WYD_SERVER_HEALTH_BIND`) e o controle vive em `WYD_SERVER_CONTROL_BIND` (7111/7112 no
  Compose). Rotação é restart; `http://` é recusado no admin e material ausente/inválido derruba o boot.
- **Broadcast idempotente pelo lado do admin:** repetir a chave não reenvia; o `200` com
  `delivered_to` é o resultado gravado no registro de idempotência (`0033`).
- **Timeout é incerto, não sucesso:** `504` deixa a sessão como estava e a reconciliação é
  `GET /actions/{key}`, nunca chave nova.

### 3.4 O que a decisão mudou

`ADM-08` destravou, `RF-ADM-004`/`RF-ADM-005` ganharam o elo, `componentes.md` (`acoes` → `server`) deixou
de depender de lacuna, e o plano do `wyd-server` nasce com uma obrigação nomeada: endpoint de controle,
autenticação pelo segredo, ack com contagem e erro tipado. **Nenhuma tabela, `GRANT` ou contagem mudou**
— 34 arquivos e 109 tabelas continuam.

## 4. Decisão registrada

| Lacuna | Decidido | O que fica fora |
|---|---|---|
| `LAC-ADM-04` | **opção A**: token de serviço por ambiente, dois valores aceitos na rotação | mTLS (B), HMAC por requisição (C) e OIDC (D) não foram escolhidos para o portal→admin; voltar a eles exige decisão nova. O elo `admin → server` tem mTLS próprio pelo `ADR-OPS-0022` (`FATIA-002`) |
| `LAC-ADM-03` | **opção A**: HTTP interno síncrono `POST /internal/v1/control` com ack `200` | fila `ops.server_command` (B) e broker (C) não foram escolhidas; B abriria lacuna de schema no `wyd-db`, com lote e contagem próprios |

O "sim" foi dado pelo dono para as duas recomendações, e as lacunas fecharam na mesma
data em `lacunas.md`. Escrever `ops.server_command` continua fora desta página: se a opção B for reaberta,
a tabela nasce no `wyd-db`, com decisão registrada lá, como as anteriores (`M30`, `M31`).

## 5. Como se verifica

| Elo | Prova | Esperado |
|---|---|---|
| portal → admin | chamada sem `Authorization` | `401`, nenhuma linha em `audit_log` |
| portal → admin | token do ambiente errado | `401` |
| portal → admin | token válido com `X-Trace-Id` ausente | `400` |
| portal → admin | rotação: portal no token novo, admin aceitando os dois | `200` nos dois lados da janela |
| admin → server | processo do canal parado | `503 ADM_SERVER_UNAVAILABLE` e **nenhuma** escrita de `released_at` |
| admin → server | ack recebido | `released_at` e `released_reason = 'admin'` gravados, `audit_id` no `200` |
| admin → server | timeout | `504`; `GET /actions/{key}` devolve o desfecho real; sessão inalterada |
| admin → server | comando sem o segredo do elo | `401` no processo do jogo, sobre TLS |
| admin → server | handshake sem certificado de cliente, CA errada ou hostname errado | falha antes do HTTP; nenhum comando na fila e `503` no admin |

## 6. O que esta página não decide

| Assunto | Onde fecha |
|---|---|
| Papel mínimo por rota e autoria na auditoria | `RN-ADM-001`/`RN-ADM-002` e `M18-A`, já decididos |
| Formato do pacote de broadcast no fio do jogo (opcode, encode, limites) | `wyd-protocol` (2º piloto) e o plano do `wyd-server` |
| Porta, bind e topologia dos processos de canal | `wyd-server` + `wyd-ops` |
| Emissão, guarda e rotação dos segredos (cofre, `.env`, secret do runner) | `wyd-ops`; esta página só nomeia as variáveis |
| Forma de `ops.server_command`, se a opção B for reaberta | `wyd-db` (`ddl-confirmado.md` + nova lacuna em `lacunas.md`) |
