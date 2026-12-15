# Roteiro manual da captura A1 — cliente 7662 em `127.0.0.1:8281`

> Pergunta: "como o operador executa a captura A1 do cliente 7662, passo a passo, sem alterar o
> cliente de forma irreversível e sem versionar conteúdo dele?"
> Público: operador da captura e QA que assina a segunda leitura
> Dono: equipe do `wyd-client` (procedimento); endpoint e peer são do `wyd-server`; segunda leitura é de `wyd-protocol`/QA
> Base: `planejamento-0.1.0/wyd-server/docs/specs/endpoint-de-captura.md` §2–§7 e §9.2; `lacunas.md` `LCLI-03`/`LCLI-04`/`LCLI-05`; `docs/specs/captura-da-lista-de-servidores.md`; issue #321 (peer de A1)
> Revisado em: 2026-12-04

**Estado:** proposto (2026-12-03) — **roteiro escrito e não executado.** O checklist de decisão,
> direitos e evidência que antecede este roteiro está em
> [`pacote-de-decisao-captura-a1.md`](../specs/pacote-de-decisao-captura-a1.md); sem a autorização
> aplicável, este roteiro não começa. Nenhuma tabela aqui tem
resultado preenchido: o resultado é a ficha da sessão, assinada pelo operador e relida por QA.

**Peer:** o peer de A1 da issue **#321** existe como `wyd-peer-a1`. Ele escuta só em loopback, publica
a porta efêmera no `ready` e responde ao primeiro `HEADER` com outro `HEADER` de 12 bytes — resposta
marcada `H`, que não vira golden antes da segunda leitura (`LPRT-10`). Se o peer não estiver no ar, o
ECAP aceita o cliente, tenta conectar e encerra com `E_PEER`; a captura fica incompleta.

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

Binários: `crates/wyd-server/target/debug/wyd-capture-endpoint.exe`,
`crates/wyd-server/target/debug/wyd-peer-a1.exe` e `wyd-client/tools/target/debug/wyd-captura.exe`.

## 4. Abrir a sessão (backup automático)

```powershell
$raiz = "$env:LOCALAPPDATA\WYD\capture"
$sessao = "a1-7662-2026-12-03"
$ecap = "crates\wyd-server\target\debug\wyd-capture-endpoint.exe"
$cli  = "wyd-client\tools\target\debug\wyd-captura.exe"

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
`<sessão>\originais\` com `sha256.txt`; reescreve a grade para `1 1 127.0.0.1` e o `sn.bin` para o
grupo 1; e grava `cli-state.json` (com `peer`, `peer_pid` e `peer_spawned`).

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

Esperado: `1 0 http://.../serv00.htm` (célula de status preservada) e `1 1 127.0.0.1`; nenhuma outra
célula do grupo 1 preenchida. Se houver canal antigo no grupo 1, a sessão foi adaptada por engano:
rode `restore` (§7) e comece de novo.

## 6. Capturar

1. Abra `wyd-client\files\client\WYD.exe` **elevado** (o cliente pede administrador) e pare na tela de
   seleção de servidor.
2. Selecione o grupo 1 e o canal 1 (`127.0.0.1`) e clique em `Conectar`. O cliente disca
   `127.0.0.1:8281`, onde o ECAP escuta; o ECAP retransmite ao peer da #321 e grava os dois sentidos.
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
