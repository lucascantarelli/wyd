# Roteiro manual do operador — captura A1 e dois clientes reais (cliente 7662)

> Pergunta: "como o operador executa a captura A1 do cliente 7662 e, na etapa seguinte, valida dois
> clientes reais (`127.0.0.1:8281` e `127.0.0.2:8281`) com o servidor real, incluindo troca de canal
> e sussurro, passo a passo, sem alterar o cliente de forma irreversível e sem versionar conteúdo dele?"
> Público: operador da captura e QA que assina a segunda leitura
> Dono: equipe do `wyd-client` (procedimento); endpoint e peer são do `wyd-server`; segunda leitura é de `wyd-protocol`/QA
> Base: `planejamento-0.1.0/wyd-server/docs/specs/endpoint-de-captura.md` §2–§7 e §9.2; `lacunas.md` `LCLI-03`/`LCLI-04`/`LCLI-05`; `docs/specs/captura-da-lista-de-servidores.md`; issue #321 (peer de A1)
> Revisado em: 2026-12-21 (capturas reais de 2026-12-20/21 medidas; A1 completa em `a1-7662-2026-12-21-01`,
> ainda sem segunda leitura independente; `registro-do-cliente.md` §7.3)

**Estado:** proposto (2026-12-03; seção 12 em 2026-12-18) — **preparação de §12.2–§12.3 feita em
2026-12-18, com contas/PIN do `.env` em 2026-12-19; §12.4–§12.7 não executados.** A captura A1 completa
foi executada em 2026-12-21 com o `wyd-server` local como peer (`a1-7662-2026-12-21-01`, operador
`Automacao Dev`, `verify` exit 0; `registro-do-cliente.md` §7.3), parando na tela do PIN; segue sem
segunda leitura independente e sem golden. O checklist de decisão, direitos e evidência que antecede
este roteiro está em [`pacote-de-decisao-captura-a1.md`](../specs/pacote-de-decisao-captura-a1.md);
sem a autorização aplicável, este roteiro não começa. Nenhuma tabela aqui tem resultado preenchido: o
resultado é a ficha da sessão, assinada pelo operador e relida por QA. A seção 12 documenta a próxima
etapa operacional (dois clientes reais com o servidor real, troca de canal e sussurro).

**Peer:** o peer de A1 da issue **#321** existe como `wyd-peer-a1`. Ele escuta só em loopback, publica
a porta efêmera no `ready` e responde ao primeiro `HEADER` com outro `HEADER` de 12 bytes — resposta
marcada `H`, que não vira golden antes da segunda leitura (`LPRT-10`). Se o peer não estiver no ar, o
ECAP aceita o cliente, tenta conectar e encerra com `E_PEER`; a captura fica incompleta. A captura A1
completa de 2026-12-21 usou `--peer` externo apontando para o `wyd-server` local em
`127.0.0.1:18281` (`peer_spawned=false`), porque o cliente só abre o CPSock depois do login
(`registro-do-cliente.md` §7.3).

## 1. Papéis e decisões já fixadas

| Item | Valor | Fonte |
|---|---|---|
| Build-alvo | 7662, `WYD.exe` de 2.347.008 B | `Q-PRT-1`/`LPRT-09`; `registro-do-cliente.md` |
| Porta do canal | **8281 fixa**; a célula do canal tem só o host | `X11`/`H4`; `serverlist.rs` |
| Escuta do ECAP | `127.0.0.1:8281` (`--listen`) | `endpoint-de-captura.md` §2/§9.2 |
| Peer | opção A, `wyd-peer-a1` em loopback, resposta `H` (referência reprovado em 2026-11-23) | §9.1/§9.2; issue #321 |
| Adaptador | `serverlist-7662`, grava com backup e `restore` por `SHA-256` | §6.2/§9.2; `LCLI-04` |
| Bruto | fora do repositório, 30 dias após a segunda leitura | D5/§4.4 |
| Quem assina a segunda leitura | QA designado; **nunca** quem capturou | `LCLI-03`/`LPRT-10` |

## 2. Pré-requisitos

1. Windows com o cliente 7662 em `wyd-client/files/client/` (árvore ignorada pelo git).
2. Rust 1.100.1 (o `rust-toolchain.toml` da raiz) e Node 26 para conferir o `.bin` com o gerador de
   referência do `acervo de referência do jogo`.
3. `wyd-peer-a1` compilado (§3) ao lado do `--ecap` — o `start` o sobe sozinho e lê a porta (não é preciso abrir outra janela).
4. Porta 8281 livre: `netstat -ano | findstr :8281` não pode mostrar `LISTENING`. Fechar qualquer
   processo que a use (o cliente anterior, por exemplo).
5. `%LOCALAPPDATA%\WYD\capture` (ou outro `--capture-root` **fora** do repositório) com espaço; a CLI
   recusa caminho dentro do worktree.
6. Operador designado e ciente de que o nome dele entra na ficha.

## 3. Compilar as duas ferramentas

```powershell
cargo build --manifest-path crates/wyd-server/Cargo.toml --bin wyd-capture-endpoint --bin wyd-peer-a1
cargo build --manifest-path wyd-client/tools/Cargo.toml
```

Binários: `target/debug/wyd-capture-endpoint.exe`,
`target/debug/wyd-peer-a1.exe` e `target/debug/wyd-captura.exe`.

## 4. Abrir a sessão (backup automático)

```powershell
$raiz = "$env:LOCALAPPDATA\WYD\capture"
$sessao = "a1-7662-2026-12-03"
$ecap = "target\debug\wyd-capture-endpoint.exe"
$cli  = "target\debug\wyd-captura.exe"

& $cli start --scenario A1 `
  --client "wyd-client\files\client\WYD.exe" `
  --client-dir "wyd-client\files\client" `
  --adapter serverlist-7662 `
  --listen 127.0.0.1:8281 `
  --capture-root $raiz --session-id $sessao `
  --ecap $ecap --operator "<nome-do-operador>"
```

Sem `--peer`, o `start` sobe o `wyd-peer-a1` (ao lado do `--ecap`; `--peer-bin` ou `WYD_PEER_BIN`
sobrepõem o caminho), lê a porta efêmera do `ready` e a repassa ao ECAP. `--peer 127.0.0.1:<porta>`
continua valendo como override para um peer já em execução — aí nada é iniciado.

O comando faz, nesta ordem: mede `SHA-256`/tamanho do `WYD.exe`; sobe o peer e lê a porta dele;
sobe o ECAP em `127.0.0.1:8281`; grava o backup de `serverlist.bin` e `sn.bin` em
`<sessão>\originais\` com `sha256.txt`; reescreve as células 0, 1 e 2 do grupo 1
(`http://127.0.0.1/serv00.htm`, `127.0.0.1` e `127.0.0.1`) e o `sn.bin` do grupo 1, preservando os
demais grupos e canais; e grava `cli-state.json` (com `peer`, `peer_pid` e `peer_spawned`).

Saída esperada: `{"event":"peer_started","peer":"127.0.0.1:<porta>"}`, `{"event":"adapted",...}`,
`{"event":"ready","listen":"127.0.0.1:8281",...}` e `{"event":"started",...}`. Se `ready` não citar
8281, **pare** e não abra o cliente.

O `start` acompanha o ECAP até ele encerrar e só retorna no fim da sessão: ele faz o mesmo
fechamento do `stop` (restauração de `serverlist.bin`/`sn.bin`, `capture.sha256` e `ficha.md`)
também quando o ECAP fecha sozinho por timeout `sem_cliente` ou por queda. Rode-o em uma janela e
os comandos de `status`/`mark`/`stop` em outra.

## 5. Conferir o que o cliente vai ler

```powershell
node acervo de referência do jogo\tools\client\serverlist.mjs --print wyd-client\files\client\serverlist.bin
```

Esperado: `1 0 http://127.0.0.1/serv00.htm`, `1 1 127.0.0.1` e `1 2 127.0.0.1`; as demais células do
grupo 1 e os outros grupos ficam como no original. Se as células 0, 1 ou 2 não apontarem para
`127.0.0.1`, rode `restore` (§7) e comece de novo.

## 6. Capturar

1. Abra `wyd-client\files\client\WYD.exe` **elevado** (o cliente pede administrador) e pare na tela de
   seleção de servidor.
2. Selecione o grupo 1 e o canal 1 (`127.0.0.1`) e clique em `Conectar`. O cliente disca
   `127.0.0.1:8281`, onde o ECAP escuta; o ECAP retransmite ao peer da #321 e grava os dois sentidos.
   **Medido em 2026-12-19:** com o render target destravado pelo `WYDLauncher.exe` novo, `Conectar`
   abriu a tela de Login (`ID`/`Senha`) do cliente **sem abrir TCP** (`state=listening client=false
   c2s=0 s2c=0`). O cliente não disca antes do envio do login, como já registrado em
   `registro-do-cliente.md` §7.1–§7.2; vale o critério de parada de `pacote-de-decisao-captura-a1.md`
   §6 (não digitar credencial) até cumprir a entrada escolhida (opção A) e a decisão sobre a credencial
   no bruto (`pacote-de-decisao-captura-a1.md` §3.1 e §4.1). A sessão
   `a1-7662-2026-12-19-05` ficou como registro incompleto
   (`complete=false reason=stop c2s=0 s2c=0 client_changed=false`, `verify` exit 3).
3. Grave um vídeo curto da tela e um screenshot com o relógio do sistema visível.
4. Quando a tela mostrar o fim do handshake (seleção de personagem/entrada no mundo), marque:

```powershell
& $cli mark handshake_end --session-dir "$raiz\$sessao"
```

5. Confira o estado vivo e encerre:

```powershell
& $cli status --session-dir "$raiz\$sessao"
& $cli stop   --session-dir "$raiz\$sessao"
```

`stop` espera o `END`, grava `capture.sha256`, a `ficha.md` e **restaura `serverlist.bin`/`sn.bin`
do backup** — o cliente não fica apontando para o loopback se você esquecer o passo seguinte. Se
`complete=false`, a captura é registro, não prova: leia `reason` na ficha antes de repetir.

**Feche o cliente antes do `stop`.** O launcher aplica o ajuste de render target no `WYD.exe` enquanto
o cliente roda e restaura o original ao fechar; se o `stop` (ou um timeout `sem_cliente`) medir o
arquivo com o cliente ainda aberto, a ficha grava `client_changed=true` e a sessão fica inválida
(observado em `a1-7662-2026-12-19-04`). Com vários clientes do launcher, só o último a sair restaura;
backup e travas estão em `guias-de-captura.md` §19.5.

## 7. Conferir a restauração do cliente

O `stop` (e o `abort`, inclusive depois de queda do ECAP) já repõe os originais. A saída traz
`restored=serverlist.bin sha256=<hash>` e `restored=sn.bin sha256=<hash>`, iguais aos de
`originais\sha256.txt`, e a ficha registra `Restauração automática | sim:...`.

Se a saída não mostrar `restored=` (sessão antiga, `stop` interrompido) ou o `stop` falhar, rode o
comando abaixo — ele é idempotente e confere o hash de antes de gravar:

```powershell
& $cli restore --session-dir "$raiz\$sessao"
```

Confira também que o `WYD.exe` não mudou (`client_changed=false` na ficha). Sem a restauração o
cliente fica apontando para o loopback e o próximo uso falha.

## 8. Conferir a captura

```powershell
& $cli verify --session-dir "$raiz\$sessao"
```

Critério de captura completa (`endpoint-de-captura.md` §7): `complete=true`, `c2s>0`, `s2c>0`,
`marks` contendo `capture_start`, `client_connected`, `peer_connected`, `handshake_end` e
`capture_stop`; `capture.sha256` confere com o arquivo; `client_changed=false`.

## 9. Evidência e segunda leitura

Na pasta da sessão, fora do repositório:

| Arquivo | O que é |
|---|---|
| `capture.wydcap` | bruto, dois sentidos, com `END` |
| `capture.sha256` | hash do bruto fechado |
| `ficha.md` | build, peer, operador, caminho do bruto, o que não foi medido |
| `events.jsonl` | eventos do ECAP (`ready`, `marked`, `closed`) |
| `originais/` | `serverlist.bin`, `sn.bin` e `sha256.txt` do backup |
| vídeo/screenshot | tela do cliente no momento do handshake |

Para o repositório e para o golden, só segue o frame **anonimizado** e a ficha resumida, conforme
`como-capturar.md` §6 e D5. QA designado refaz a leitura a partir do bruto e assina; quem capturou não
assina a própria captura. O modelo copiável de `segunda-leitura.md` e o checklist de evidências do QA
estão em [`pacote-de-decisao-captura-a1.md`](../specs/pacote-de-decisao-captura-a1.md) §4.8 e §4.9.

## 10. Falhas comuns

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| `E_BIND: 127.0.0.1:8281` | porta ocupada por cliente/processo anterior | feche o processo, confirme com `netstat`, repita |
| `ECONNREFUSED` no cliente | cliente aberto antes do `ready` | feche o cliente, confirme `ready` e reabra |
| `E_PEER`/`complete=false` com `peer_*` ausente | peer da #321 não está no ar | suba o peer e repita; sem ele A1 não fecha |
| `client_changed=true` | `WYD.exe` mudou durante a sessão (patch/update) | descarte a captura; refaça com a build 7662 |
| `restore` com “backup corrompido” | `originais/` alterado | **não** edite à mão; recupere o original do backup do cliente e registre na ficha |
| `já existe captura em...` | `--session-id` repetido | use sessão nova; o ECAP não sobrescreve |

## 11. O que este roteiro não faz

- Não implementa o peer (#321), não define login/personagem e não fecha `LPRT-03`.
- Não copia a árvore do cliente para o repositório nem para `tests/` (`LCLI-05`).
- Não escolhe QA nem substitui a segunda leitura (`LCLI-03`).

## 12. Próxima etapa — dois clientes reais com o servidor real (`127.0.0.1:8281` e `127.0.0.2:8281`)

> **Estado:** §12.2–§12.3 preparados em 2026-12-18; **§12.4–§12.7 não executados.** As seções 1–11
> cobrem A1 com o peer `wyd-peer-a1`. Esta seção cobre a etapa seguinte: dois `WYD.exe` reais, cada um
> atrás do seu ECAP, falando com dois processos reais do `wyd-server` (canais 1 e 2 do grupo 1), com
> troca de canal (`/srv 2`) e sussurro (`/w`). O objetivo é validar o caminho real antes de
> `E14`–`E16`; não substitui a captura A1 nem a segunda leitura. Em 2026-12-18 os canais reais
> subiram em `127.0.0.1:18281` e `127.0.0.1:18282`; os três `.exe` Windows
> (`wyd-server.exe`, `wyd-capture-endpoint.exe`, `wyd-captura.exe`) foram compilados para
> `target/debug/`; `contas.seed`/`contas.dev` são gerados pelo `wyd-captura contas` a partir do `.env`
> (contas `WYD_SERVER_LOGIN_USER` e `WYD_ADMIN_ACCOUNTS`); §12.4–§12.7 dependem da árvore do
> cliente 7662 e dos cliques do operador.

### 12.1 Topologia e o que cada peça faz

| Peça | Endereço | Papel |
|---|---|---|
| Cliente A | `127.0.0.1:8281` | `WYD.exe` do diretório A; `serverlist.bin` misto gerado pelo adaptador (`--dois-canais`): canal 1 `127.0.0.1`, canal 2 `127.0.0.2` |
| ECAP A | `127.0.0.1:8281` | `--peer 127.0.0.1:18281`; status HTTP em `127.0.0.1:80` |
| Servidor canal 1 | `127.0.0.1:18281` | `WYD_SERVER_CHANNEL=1`, grupo 1, papel `normal`; grava a captura do cliente A |
| Cliente B | `127.0.0.2:8281` | `WYD.exe` do diretório B; `serverlist.bin` misto gerado pelo adaptador (`--dois-canais`): canal 1 `127.0.0.1`, canal 2 `127.0.0.2`; seleciona o canal 2 |
| ECAP B | `127.0.0.2:8281` | `--peer 127.0.0.1:18282`; status HTTP em `127.0.0.2:80` |
| Servidor canal 2 | `127.0.0.1:18282` | `WYD_SERVER_CHANNEL=2`, grupo 1, papel `verde`; grava a captura do cliente B |
| PostgreSQL | `127.0.0.1:${WYD_DB_PORT}` | banco do Compose (`db` + `db-init`), compartilhado pelos dois canais |

- O cliente 7662 disca **8281 fixo** no host da célula do canal; por isso os ECAPs ficam em
  `127.0.0.1:8281` e `127.0.0.2:8281`, e os servidores reais usam portas alternativas
  (`18281`/`18282`).
- O ECAP é transparente: o cliente fala com o `wyd-server` real através dele; o servidor vê a conexão
  do ECAP, não a do cliente.
- Os dois processos do servidor precisam compartilhar o mesmo banco e a mesma
  `WYD_SERVER_CROSSOVER_KEY` (não vazia) para o `/srv` funcionar. O canal 1 emite o token e o canal 2
  o consome; o token vale 120 s e é de uso único.
- **Não suba `server-canal-1`/`server-canal-2` do Compose nesta etapa.** O override de dev publica
  `127.0.0.1:80`, `127.0.0.1:8281` e `127.0.0.2:8281`, que conflitam com os ECAPs. Use o Compose só
  para `db` e `db-init` e rode os dois `wyd-server.exe` fora dele.

### 12.2 Pré-requisitos

1. Dois diretórios de cliente 7662 **fora do repositório** (cópias da árvore de
   `wyd-client/files/client/`), por exemplo `C:\WYD\cliente-a` e `C:\WYD\cliente-b`. Cada um tem seu
   `WYD.exe`, `serverlist.bin` e `sn.bin`; o adaptador grava no diretório indicado por `--client-dir`.
   Use diretórios distintos por cliente: a CLI recusa o mesmo `--client-dir` em outra sessão aberta e
   recusa um `serverlist.bin` já apontando para loopback (restaure o backup antes de repetir a sessão).
2. Duas contas ativas em `game.account`, cada uma com pelo menos um personagem em `game.character`.
   O seed de dev cria a conta `WYD_SERVER_LOGIN_USER` (exemplo `teste01`), com senha
   `WYD_SERVER_LOGIN_PASSWORD` e PIN `WYD_SERVER_LOGIN_PIN` hasheados pelo `db-init`, e os
   personagens `Aprendiz`, `Cavaleiro`, `Feiticeira`, `Caçadora`. **Decisão desta execução
   (2026-12-18):** conta A = login de `WYD_SERVER_LOGIN_USER` / `Aprendiz`; conta B = primeira conta
   de `WYD_ADMIN_ACCOUNTS` (atual `admin1`) / `Guardião`. A base atual tem `admin1`..`admin5` e não
   tem `staff1` (`staff1`..`staff5` é só o exemplo padrão de `WYD_ADMIN_ACCOUNTS` em `.env.example`);
   por isso a conta B usa `admin1`. O login `admin1` tem `[GM] Artur` (slot 0, com espaço no nome) e
   `Guardião` (slot 1); use `Guardião`, um nome **sem espaço** (o `/w` lê o alvo como um único
   token). Os PINs vêm do `.env`: `WYD_SERVER_LOGIN_PIN` para a conta A e `WYD_ADMIN_ACCOUNTS_PIN`
   para a conta B; o seed grava o hash em `game.account.pin_hash` e o CPSock usa o terceiro campo
   `pin_hash` de `contas.seed`/`contas.dev` (2026-12-20). Não registre PIN, senha nem hash em ficha,
   log ou captura. Confira no banco:
   ```powershell
   docker compose exec db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -c "SELECT a.login, a.status, c.name, c.slot FROM game.account a LEFT JOIN game.character c ON c.account_id = a.id ORDER BY a.login, c.slot;"'
   ```
   Use duas contas diferentes; a mesma conta não pode ter duas sessões vivas (`AlreadyLive`).
3. Arquivos de contas do CPSock, fora do repositório, em `%LOCALAPPDATA%\WYD\operacao\`:
   `contas.seed` (declaração) e `contas.dev` (destino do CPSock), uma linha
   `login:senha_hash:pin_hash` (ambos Argon2id; o terceiro campo é opcional para arquivo legado de
   duas colunas) por conta. Gere os dois com o `wyd-captura contas`, que lê o `.env`
   (`WYD_SERVER_LOGIN_USER`, `WYD_SERVER_LOGIN_PASSWORD`, `WYD_ADMIN_ACCOUNTS` e
   `WYD_ADMIN_ACCOUNTS_PASSWORD`) e valida os PINs (`WYD_SERVER_LOGIN_PIN` e
   `WYD_ADMIN_ACCOUNTS_PIN`); senha e PIN nunca entram no arquivo em claro:
   ```powershell
   New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\WYD\operacao" | Out-Null
   cargo run -q -p wyd-captura -- contas --env .\.env --out-dir "$env:LOCALAPPDATA\WYD\operacao"
   cargo run -q -p wyd-captura -- contas --env .\.env --out-dir "$env:LOCALAPPDATA\WYD\operacao" --check
   ```
   O comando escreve **todas** as contas de `WYD_SERVER_LOGIN_USER` e `WYD_ADMIN_ACCOUNTS` nos dois
   arquivos; `--check` confere cada senha e cada PIN contra os hashes gerados sem imprimir segredo. O
   `bootstrap/contas` cria o destino `WYD_SERVER_ACCOUNTS` a partir de `WYD_SERVER_ACCOUNTS_SEED`
   quando o destino ainda não existe; se existir, preserva. Por isso, sempre que o `.env` mudar,
   rode o gerador de novo (ele regrava `contas.seed` e `contas.dev`) antes de subir os canais.
4. Banco migrado e com seeds: `docker compose up -d db` e `docker compose run --rm db-init` (ou o
   `db-init` já executado). O `db-init` lê do `.env` `WYD_SERVER_LOGIN_USER`,
   `WYD_SERVER_LOGIN_PASSWORD`, `WYD_SERVER_LOGIN_PIN` e `WYD_ADMIN_*`; os seeds não guardam senha,
   PIN nem hash de credencial. O `WYD_DB_URL_GAME` dos dois processos aponta para o Postgres
   publicado em `127.0.0.1:${WYD_DB_PORT}` com o papel `wyd_game` e a senha de `POSTGRES_PASSWORD`.
   Confira que `server-canal-1` e `server-canal-2` do Compose **não** estão de pé (`docker compose ps`).
5. Binários compilados na raiz do workspace (o alvo é `target/debug/`, não `crates/*/target`):
   ```powershell
   cargo build --manifest-path crates/wyd-server/Cargo.toml --bin wyd-server --bin wyd-capture-endpoint
   cargo build --manifest-path wyd-client/tools/Cargo.toml
   ```
   Esperados: `target\debug\wyd-server.exe`, `target\debug\wyd-capture-endpoint.exe` e
   `target\debug\wyd-captura.exe`.
6. Portas livres: `8281` TCP/UDP e porta `80` em `127.0.0.1` e `127.0.0.2` (ECAPs), e
   `18281`/`18282`/`17101`/`17102`/`19898`/`19899`/`17200`/`17201` para os servidores. Em
   PowerShell, a saída abaixo deve ser vazia antes de subir os processos:
   ```powershell
   netstat -ano | Select-String -Pattern ':(80|8281|17101|17102|18281|18282|19898|19899|17200|17201)\s'
   ```
   Se aparecer alguma linha, pare o processo ou o container correspondente (`docker compose stop
   server-canal-1 server-canal-2`) antes de continuar.
7. Operador designado; o nome entra nas duas fichas. QA designado para a segunda leitura. Grave o
   sufixo de data/hora das sessões e os nomes de conta/personagem usados para repetir nas
   conferências. Nesta execução: sufixo `2026-12-18-01` (sessões `dois-clientes-a-2026-12-18-01` e
   `dois-clientes-b-2026-12-18-01`); operador `<nome-do-operador>` (preencher na ficha; o planejamento
   não nomeia operador); QA **Lucas Cantarelli** (dono do produto, que não é o operador). Nomes
   medidos para as conferências: `teste01`/`Aprendiz` e `admin1`/`Guardião`.

### 12.3 Subir os dois canais reais (fora do Compose)

Em duas janelas PowerShell, com o mesmo `WYD_SERVER_CROSSOVER_KEY`, o mesmo
`WYD_SERVER_ACCOUNTS`, o mesmo `WYD_SERVER_ACCOUNTS_SEED` e o mesmo `WYD_DB_URL_GAME`:

```powershell
$env:WYD_SERVER_GROUP_ID = "1"
$env:WYD_SERVER_CROSSOVER_KEY = "<chave-unica-dos-dois-canais>"
$env:WYD_SERVER_ACCOUNTS = "$env:LOCALAPPDATA\WYD\operacao\contas.dev"
$env:WYD_SERVER_ACCOUNTS_SEED = "$env:LOCALAPPDATA\WYD\operacao\contas.seed"
$env:WYD_SERVER_FEATURES = "login,game,metrics,-delivery,-control"
$env:WYD_SERVER_CONTROL_TOKEN = "<token-de-controle>"
$env:WYD_DB_URL_GAME = "postgres://wyd_game:<POSTGRES_PASSWORD>@127.0.0.1:<WYD_DB_PORT>/<POSTGRES_DB>"
```

Janela do canal 1:

```powershell
$env:WYD_SERVER_CHANNEL = "1"
$env:WYD_SERVER_CPSOCK_BIND = "127.0.0.1:18281"
$env:WYD_SERVER_HEALTH_BIND = "127.0.0.1:17101"
$env:WYD_SERVER_METRICS_BIND = "127.0.0.1:19898"
$env:WYD_SERVER_GAME_BIND = "127.0.0.1:17200"
& "target\debug\wyd-server.exe"
```

Janela do canal 2:

```powershell
$env:WYD_SERVER_CHANNEL = "2"
$env:WYD_SERVER_CPSOCK_BIND = "127.0.0.1:18282"
$env:WYD_SERVER_HEALTH_BIND = "127.0.0.1:17102"
$env:WYD_SERVER_METRICS_BIND = "127.0.0.1:19899"
$env:WYD_SERVER_GAME_BIND = "127.0.0.1:17201"
& "target\debug\wyd-server.exe"
```

Esperado em cada janela: `event=start ... channel=1 ... login=127.0.0.1:18281` e
`event=start ... channel=2 ... login=127.0.0.1:18282`. O papel de cada canal vem do seed
(`normal` no 1, `verde` no 2); `WYD_SERVER_CHANNEL_ROLE` só é necessário para sobrescrever. O
`-control` desliga o controle administrativo nesta etapa: com a `FATIA-002`, a feature `control`
exige `WYD_SERVER_CONTROL_TLS_CERT`/`WYD_SERVER_CONTROL_TLS_KEY`/`WYD_SERVER_CONTROL_TLS_CA` e sobe
mTLS em `127.0.0.1:7111`/`7112`; §12.4–§12.7 não usam o controle.

Confira prontidão e portas em outra janela antes de abrir as sessões de captura:

```powershell
curl.exe -sS -i http://127.0.0.1:17101/ready
curl.exe -sS -i http://127.0.0.1:17102/ready
netstat -ano | Select-String -Pattern ':(8281|17101|17102|18281|18282)\s'
```

Esperado: `200` e `{"pronto":true}` nos dois `/ready`; `18281`/`18282`/`17101`/`17102` escutando
em `127.0.0.1`. Se um dos canais não estiver pronto, pare aqui e corrija o bootstrap/DSN antes de
abrir o ECAP.

### 12.4 Abrir as duas sessões de captura

Use o sufixo escolhido **`2026-12-18-01`** (substitua `<data-hora>` por ele) e use **o mesmo valor**
nas janelas A, B e de controle: sessões `dois-clientes-a-2026-12-18-01` e
`dois-clientes-b-2026-12-18-01`. Cada tentativa precisa de sufixo novo: o ECAP não sobrescreve
captura existente.

Em cada janela de `start`, defina o ambiente comum antes de invocar a CLI:

```powershell
$raiz = "$env:LOCALAPPDATA\WYD\capture"
$ecap = "target\debug\wyd-capture-endpoint.exe"
$cli  = "target\debug\wyd-captura.exe"
$sessaoA = "dois-clientes-a-<data-hora>"
$sessaoB = "dois-clientes-b-<data-hora>"
# Padrões da spec (30 s sem cliente, 120 s de sessão, 20 s ocioso) são curtos para UAC/login manuais.
$env:WYD_CAPTURE_SEM_CLIENTE_SECS = "300"
$env:WYD_CAPTURE_MAX_SESSAO_SECS = "3600"
$env:WYD_CAPTURE_OCIOSO_SECS = "300"
```

Janela A (cliente A, canal 1):

```powershell
& $cli start --scenario F-chat `
  --client "C:\WYD\cliente-a\WYD.exe" `
  --client-dir "C:\WYD\cliente-a" `
  --adapter serverlist-7662 --dois-canais `
  --listen 127.0.0.1:8281 `
  --peer 127.0.0.1:18281 `
  --capture-root $raiz --session-id $sessaoA `
  --ecap $ecap --operator "<nome-do-operador>"
```

Janela B (cliente B, canal 2):

```powershell
& $cli start --scenario F-chat `
  --client "C:\WYD\cliente-b\WYD.exe" `
  --client-dir "C:\WYD\cliente-b" `
  --adapter serverlist-7662 --dois-canais `
  --listen 127.0.0.2:8281 `
  --peer 127.0.0.1:18282 `
  --capture-root $raiz --session-id $sessaoB `
  --ecap $ecap --operator "<nome-do-operador>"
```

Com `--peer`, o `start` **não** sobe o `wyd-peer-a1`; o ECAP retransmite ao servidor real. Espere
`adapted` com os hashes do `serverlist.bin`/`sn.bin` gravados, `ready` citando `127.0.0.1:8281` na
janela A e `127.0.0.2:8281` na janela B, e `started`. O `start` fica em primeiro plano até o fim da
sessão; rode `status`/`mark`/`stop` em outra janela. Os overrides `WYD_CAPTURE_*` precisam estar na
mesma janela do `start` porque valem para o processo ECAP filho.

O `--dois-canais` grava no `serverlist.bin` de cada cliente o status no próprio IP de escuta
(`http://127.0.0.1/serv00.htm` no cliente A e `http://127.0.0.2/serv00.htm` no cliente B) e os canais
1 e 2 em `127.0.0.1` e `127.0.0.2`, preservando os demais grupos e os canais 3..10. O cliente A
seleciona o canal 1 e o cliente B seleciona o canal 2; o `restore` do `start` repõe o original do
backup. Não há passo manual de geração ou substituição do `serverlist.bin`. Cada janela usa um
`--client-dir` próprio; a CLI recusa o mesmo diretório em duas sessões abertas ou um diretório já
adaptado, para o backup não gravar `serverlist.bin` apontando para loopback.

Na janela de controle, defina as mesmas variáveis e confira as duas sessões antes de abrir os clientes:

```powershell
$raiz = "$env:LOCALAPPDATA\WYD\capture"
$cli  = "target\debug\wyd-captura.exe"
$sessaoA = "dois-clientes-a-<data-hora>"
$sessaoB = "dois-clientes-b-<data-hora>"
& $cli status --session-dir "$raiz\$sessaoA"
& $cli status --session-dir "$raiz\$sessaoB"
curl.exe -sS -i http://127.0.0.1/serv00.htm
curl.exe -sS -i http://127.0.0.2/serv00.htm
Get-NetUDPEndpoint -LocalPort 8281 | Select-Object LocalAddress,LocalPort
Get-NetTCPConnection -State Listen |
  Where-Object { $_.LocalPort -in 8281,17101,17102,18281,18282 } |
  Sort-Object LocalAddress,LocalPort | Format-Table -AutoSize
```

Esperado antes dos clientes: `state=listening` nas duas sessões; `200` e corpo `0\n0\n` nos dois
`serv00.htm`; endpoints UDP `127.0.0.1:8281` e `127.0.0.2:8281`; TCP `8281` nos dois IPs de loopback
e `17101`, `17102`, `18281`, `18282` em `127.0.0.1`. Se `serv00.htm` não responder ou `8281` não
estiver nos dois IPs, pare e leia a falha na janela do `start`.

Com a ferramenta de referência do §5 no checkout local, confira também o `serverlist.bin` misto dos
dois clientes:

```powershell
node "acervo de referência do jogo\tools\client\serverlist.mjs" --print "C:\WYD\cliente-a\serverlist.bin"
node "acervo de referência do jogo\tools\client\serverlist.mjs" --print "C:\WYD\cliente-b\serverlist.bin"
```

Esperado no cliente A: `1 0 http://127.0.0.1/serv00.htm`, `1 1 127.0.0.1` e `1 2 127.0.0.2`; no
cliente B: `1 0 http://127.0.0.2/serv00.htm`, `1 1 127.0.0.1` e `1 2 127.0.0.2`; as demais células
iguais às do original. O `adapted` da CLI já publica os hashes do arquivo gerado.

### 12.5 Roteiro de validação

Na janela de controle, use as mesmas variáveis `$raiz`, `$cli`, `$sessaoA` e `$sessaoB` do §12.4.
O contrato de marcas do ECAP admite `handshake_end` e `phase_note` (`endpoint-de-captura.md` §3.2);
`handshake_end` é a única marca obrigatória para a captura fechar. Não invente nomes de marca: troca
de canal, sussurro e telas ficam em log, screenshot, vídeo e na ficha preenchida pelo operador.

**PIN no login.** O cliente 7662 pede a senha numérica depois da senha (ordem
`canal → senha → PIN → tela de personagem`, `guias-de-captura.md` §5 e §8). Informe
`WYD_SERVER_LOGIN_PIN` para a conta A (`WYD_SERVER_LOGIN_USER`) e `WYD_ADMIN_ACCOUNTS_PIN` para a
conta B; não registre o PIN na ficha, em log nem em captura. **Validação no CPSock (2026-12-20):**
`AccountLogin` (`crates/wyd-protocol/src/payload/autenticacao.rs`) continua carregando só conta e
senha; depois do `CNFAccountLogin`, o CPSock exige `AccountSecure` (`0x0FDE`) quando a conta tem PIN
no terceiro campo de `contas.dev`. `cpsock/pin.rs` valida o PIN (4 a 6 dígitos; Argon2id; 5 falhas
→ 600 s em memória; PIN certo zera; primeiro `0x0FDE` cadastra em memória), responde `AccountSecure`
header-only (12 B, ID 1) no aceite ou `AccountSecureFail` (13 B, motivo 1 B) e fecha na recusa;
`CharacterLogin`/`CreateCharacter`/`DeleteCharacter` antes do PIN são recusados e conta sem PIN
segue para a seleção. O seed do banco continua gravando `game.account.pin_hash`, mas o CPSock desta
etapa lê `contas.dev`; `WYD_SERVER_LOGIN_PIN`/`WYD_ADMIN_ACCOUNTS_PIN` alimentam os dois caminhos.
Prova: `cpsock/testes_pin.rs`, `contas/testes.rs`, `validar_pin.rs` e `dominio/pin.rs`; mudança de
escopo aprovada em `planejamento-0.1.0/wyd/senha-numerica.md` §6.

1. **Cliente A no canal 1.** Abra `C:\WYD\cliente-a\WYD.exe` elevado, selecione grupo 1 / canal 1
   (`127.0.0.1`), conecte, faça login com a conta A (login de `WYD_SERVER_LOGIN_USER`; exemplo:
   `teste01`/`Aprendiz`), informe `WYD_SERVER_LOGIN_PIN` quando o cliente pedir, selecione o
   personagem e entre no mundo. Quando o handshake terminar, marque e confira o estado vivo:
   ```powershell
   & $cli mark handshake_end --session-dir "$raiz\$sessaoA"
   & $cli status --session-dir "$raiz\$sessaoA"
   ```
   Esperado em `status`: `state=proxying`, `client=true`, `c2s>0`, `s2c>0` e `marks` contendo
   `handshake_end`. Grave screenshot/vídeo com o relógio do sistema visível.
2. **Cliente B no canal 2.** Repita o passo no `C:\WYD\cliente-b\WYD.exe` elevado, selecionando
   grupo 1 / canal 2 (`127.0.0.2`) e a conta B (primeira de `WYD_ADMIN_ACCOUNTS`; atual
   `admin1`/`Guardião`); faça login com a senha de `WYD_ADMIN_ACCOUNTS_PASSWORD`, informe
   `WYD_ADMIN_ACCOUNTS_PIN` quando o cliente pedir e escolha um personagem distinto:
   ```powershell
   & $cli mark handshake_end --session-dir "$raiz\$sessaoB"
   & $cli status --session-dir "$raiz\$sessaoB"
   ```
   Grave screenshot/vídeo com relógio.
3. **Confira login e sessões vivas.** Nas janelas dos servidores, procure
   `result=aceito account=<conta A>` no canal 1, `result=aceito account=<conta B>` no canal 2 e
   `result=em_cena ...` nos dois. Confira no banco que as duas sessões estão vivas, uma em cada canal:
   ```powershell
   docker compose exec db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -c "SELECT a.login, s.group_id, s.channel, s.released_at, s.released_reason FROM game.session s JOIN game.account a ON a.id = s.account_id WHERE s.released_at IS NULL ORDER BY a.login;"'
   ```
   Esperado: duas linhas com `released_at` nulo; a conta A no canal 1 e a conta B no canal 2.
4. **Troca de canal.** No chat do cliente A, digite `/srv 2` e envie. O canal 1 deve registrar
   `result=troca_emitida ... de=1 para=2` e fechar a origem; o cliente A reconecta em
   `127.0.0.2:8281` (ECAP B); o canal 2 registra `result=token_aceito account=<conta A>` e
   `result=em_cena ...`; o cliente A volta à seleção do mesmo personagem (mesmo nome/slot). Selecione
   o mesmo personagem, entre no mundo e grave screenshot/vídeo com relógio. Confira:
   ```powershell
   docker compose exec db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -c "SELECT a.login, s.group_id, s.channel, s.released_at FROM game.session s JOIN game.account a ON a.id = s.account_id WHERE s.released_at IS NULL ORDER BY a.login;"'
   docker compose exec db sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -c "SELECT group_id, channel, expires_at, consumed_at FROM game.channel_handoff ORDER BY consumed_at DESC LIMIT 5;"'
   ```
   Esperado: as duas sessões vivas no canal 2 (A e B) e uma linha nova em `game.channel_handoff`
   com `group_id=1`, `channel=2` e `consumed_at` preenchido. O token vale 120 s e é de uso único; o
   consumo durável está na tabela e o replay é coberto pelos testes.
5. **Visibilidade e movimento (com A e B no canal 2).** Confirme os dois personagens no mesmo mapa e a até 16 tiles em x e y (janela Chebyshev de raio 16). Confira: B vê A aparecer (`CreateMob` no bruto S2C de B e personagem na tela); A anda um tile e B recebe `Action` com a nova posição; A sai da janela (mais de 16 tiles em x ou y) e B recebe `RemoveMob`; A volta e B recebe `CreateMob` (e `Action` na vista); A fecha o cliente ou volta à seleção e B recebe `RemoveMob`. Repita com os papéis invertidos. O bruto deve mostrar a ordem `CreateMob` -> `Action` -> `RemoveMob`; o log registra `result=visibilidade ... acoes=... remocoes=... criacoes=...` e uma falha de entrega em cliente saudável aparece como `result=visibilidade_entrega_falhou` (não deve ocorrer).
6. **Sussurro nos dois sentidos.** Com os dois clientes no canal 2, no chat do cliente A digite
   `/w Guardião <mensagem>` (ou `/sussurro Guardião <mensagem>`) e envie; depois, no cliente B, digite
   `/w Aprendiz <mensagem>`. O alvo é um único token, sem espaço; não use nomes como `[GM] Artur`.
   Esperado: cada mensagem aparece só no cliente par, não no chat geral, e cada sentido gera no log
   do canal 2 uma linha `result=chat ... destinatarios=1` (o log não contém o texto do chat). Grave
   screenshot/vídeo com relógio dos dois lados.
7. **Confira o estado antes de encerrar.**
   ```powershell
   & $cli status --session-dir "$raiz\$sessaoA"
   & $cli status --session-dir "$raiz\$sessaoB"
   ```
   Esperado nas duas: `state=proxying`, `client=true`, `c2s>0`, `s2c>0` e `marks` contendo
   `handshake_end`.

### 12.6 Encerrar, verificar e restaurar

Na janela de controle, encerre cada sessão; `stop` espera o `END`, grava `capture.sha256` e
`ficha.md`, e repõe `serverlist.bin`/`sn.bin` automaticamente:

```powershell
& $cli stop --session-dir "$raiz\$sessaoA"
& $cli stop --session-dir "$raiz\$sessaoB"
```

Esperado na saída de cada `stop`: linhas `restored=serverlist.bin sha256=...` e
`restored=sn.bin sha256=...`, e `capture=... complete=true ... client_changed=false`. Aguarde as duas
janelas de `start` terminarem antes de conferir os arquivos. Se `complete=false`, a captura é
registro, não prova; leia `reason` na ficha e não a apresente como aceita.

Confira o bruto de cada sessão (o comando devolve saída 3 se a captura estiver incompleta):

```powershell
& $cli verify --session-dir "$raiz\$sessaoA"
"verify A exit=$LASTEXITCODE"
& $cli verify --session-dir "$raiz\$sessaoB"
"verify B exit=$LASTEXITCODE"
```

Esperado: `verify ... exit=0` nas duas e, na linha de cada uma, `complete=true`, `c2s>0`, `s2c>0` e
`marks` contendo `capture_start`, `client_connected`, `peer_connected`, `handshake_end` antes de
`capture_stop`. Confira a ficha e os hashes restaurados dos dois clientes:

```powershell
Select-String -Path "$raiz\$sessaoA\ficha.md" -Pattern 'client_changed|Restauração automática|Completa|Marcas'
Select-String -Path "$raiz\$sessaoB\ficha.md" -Pattern 'client_changed|Restauração automática|Completa|Marcas'
Get-Content "$raiz\$sessaoA\originais\sha256.txt"
Get-Content "$raiz\$sessaoB\originais\sha256.txt"
Get-FileHash "C:\WYD\cliente-a\serverlist.bin","C:\WYD\cliente-a\sn.bin" -Algorithm SHA256
Get-FileHash "C:\WYD\cliente-b\serverlist.bin","C:\WYD\cliente-b\sn.bin" -Algorithm SHA256
```

Esperado: `client_changed | false`, `Restauração automática | sim: ...` e `Completa | true` nas duas
fichas; os hashes de `Get-FileHash` iguais aos de `originais\sha256.txt` (compare sem diferenciar
maiúsculas/minúsculas). `capture.sha256` fecha o bruto: `verify` confere o arquivo e o hash pode ser
reconferido com `Get-FileHash "$raiz\$sessaoA\capture.wydcap" -Algorithm SHA256`.

Se a saída do `stop` não mostrar `restored=` ou a restauração falhar, rode o fallback idempotente:

```powershell
& $cli restore --session-dir "$raiz\$sessaoA"
& $cli restore --session-dir "$raiz\$sessaoB"
```

Nenhum bruto, backup, `WYD.exe` ou arquivo do cliente pode ficar dentro do repositório: o
`--capture-root` é fora do worktree e os diretórios de cliente são `C:\WYD\cliente-a` e
`C:\WYD\cliente-b`. Ao terminar, feche os dois servidores reais com `Ctrl+C` nas janelas; o `db` do
Compose pode ficar de pé ou ser parado com `docker compose stop db`.

### 12.7 Critérios de aceite

- **Pré-voo:** os dois canais reais respondem `200 {"pronto":true}` em `/ready`; os dois ECAPs escutam
  TCP/UDP em `127.0.0.1:8281` e `127.0.0.2:8281`, publicam `serv00.htm` 200 `0\n0\n` nos dois IPs e
  usam diretórios de cliente e backups distintos, sem edição manual de `serverlist.bin`.
- **Dois clientes no mundo:** contas e personagens distintos entram um pelo canal 1 e outro pelo
  canal 2; os dois servidores registram `result=aceito` e `result=em_cena`; `game.session` mostra as
  duas sessões vivas com `released_at` nulo.
- **Troca de canal:** `/srv 2` no cliente A gera `troca_emitida de=1 para=2`; o cliente reconecta em
  `127.0.0.2:8281`; o canal 2 registra `token_aceito account=<conta A>` e `em_cena`; o mesmo
  personagem (nome/slot) entra no mundo; `game.session` da conta A fica no canal 2 e há uma linha
  nova em `game.channel_handoff` (grupo 1, canal 2); o token é de uso único e expira em 120 s.
- **Sussurro:** `/w` (ou `/sussurro`) entrega a mensagem só ao par no canal 2, nos dois sentidos; cada
  envio gera `result=chat ... destinatarios=1` no log do canal 2, sem o texto no log.
- **Captura técnica:** cada sessão tem `verify` com saída 0, `complete=true`, `c2s>0`, `s2c>0`,
  `handshake_end` antes de `capture_stop`, `client_changed=false`, `capture.sha256` válido e
  `ficha.md` gerada; o `serverlist.bin` misto foi gerado pelo adaptador com `--dois-canais`.
- **Restauração:** `stop`/`restore` repõe `serverlist.bin` e `sn.bin` nos dois diretórios de cliente
  e os hashes finais batem com `originais\sha256.txt`; nenhum cliente fica apontando para loopback.
- **Evidência:** vídeo/screenshot com relógio visível nos momentos de login, troca e sussurro; nome do
  operador nas duas fichas; a segunda leitura é de QA designado, que não capturou, e só depois pode
  gerar golden. Captura completa não é captura aceita.

### 12.8 Falhas comuns

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| `E_BIND: 127.0.0.1:8281` ou `127.0.0.2:8281` | `server-canal-1`/`server-canal-2` do Compose ou cliente anterior ainda ocupam a porta | pare os containers do servidor no Compose; feche o cliente; confirme com `netstat`/`Get-NetTCPConnection` |
| `E_BIND: 127.0.0.1:80` ou `127.0.0.2:80` | health do Compose publicado na porta 80 ou falta permissão para a porta 80 | pare os containers do servidor no Compose ou use `WYD_SERVER_STATUS_PORT` diferente; se não houver conflito, rode a CLI elevada; o ECAP precisa da porta 80 em `127.0.0.1` e `127.0.0.2` |
| `timeout` `sem_cliente`, `ocioso` ou sessão encerrada antes do `stop` | limites padrão (30/120/20 s) curtos para UAC, login e clique manuais | suba o `start` com `WYD_CAPTURE_SEM_CLIENTE_SECS`, `WYD_CAPTURE_MAX_SESSAO_SECS` e `WYD_CAPTURE_OCIOSO_SECS` maiores (§12.4) e use sessão nova |
| `serv00.htm` não responde ou `Inexistente` no cliente | ECAP não está no ar/porta 80 ocupada, ou `--listen` não é 8281 | confira a janela do `start`, `E_BIND`, `curl.exe http://127.0.0.1/serv00.htm` e o `--listen` de cada sessão |
| `/srv 2` responde “troca de canal desativada” | `WYD_SERVER_CROSSOVER_KEY` ausente/vazia em um dos canais | suba os dois canais com a mesma chave não vazia |
| `/srv 2` responde “destino invalido” ou o cliente volta ao canal 1 | `serverlist.bin` do cliente A não foi gerado com `--dois-canais` (canal 2 ainda em `127.0.0.1`) | confira o `adapted` e o arquivo; reinicie o `start` com `--dois-canais` (o adaptador grava canal 1 `127.0.0.1` e canal 2 `127.0.0.2`) |
| `result=troca_recusada motivo=canal_divergente` no canal 1 | o cliente A reconectou no ECAP A (canal 1) em vez do ECAP B (canal 2) | confira `1 2 127.0.0.2` no `serverlist.bin` do cliente A |
| segundo login recusado com `AlreadyLive` | as duas contas são a mesma | use duas contas distintas em `game.account` |
| `contas_existentes` mas o segundo login falha | arquivo `WYD_SERVER_ACCOUNTS` existente só tem uma conta; o bootstrap preserva arquivo existente | remova o arquivo de destino e reinicie os dois canais para o bootstrap recriá-lo a partir de `WYD_SERVER_ACCOUNTS_SEED` |
| `contas_seed_ilegivel` ou `contas_seed_vazio` | `WYD_SERVER_ACCOUNTS_SEED` ausente, vazio ou com linha inválida | confira o caminho e as linhas `login:senha_hash[:pin_hash]` do arquivo de declaração |
| sussurro não chega | alvo com nome errado ou cliente B ainda no canal 1 | confira o nome do personagem de B e o canal 2 nos dois clientes; use `/w <nome> <mensagem>` |
| `E_CLI`: `client-dir já adaptado` ou `--client-dir compartilhado entre duas sessões` | sessão anterior não restaurou `serverlist.bin`, ou o mesmo `--client-dir` está registrado em outra sessão aberta | restaure o backup da sessão anterior (`wyd-captura restore --capture-root ... --session-id ...`) ou use um diretório de cliente distinto; o backup não grava loopback |
| `verify` retorna saída 3 ou `complete=false` | faltou `handshake_end`, um dos sentidos ficou vazio, o ECAP encerrou por timeout/erro ou o hash do cliente mudou | não use como prova; leia `reason` na ficha, restaure o cliente e repita com sessão nova |
| `restore` com “backup corrompido” | `originais/` alterado | não edite à mão; recupere o original e registre na ficha |

### 12.9 O que esta etapa não faz

- Não substitui a captura A1 nem a segunda leitura; o peer `wyd-peer-a1` não entra aqui.
- Não valida party (não implementada em produção), guilda, comércio ou quest (`E14`–`E16` seguem
  dependentes de handler/captura).
- Não executa os clientes nem os servidores reais; a execução fica com o operador e não foi executada
  nesta preparação.
- Não cria script em `wyd-ops` nem altera CI; os comandos são executados manualmente pelo operador.
