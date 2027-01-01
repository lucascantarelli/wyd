# B7 — sessão CPSock completa em fatias

> **Pergunta:** como quebrar a fase `B7` (`LBOT-08`) em fatias pequenas de implementação e teste,
> sem deixar a sessão do bot depender de um único passo gigante? **Público:** `wyd-bots`, QA de
> `wyd-server`. **Dono:** `wyd-bots`. **Base:**
> [`populacao-de-bots-e-ia.md`](populacao-de-bots-e-ia.md) §5.2 e §8; [`lacunas.md`](../../lacunas.md)
> `LBOT-08`; [`s-bot-0-limite-de-rede.md`](../../../wyd-server/docs/planos/s-bot-0-limite-de-rede.md).
> **Revisado em:** 2027-01-01.
>
> **Estado: em execução (`P`/`V`).** `B7.1` implementada e verificada em 2027-01-01 (`V`), sem
> alterar o contrato de `login`/`mover`; `B7.2`–`B7.6` seguem planejadas. Ordem obrigatória:
> `B7.1` → `B7.2` → `B7.3` → `B7.4` → `B7.5` → `B7.6`. `S-BOT-0` é independente e pode correr em
> paralelo; o teste de 29 sessões de `B7.6` não depende do override de ambiente.

## 1. Recorte e restrições

- Hoje `crates/wyd-bots/src/porta/cliente_cpsock.rs` tem só `login`/`mover` (`ResultadoLogin`,
  `ResultadoMovimento`), `adaptador/cliente/cpsock.rs` só faz login sem PIN e um `Action`, e as
  contas `admin*` têm PIN (`V`: `testes_pin.rs`; `servidor.rs` linha ~205 exige PIN quando
  `contas.pin_configurado`). O cliente atual não envia `AccountSecure`.
- O servidor responde ao PIN aceito com `AccountSecure` header-only de 12 B; PIN errado/ausente
  responde `AccountSecureFail` 13 B (cabeçalho + motivo) e fecha a conexão (`V`: `pin.rs`,
  `resposta.rs`, `testes_pin.rs`). O layout do `AccountSecure` C2S é 32 B: `numeric_token[6]` em
  `@12` (4 dígitos + zeros, como em `testes_pin.rs`), `unknown[10]` em `@18`, `change_numeric i32`
  em `@28` (`V`: `payload/autenticacao.rs`).
- `cpsock.rs` do bot tem cerca de 281 linhas (teto 300 do crate): qualquer crescimento divide o
  arquivo em módulos irmãos antes de passar do teto.
- Segredo (senha/PIN) nunca aparece em `Debug`, erro, relatório, log ou payload de teste; só tipo,
  `session_id`, `slot`, `client_tick` e contagem (`AGENTS.md` §5, item 7).
- Testes em loopback real contra `wyd_server::adaptador::entrada::cpsock::atender` com fonte de
  contas real e `SessoesDoCanal`/repositório em memória (padrão de `tests/cpsock.rs` e
  `tests/jogo/suporte.rs`), sem `sleep`, com timeout/evento.
- `B7` não implementa as famílias de `S-BOT-1`: entrega sessão, PIN, fila de eventos, ações
  mínimas, logout/reconexão, CLI e população de 29 sessões. Party/trade/guilda/loja/crafting/
  guerras só entram em `B8`+ depois de `S-BOT-1`.

## 2. Fatias (ordem de execução)

| Fatia | Entrega | Depende | Critério de aceite |
|---|---|---|---|
| `B7.1` | modelo/porta de sessão + eventos tipados + relógio/prazo | — | contrato compila e testes puros passam sem socket |
| `B7.2` | envio/tratamento de `AccountSecure`/`AccountSecureFail` e recusa de login | `B7.1` | login com PIN certo aceita; PIN errado/ausente e `AlreadyPlaying` dão erro tipado sem segredo |
| `B7.3` | login + seleção + entrada com leitura concorrente e fila de eventos | `B7.2` | uma única conexão faz login/PIN/seleção/entrada e entrega eventos em ordem, sem descartar não solicitados |
| `B7.4` | `Action`/movimento na sessão persistente, `ClientTick`, escritor serializado e eventos multicast/chat/painel | `B7.3` | passo na mesma conexão gira `ClientTick`; escritas concorrentes serializam; chat/painel e resposta de ação chegam à fila |
| `B7.5` | logout explícito, fechamento limpo e reconexão | `B7.3`–`B7.4` | `CharacterLogout` responde `CNFCharacterLogout` e libera a conta; nova sessão da mesma conta entra depois do logout; sessão concorrente sem logout é recusada |
| `B7.6` | CLI `sessao <slot>`, bootstrap e relatório sem segredo + 29 sessões em loopback | `B7.1`–`B7.5` | CLI conclui sessão completa e não imprime segredo; 29 sessões simultâneas concluem e saem sem `sleep` |

### `B7.1` — modelo, porta, eventos e prazo

- Criar `crates/wyd-bots/src/porta/sessao_cpsock.rs` (reexportado por `porta/mod.rs` quando
  houver) com a porta de sessão (`abrir`, `enviar_action`, `receber_evento`, `logout`/`fechar`) e
  os tipos puros de credencial e evento. Manter `porta/cliente_cpsock.rs` e o contrato
  `login`/`mover` intactos para `B4`/`B5`.
- `CredencialCpsock` guarda conta, senha e PIN opcional, sem `Debug` que revele valores; evento
  tipado (`LoginAceito`, `PinAceito`, `SelecaoAceita`, `PersonagemEntrou`, `AcaoAceita`,
  `Recusa { motivo }`, `Painel { texto }`, `Fechado { motivo }`), com `MotivoDeRecusa` sem texto
  livre de socket.
- Reutilizar `prazo.rs`/relógio local para timeout; não criar thread nem socket nesta fatia.
- Testes: dublê de porta em memória prova ordem/entrega de eventos e timeout sem socket; `Debug`
  de credencial não contém senha/PIN; `cargo test -p wyd-bots` mantém os testes atuais verdes.
- Aceite da fatia: tipos e porta compilam, testes puros passam, nenhum segredo em `Debug`/erro.

**Implementado em 2027-01-01 (`V`):** `crates/wyd-bots/src/porta/sessao_cpsock.rs` (
`CredencialCpsock`, `PortaDeSessaoCpsock`, eventos, motivos, `ErroDeSessao`, `PassoDeSessao` e
`PrazoDaSessao`) e `porta/sessao_cpsock/testes.rs` com porta falsa em memória; `porta/mod.rs`
exporta o módulo. Evidência: `cargo test -p wyd-bots` exit 0 (contrato, cpsock, jogo, qualidade e
sistema verdes, incluindo as guardas de camadas e teto de 300 linhas), `cargo fmt --all --check`
e `git diff --check` sem erro; `porta/cliente_cpsock.rs` e o adaptador atual não foram alterados.

### `B7.2` — `AccountSecure` e recusa de login no adaptador

- Dividir `adaptador/cliente/cpsock.rs` em módulos irmãos (`cpsock/{mod,quadro,handshake,login,
  pin,eventos,sessao}.rs` ou equivalente) antes de passar de 300 linhas; preservar a fachada
  pública atual.
- Enviar `AccountSecure` (32 B) logo após `CNFAccountLogin` quando houver PIN na credencial; aceitar
  `AccountSecure` header-only 12 B; tratar `AccountSecureFail` 13 B traduzindo o byte de motivo
  para erro tipado (sem imprimir PIN); sem PIN, não inventar tentativa nem laço de adivinhação —
  a seleção subsequente recebe a recusa do servidor e vira erro tipado. Tratar `AlreadyPlaying`
  header-only e `CharacterLoginFail` como recusa de login.
- Reaproveitar `montar_quadro`/ofuscação/checksum de `wyd-protocol` e `prazo.rs`; `key_word` segue
  o contrato atual do cliente (0 nos quadros do cliente, como em `montar_login`/`montar_action`).
- Testes em `tests/cpsock.rs`: servidor real em loopback com `contas_com_pin` (hash de PIN real);
  (1) login + PIN certo → `AccountSecure` aceito; (2) PIN errado → erro com motivo, conexão
  fechada; (3) PIN ausente em conta com PIN → erro tipado; (4) `AlreadyPlaying` → recusa tipada;
  (5) erro/relatório não contém senha nem PIN. Nenhum `sleep`; timeout de leitura explícito.
- Aceite da fatia: os cinco casos passam em loopback e os testes atuais de `login`/`mover` seguem
  verdes.

### `B7.3` — sessão persistente, seleção/entrada e fila de eventos

- Implementar `SessaoCpsock` em `adaptador/cliente/cpsock/sessao.rs`: uma conexão TCP mantida;
  handshake, login/PIN, envio de `CharacterLogin` para o slot pedido, leitura em thread dedicada
  que empurra eventos decodificados para uma fila (`mpsc::Receiver` com timeout) e encerra com
  evento `Fechado` em EOF/erro; escritor protegido por trava para serializar quadros.
- Ler `CNFAccountLogin`, `CNFCharacterLogin`, `CreateMob`, `PKInfo`, `CharacterLoginFail`,
  `AlreadyPlaying`, `AccountSecure`/`AccountSecureFail` e `Action` pelos tipos portados; eventos
  não solicitados (`CreateMob`, `PKInfo`) entram na fila e não são descartados à espera do
  próximo pedido.
- A fila tem capacidade limitada; se o consumidor atrasar, a sessão não pode travar o leitor nem
  perder o evento de fechamento (política explícita e testada).
- Testes em `tests/sessao.rs` (novo) com `atender` e `SessoesDoCanal` em memória (padrão de
  `tests/jogo/suporte.rs`): (1) uma única conexão aceita pelo servidor, sequência
  login/PIN/seleção/entrada e fila entrega `CNFCharacterLogin`, `CreateMob` e `PKInfo`; (2)
  `CharacterLoginFail` vira recusa tipada; (3) fechamento do servidor gera `Fechado` e libera o
  `join` do leitor; (4) timeout de leitura devolve timeout sem corromper a fila.
- Aceite da fatia: sessão completa em uma conexão, ordem de eventos preservada, sem `sleep` e sem
  vazamento de thread ao fechar.

### `B7.4` — `Action`/movimento na sessão, `ClientTick` e eventos de cena

- Sobre a sessão de `B7.3`, expor `enviar_action` reutilizando `montar_action`; `client_tick`
  monotônico da sessão (incrementa a cada ação) e serialização de escritas: duas chamadas
  concorrentes não intercalam bytes de dois quadros.
- Receber eventos de cena/multicast/chat/painel pela fila já existente: `Action`, `MessageChat`,
  `MessagePanel` (e os tipos de cena já portados necessários ao teste) sem tratar como resposta
  síncrona única; o chamador espera o evento correspondente por predicado/tipo com prazo.
- Testes em `tests/sessao.rs` com duas sessões em cena no `atender` em memória: (1) A envia passo
  e recebe `Action` com o `client_tick` avançado na mesma conexão; (2) B recebe o multicast/chat
  de A e A recebe o próprio eco conforme o handler atual; (3) duas escritas simultâneas de A
  (barreira) são serializadas e ambas chegam válidas; (4) `MessagePanel` de recusa chega à fila
  sem derrubar a sessão.
- Aceite da fatia: movimento e eventos funcionam na conexão persistente, `ClientTick` estritamente
  crescente, nenhuma thread órfã; os testes de `mover` de `tests/cpsock.rs` continuam verdes.

### `B7.5` — logout, fechamento limpo e reconexão

- Adicionar `logout`/`fechar` na sessão: enviar `_MSG_CharacterLogout` (`CharacterLogout 0x0215`,
  header-only 12 B) quando em cena, esperar `CNFCharacterLogout` (`0x0116`, header-only) com prazo,
  fechar o socket e juntar a thread leitora; em erro/timeout, fechar mesmo assim e registrar só
  motivo/tipo. Não enviar `0x03ae` (caminho do ESC do cliente 7662) no bot; o servidor aceita
  `0x0215` (`V`: `logout.rs`).
- Em `Drop`, fechar o socket e sinalizar o leitor sem bloquear; nunca deixar thread presa.
- Testes em `tests/sessao.rs`: (1) logout explícito recebe `CNFCharacterLogout` e a conta libera;
  nova sessão da mesma conta em seguida entra (reconexão); (2) enquanto a primeira sessão está
  viva, a segunda da mesma conta é recusada (`AlreadyPlaying` já tratado em `B7.2`); (3) queda
  abrupta do servidor gera `Fechado` e `join` do leitor termina; (4) `logout` repetido é
  idempotente.
- Aceite da fatia: ciclo entrar → agir → sair → entrar de novo passa em loopback, sem `sleep`,
  sem thread pendurada e sem segredo em log/erro.

### `B7.6` — CLI `sessao <slot>`, bootstrap e 29 sessões em loopback

- `bootstrap/configuracao.rs`: adicionar leitura opcional de `WYD_BOTS_PIN` (nome já usado nos
  testes de contas; vazio = ausente); manter `WYD_BOTS_CONTA`/`WYD_BOTS_SENHA` e nunca imprimir
  valores em erro.
- `bootstrap/jogo.rs`: novo comando `sessao <slot>` que executa login/PIN/seleção/entrada, um
  passo `Action` opcional e logout, emitindo relatório com tipo/`session_id`/`slot`/`client_tick`/
  contagem de eventos, sem senha/PIN/payload; manter `login` e `movimento` intactos. `sessao` sem
  `WYD_BOTS_PIN` em conta com PIN deve falhar com erro tipado, não pedir ao usuário em loop.
- Testes em `tests/jogo.rs` (e suporte em `tests/jogo/suporte.rs` com fonte de contas com PIN):
  (1) `sessao` feliz sai 0 e o texto não contém senha nem PIN; (2) PIN errado/ausente sai diferente
  de 0 com motivo tipado e sem segredo; (3) **29 sessões simultâneas** em loopback contra um
  servidor que chama `atender` em laço para 29 conexões: todas fazem login/PIN/seleção/entrada,
  agem e saem com logout; usar barreira/`join` e timeout, sem `sleep`. O limite de listener em
  29 conexões é prova separada de `S-BOT-0`; aqui a prova é a população de clientes.
- Aceite da fatia: CLI e testes passam; 29 sessões completam sem erro e sem segredo em relatório;
  `cargo fmt --all --check` e `cargo test -p wyd-bots` verdes; documentação de módulos/CLI
  atualizada (`modulos.md` se aplicável).

## 3. Critério de aceite da fase `B7`

- `B7.1`–`B7.6` mescladas na ordem, cada uma com seus testes verdes; `cargo test -p wyd-bots`,
  `cargo test -p wyd-server` (para o contrato de loopback) e `cargo fmt --all --check` passam.
- Um bot completa login + PIN + seleção + entrada + passo + eventos + logout na mesma conexão, sem
  `sleep`, com timeout/evento e sem segredo em relatório/log/erro.
- 29 sessões simultâneas em loopback concluem o ciclo; a prova do listener com perfil 29/29 fica
  em `S-BOT-0` e é o que libera a população simultânea real em `B10`.
- Nenhuma família de `S-BOT-1` é cenário nesta fase; `B8`/`B9` consomem a sessão de `B7.3`–`B7.5`
  e só adicionam ações/eventos depois dos contratos donos.
