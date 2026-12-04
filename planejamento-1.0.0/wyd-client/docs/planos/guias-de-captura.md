# Guias de captura — os 16 cenários, passo a passo

> Pergunta: "como o operador executa cada captura do cliente 7662, comando por comando, e o que ele deve ver na tela e no terminal para aceitar o resultado?"
> Público: operador da captura, QA da segunda leitura e `wyd-protocol`
> Dono: equipe do `wyd-client` (guias); a matriz e a ordem são de [`programa-de-captura.md`](programa-de-captura.md); o procedimento de A1 é de [`roteiro-manual-de-captura-a1.md`](roteiro-manual-de-captura-a1.md); os princípios são de [`como-capturar.md`](../../../../wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md)
> Base: ensaio a seco executado em 2026-12-04 nesta máquina; `endpoint-de-captura.md`; `lacunas.md` `LCLI-03`
> Revisado em: 2026-12-04

**Estado:** proposto (2026-12-04) — guias escritos e o caminho automático **provado em ensaio**; nenhuma
captura do cliente real foi executada. O ensaio usou cliente sintético e está registrado em §19 com a
saída real.

## 1. Como ler cada guia

Cada cenário tem cinco blocos, sempre na mesma ordem:

1. **Pré-requisito** — o que precisa existir antes de começar.
2. **Passos automáticos** — comandos que a CLI executa; o operador só confere a saída.
3. **Passos do operador** — o que só quem tem o cliente na mão faz, em checklist.
4. **Saída esperada** — o que aparece no terminal e nos arquivos, no formato que a CLI imprime.
5. **Aceite** — o que precisa ser verdade para a captura contar como prova.

Regra que vale para todos: **quem captura não assina** a segunda leitura (`D6`), e `verify` com
`complete=false` (exit 3) significa registro, não prova. O `stop` já restaura `serverlist.bin`/`sn.bin`;
`restore` é o comando idempotente de conferência.

## 2. Preparo comum

```powershell
$raiz = "$env:LOCALAPPDATA\WYD\capture"          # fora do worktree
$cli  = "wyd-client\tools\target\debug\wyd-captura.exe"
$ecap = "crates\wyd-server\target\debug\wyd-capture-endpoint.exe"

cargo build --manifest-path crates/wyd-server/Cargo.toml --bin wyd-capture-endpoint --bin wyd-peer-a1
cargo build --manifest-path wyd-client/tools/Cargo.toml
netstat -ano | findstr :8281                     # precisa voltar vazio
```

Checklist antes de cada sessão: build 7662 presente; porta 8281 livre; `$raiz` com espaço; operador e QA
designados e **diferentes**; cliente fechado; chat limpo; conta e personagem sintéticos. Cada sessão usa
um `--session-id` novo: a CLI recusa sobrescrever captura existente.

Todo cenário começa com `start` e termina com `mark` (quando aplicável), `stop`, `verify` e `restore`.
O `start` imprime quatro eventos e **só depois** o operador abre o cliente:

```text
{"event":"peer_started","peer":"127.0.0.1:<porta>"}
{"event":"adapted","serverlist_sha256":"<hash>","sn_sha256":"<hash>"}   # com --adapter
{"event":"ready","listen":"127.0.0.1:8281",...,"mode":"capture"}
{"event":"started","pid":<pid>,"session_dir":"<caminho>"}
```

Sem `ready` citando `127.0.0.1:8281`, **pare**: o cliente não tem para onde discar.

## 3. `build` — ler a identidade do binário

**Pré-requisito:** `WYD.exe` 7662 no lugar, sem patch aplicado.

**Passos automáticos:**

```powershell
Get-FileHash wyd-client\files\client\WYD.exe -Algorithm SHA256
(Get-Item wyd-client\files\client\WYD.exe).Length
```

**Passos do operador:** abrir as propriedades do executável e conferir a versão declarada; anotar onde
ela aparece.

**Saída esperada:** hash de 64 hex e tamanho em bytes iguais aos de
`planejamento-1.0.0/wyd-client/registro-do-cliente.md` §4. O `start` de qualquer cenário repete a
medição e a grava na ficha.

**Aceite:** registro datado com caminho, tamanho, SHA-256 e a versão declarada; divergência de hash
invalida qualquer captura daquela sessão.

## 4. `A1` — handshake

**Pré-requisito:** §2 completo; operador nomeado.

**Passos automáticos:**

```powershell
& $cli start --scenario A1 `
  --client "wyd-client\files\client\WYD.exe" `
  --client-dir "wyd-client\files\client" `
  --adapter serverlist-7662 --listen 127.0.0.1:8281 `
  --capture-root $raiz --session-id a1-7662-<data> `
  --ecap $ecap --operator "<nome-do-operador>"
```

**Passos do operador:**

1. Abrir `WYD.exe` elevado e parar na seleção de servidor.
2. Selecionar grupo 1 / canal 1 (`127.0.0.1`) e clicar em `Conectar`.
3. Conferir que a tela saiu da seleção de servidor e chegou à tela seguinte (login ou personagens);
   **não** fazer login nem escolher personagem.
4. Rodar `& $cli mark handshake_end --capture-root $raiz --session-id a1-7662-<data>` no instante em
   que a tela mudou; a resposta é `{"event":"ok"}`.
5. Fechar o cliente e rodar `stop`, `verify` e `restore`.

**Saída esperada (medida no ensaio de §19):**

```text
state=proxying client=true c2s=12 s2c=12 records=6 elapsed_ms=1252 marks=capture_start,client_connected,peer_connected,client_eof
{"event":"ok"}
{"event":"ok","complete":true,"reason":"stop","records":9,"bytes_c2s":12,"bytes_s2c":12}
capture=...\capture.wydcap complete=true reason=stop records=9 c2s=12 s2c=12 client_changed=false sha256=<hash>
```

Arquivos: `capture.wydcap`, `capture.sha256`, `ficha.md`, `events.jsonl`, `originais/`.

**Aceite:** `verify` exit 0 com `complete=true`, `c2s>0`, `s2c>0`, `handshake_end` antes de
`capture_stop`; ficha com `client_changed=false`; segunda leitura assinada. **Sem `handshake_end` o
`verify` reprova com exit 3** (provado em §19.2).

## 5. `A2` — handshake e chegada ao mundo

**Pré-requisito:** `A1` completa; personagem sintético existe.

**Passos automáticos:** `start --scenario A2` com sessão nova; ao fim, `stop`, `verify`, `restore`.

**Passos do operador:** conectar, fazer login, escolher o personagem e esperar o mundo carregar, **sem
outra ação**; marcar `login`, `tela-personagens` e `mundo-carregado` nos instantes correspondentes.

**Saída esperada:** mesmo formato de `A1`; ficha com três marcas do operador além das do ECAP.

**Aceite:** `complete=true` e ficha mostrando que o handshake se repete no fluxo; serve de pré-requisito
para `B`/`C`.

## 6. `B` — nome de personagem com acentuação

**Pré-requisito:** `A2`; `seeds/dev.sql` aplicado (personagem sintético).

**Passos automáticos:** `start --scenario B`; `stop`, `verify`, `restore`.

**Passos do operador:** criar personagem com nome acentuado conhecido (ex.: `Ação`); marcar
`nome-digitado` ao digitar e `nome-aceito` quando a tela confirmar; copiar o nome literal para a ficha.

**Saída esperada:** `complete=true`; ficha com o nome literal e o instante.

**Aceite:** bytes e texto visível no mesmo registro datado; golden `G-text-01` citado em
`payloads/tipos-e-encoding.md` após a segunda leitura.

## 7. `C` — chat com acentuação e campo cheio

**Pré-requisito:** `B`; personagem no mundo.

**Passos automáticos:** `start --scenario C`; `stop`, `verify`, `restore`.

**Passos do operador:** enviar no chat geral uma linha com acento e outra que preencha o campo até o
limite; marcar `chat-enviado` e `chat-exibido`; capturar a tela no mesmo instante e copiar o texto
literal.

**Saída esperada:** `complete=true`; ficha com duas linhas literais e o comportamento no limite.

**Aceite:** encoding e terminador provados; golden citado por `payloads/tipos-e-encoding.md`.

## 8. `F-login` — autenticação

**Pré-requisito:** `C`.

**Passos automáticos:** `start --scenario F-login`; `stop`, `verify`, `restore`. Repetir em sessão
separada para a **recusa** (credencial inválida).

**Passos do operador:** digitar usuário sintético e senha sintética; marcar `credencial-enviada` ao
confirmar e `resposta` quando a tela responder. Na sessão de recusa, registrar o texto de erro.

**Saída esperada:** `complete=true` nas duas sessões; ficha com usuário (nunca a senha) e o texto
exibido.

**Aceite:** golden da família `autenticacao` com pergunta **e** resposta.

## 9. `F-personagem` — lista, seleção e criação

**Pré-requisito:** `F-login`.

**Passos automáticos:** `start --scenario F-personagem`; `stop`, `verify`, `restore`.

**Passos do operador:** abrir a lista; selecionar um personagem existente; em sessão separada, criar um
com nome acentuado. Marcar `lista-aberta`, `personagem-escolhido` e `criacao-iniciada`.

**Saída esperada:** `complete=true`; ficha com nome literal e slot.

**Aceite:** golden da família `personagem` provando lista, seleção e nome.

## 10. `F-cena` — entrada e troca de mapa

**Pré-requisito:** `F-personagem`.

**Passos automáticos:** `start --scenario F-cena`; `stop`, `verify`, `restore`.

**Passos do operador:** entrar no mundo; andar até a troca de mapa; voltar. Marcar `cena-carregada` e
`mapa-trocado`, anotando o nome visível do mapa de origem e do destino.

**Saída esperada:** `complete=true`; ficha com os dois mapas.

**Aceite:** golden da família `cena-e-mundo` com carregamento e entidades visíveis.

## 11. `F-movimento` — andar, correr, colisão e teleporte

**Pré-requisito:** `F-cena`.

**Passos automáticos:** `start --scenario F-movimento`; `stop`, `verify`, `restore`.

**Passos do operador:** andar em linha reta, correr, bater na parede e, se houver, teleportar. Marcar
`andar-inicio`, `correr`, `colisao` e `teleporte`.

**Saída esperada:** `complete=true`; ficha com a coordenada visível aproximada por marca.

**Aceite:** golden da família `movimento` com posição e correção do servidor.

## 12. `F-combate` — ataque, dano, morte e respawn

**Pré-requisito:** `F-movimento`.

**Passos automáticos:** `start --scenario F-combate`; `stop`, `verify`, `restore`.

**Passos do operador:** atacar um monstro até matar, sofrer dano, morrer e renascer. Marcar `ataque`,
`dano-recebido`, `morte` e `respawn`, anotando os números visíveis.

**Saída esperada:** `complete=true`; ficha com os números por marca.

**Aceite:** golden da família `combate`; **não** concluir fórmula (isso é `wyd-sim`).

## 13. `F-habilidades` — aprender, usar e cooldown

**Pré-requisito:** `F-combate`; família `habilidades` decidida (`D-CAP-3`).

**Passos automáticos:** `start --scenario F-habilidades`; `stop`, `verify`, `restore`.

**Passos do operador:** usar uma habilidade aprendida, esperar o cooldown e usar de novo. Marcar
`skill-usada` e `cooldown-fim`, anotando nome, custo e dano visíveis.

**Saída esperada:** `complete=true`; ficha com nome e números.

**Aceite:** golden da família `habilidades`.

## 14. `F-inventario` — pegar, equipar, usar e dropar

**Pré-requisito:** `F-combate`.

**Passos automáticos:** `start --scenario F-inventario`; `stop`, `verify`, `restore`.

**Passos do operador:** pegar item do chão, equipar, usar uma poção e dropar. Marcar `item-pego`,
`item-equipado`, `item-usado` e `item-dropado`, anotando nome e slot.

**Saída esperada:** `complete=true`; ficha com item e slot por marca.

**Aceite:** golden da família `inventario`; alimenta a curadoria de `ItemList`.

## 15. `F-comercio` — compra, venda e troca

**Pré-requisito:** `F-inventario`.

**Passos automáticos:** `start --scenario F-comercio`; `stop`, `verify`, `restore`.

**Passos do operador:** comprar e vender com NPC; em sessão separada, trocar com um segundo cliente
sintético. Marcar `compra`, `venda`, `troca-inicio` e `troca-fim`, anotando os valores visíveis.

**Saída esperada:** `complete=true`; ficha com valores por marca.

**Aceite:** golden da família `comercio` com pergunta e confirmação.

## 16. `F-quest` — aceitar, progredir e concluir

**Pré-requisito:** `F-comercio`.

**Passos automáticos:** `start --scenario F-quest`; `stop`, `verify`, `restore`.

**Passos do operador:** aceitar a quest, matar o alvo, entregar. Marcar `quest-aceita`, `progresso` e
`quest-concluida`, copiando o texto da quest e o contador.

**Saída esperada:** `complete=true`; ficha com texto e contador por fase.

**Aceite:** golden da família `quest-e-eventos` cobrindo as três fases.

## 17. `F-guilda` — criar, convidar e guerra

**Pré-requisito:** `F-quest`; **dois** clientes sintéticos e duas sessões simultâneas (portas distintas,
`--listen` diferente por sessão).

**Passos automáticos:** `start --scenario F-guilda` nas duas sessões; `stop`, `verify`, `restore` em cada
uma.

**Passos do operador:** criar a guilda no cliente A, convidar o B, aceitar no B e, se o cliente permitir,
declarar guerra. Marcar `guilda-criada`, `convite` e `guerra` nas duas fichas.

**Saída esperada:** `complete=true` nas duas; fichas com os nomes visíveis.

**Aceite:** golden da família `guilda-e-guerra`.

## 18. `F-chat` — canais, sussurro e party

**Pré-requisito:** `C`; segundo cliente sintético para sussurro e party.

**Passos automáticos:** `start --scenario F-chat`; `stop`, `verify`, `restore`.

**Passos do operador:** falar no canal geral, sussurrar para o segundo cliente, formar party e falar
nela. Marcar `chat-geral`, `sussurro` e `party`, copiando o texto literal.

**Saída esperada:** `complete=true`; ficha com o texto literal por marca.

**Aceite:** golden da família `ui-e-chat` com texto acentuado.

## 19. Ensaio a seco executado em 2026-12-04

O ensaio prova o **caminho automático** (captura → verify → restore → ficha) sem cliente real. Ele não
prova o cliente 7662, não fecha `LPRT-03` e não substitui a captura do dono.

### 19.1 Ambiente do ensaio

| Item | Valor |
|---|---|
| Máquina | Windows, Git Bash, Rust 1.100.1 |
| Cliente | fixture sintética `WYD.exe` de 29 B (não é o binário do jogo) |
| `serverlist.bin` / `sn.bin` | gerados pelo próprio `wyd_launcher::serverlist` (7040 B / 143 B) |
| Cliente TCP | script Node que envia um `HEADER` de 12 B com `Size=12` e lê a resposta do peer |
| ECAP / peer | `wyd-capture-endpoint` e `wyd-peer-a1` compilados do `develop` |
| Raiz | `%LOCALAPPDATA%\Temp\wyd-dryrun` (fora do worktree) |

### 19.2 Sessão completa `a1-ensaio-final`

```text
$ wyd-captura start --scenario A1 --client ... --client-dir ... --adapter serverlist-7662 \
    --listen 127.0.0.1:8281 --capture-root ... --session-id a1-ensaio-final --ecap ... --operator ensaio-automatico
{"event":"peer_started","peer":"127.0.0.1:60441"}
{"event":"adapted","serverlist_sha256":"aabfd2cc...","sn_sha256":"6ab77fae..."}
{"event":"ready","listen":"127.0.0.1:8281",...,"mode":"capture"}
{"event":"started","pid":8516,"session_dir":"..."}

$ wyd-captura status --capture-root ... --session-id a1-ensaio-final
state=proxying client=true c2s=12 s2c=12 records=6 elapsed_ms=1252 marks=capture_start,client_connected,peer_connected,client_eof

$ wyd-captura mark handshake_end --capture-root ... --session-id a1-ensaio-final
{"event":"ok"}

$ wyd-captura stop --capture-root ... --session-id a1-ensaio-final
{"event":"ok","complete":true,"reason":"stop","records":9,"bytes_c2s":12,"bytes_s2c":12}
restored=serverlist.bin sha256=aabfd2cc...
restored=sn.bin sha256=6ab77fae...
capture=...\capture.wydcap complete=true reason=stop records=9 c2s=12 s2c=12 client_changed=false sha256=040cb9d7...

$ wyd-captura verify --capture-root ... --session-id a1-ensaio-final
capture=...\capture.wydcap complete=true reason=stop records=9 c2s=12 s2c=12 \
  marks=capture_start,client_connected,peer_connected,client_eof,handshake_end,capture_stop events=...
verify_exit=0

$ wyd-captura restore --capture-root ... --session-id a1-ensaio-final
restored=serverlist.bin sha256=aabfd2cc...
restored=sn.bin sha256=6ab77fae...
restore_exit=0
```

A `ficha.md` gerada traz `Início (UTC) | 2026-12-04T18:16:29Z`, `Completa | true`, `Bytes
cliente→servidor | 12`, `Bytes servidor→cliente | 12`, a tabela de marcas para o operador preencher e a
seção de segunda leitura.

### 19.3 O `verify` reprova o que não é prova

```text
$ wyd-captura stop ... --session-id a1-ensaio-sem-mark      # sem mark handshake_end
{"event":"ok","complete":false,"reason":"stop","records":8,"bytes_c2s":12,"bytes_s2c":12}

$ wyd-captura verify ... --session-id a1-ensaio-sem-mark
capture=... complete=false reason=stop records=8 c2s=12 s2c=12 \
  marks=capture_start,client_connected,peer_connected,client_eof,capture_stop
verify_exit=3

$ head -c 40 capture.wydcap > truncado.wydcap && wyd-captura verify --capture truncado.wydcap
E_CAPTURE: ...\truncado.wydcap: arquivo sem END
verify_exit=3
```

### 19.4 O que o ensaio consertou

| Achado | Correção |
|---|---|
| `stop` derrubava o peer com panic ao escrever `closed` num stdout já fechado | escrita tolerante a pipe fechado em `peer-a1` |
| `ficha.md` sem data/hora UTC e sem campos para o operador | `started_at_utc` no estado da sessão e na ficha; tabela de marcas e seção de segunda leitura |
| texto fixo "Sem `handshake_end`..." mesmo em captura completa | frase condicional ao resultado |
| guia não deixava claro que `mark handshake_end` é o que torna a captura completa | §4 deste guia e §6 do roteiro |

## 20. O que estes guias não fazem

- não executam a captura real nem substituem a segunda leitura;
- não afirmam byte, encoding ou `KeyWord` — isso é conclusão do `wyd-protocol` após o golden;
- não prometem que cada tela do cliente 7662 tem o rótulo descrito: o operador registra o literal na
  ficha e o guia não inventa conclusão;
- não cobrem os fluxos internos `game ↔ db` (`0.8.0`), que são golden de servidor.
