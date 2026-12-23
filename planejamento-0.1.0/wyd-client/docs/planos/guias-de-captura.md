# Guias de captura — os cenários, passo a passo

> Pergunta: "como o operador executa cada captura do cliente 7662, comando por comando, e o que ele deve ver na tela e no terminal para aceitar o resultado?"
> Público: operador da captura, QA da segunda leitura e `wyd-protocol`
> Dono: equipe do `wyd-client` (guias); a matriz e a ordem são de [`programa-de-captura.md`](programa-de-captura.md); o procedimento de A1 é de [`roteiro-manual-de-captura-a1.md`](roteiro-manual-de-captura-a1.md); os princípios são de [`como-capturar.md`](../../../../wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md)
> Base: ensaio a seco executado em 2026-12-04 nesta máquina; `endpoint-de-captura.md`; `lacunas.md` `LCLI-03`
> Revisado em: 2026-12-21 (seção 19.6: capturas reais de 2026-12-20/21 medidas; nenhuma aceita)

**Estado:** proposto (2026-12-04; revisado em 2026-12-21) — guias escritos e o caminho automático
**provado em ensaio**; capturas reais executadas em 2026-12-20/21, mas **0 aceitas** (falta segunda
leitura independente). O ensaio usou cliente sintético e está registrado em §19 com a saída real. A
primeira execução real do cliente 7662 ocorreu em 2026-12-19 e ficou como registro incompleto (§19.5);
em 2026-12-20/21 foram obtidas 4 capturas completas (`F-login`, `F-personagem`, `F-cena` e `A1`; §19.6 e
`registro-do-cliente.md` §7.3), ainda sem aceite. O procedimento de dois clientes reais com o servidor
real está em [`roteiro-manual-de-captura-a1.md`](roteiro-manual-de-captura-a1.md) §12 (escrito em
2026-12-18).

## 1. Como ler cada guia

Cada cenário tem cinco blocos, sempre na mesma ordem:

1. **Pré-requisito** — o que precisa existir antes de começar.
2. **Passos automáticos** — comandos que a CLI executa; o operador só confere a saída.
3. **Passos do operador** — o que só quem tem o cliente na mão faz, em checklist.
4. **Saída esperada** — o que aparece no terminal e nos arquivos, no formato que a CLI imprime.
5. **Aceite** — o que precisa ser verdade para a captura contar como prova.

Quando a referência classifica a ação como sem caminho no cliente, o guia troca o passo por um bloco
**Limite provado**, com a fonte, em vez de instrução que não pode ser executada.

Regra que vale para todos: **quem captura não assina** a segunda leitura (`D6`), e `verify` com
`complete=false` (exit 3) significa registro, não prova. O `stop` já restaura `serverlist.bin`/`sn.bin`;
`restore` é o comando idempotente de conferência.

`complete=true` não é consequência de `stop`: o ECAP só fecha completo com a marca `handshake_end`
registrada, byte nos dois sentidos e `motivo=stop` (`crates/wyd-server/src/adaptador/captura/ecap/mod.rs`, cálculo de
`completo` em `capturar`). Por isso **todo** cenário registra `mark handshake_end` no instante em que a tela sai da
seleção de servidor, antes de `stop`; sem ela, o aceite de `complete=true` é impossível.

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

Todo cenário começa com `start` e termina com `mark handshake_end` (§1), as marcas próprias do cenário,
`stop`, `verify` e `restore`. O `start` imprime quatro eventos e **só depois** o operador abre o cliente:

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

**Passos do operador:** abrir as propriedades do arquivo no Explorer e copiar **o que estiver escrito**
nos campos de versão, se houver; se nenhum campo aparecer, registrar `versão não exibida`. O alvo não é
identificado por rótulo de versão: `registro-do-cliente.md` §4 fixa a identidade por bytes e SHA-256
(`04c9d2a1…27ddf8`), e §6 registra que essa medição não prova o protocolo.

**Saída esperada:** hash de 64 hex e tamanho em bytes iguais aos de
`planejamento-0.1.0/wyd-client/registro-do-cliente.md` §4. O `start` de qualquer cenário repete a
medição e a grava na ficha.

**Aceite:** registro datado com caminho, tamanho e SHA-256 iguais aos de §4; a versão entra apenas como
literal do que o arquivo exibir. Divergência de hash invalida qualquer captura daquela sessão.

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

**Medido em 2026-12-21 (`V`):** o cliente 7662 só abriu o TCP depois do login; a sessão A1 completa
(`a1-7662-2026-12-21-01`) usou a conta sintética local coberta pela exceção de 2026-12-20 e parou na
tela do PIN, com `handshake_end` marcado, `complete=true`, `verify` exit 0, c2s=132 e s2c=2008. O bruto
local tem a credencial sintética no frame `AccountLogin`; sem segunda leitura independente e
anonimização aprovada, continua registro de trabalho, não golden (`registro-do-cliente.md` §7.3).

## 5. `A2` — handshake e chegada ao mundo

**Pré-requisito:** `A1` completa; personagem sintético existe.

**Passos automáticos:** `start --scenario A2` com sessão nova; ao fim, `stop`, `verify`, `restore`.

**Passos do operador:**

1. Conectar e marcar `handshake_end` quando a tela sair da seleção de servidor (§1).
2. Informar a senha e, se a conta tiver, a senha numérica (PIN): a ordem `canal → senha → senha numérica
   → tela de personagem` é a registrada em `referência do cliente 7662` §3 e no T4 de
   `roteiro-teste-manual.md`; marcar `login` ao confirmar.
3. Escolher o personagem e entrar, **sem outra ação**; marcar `tela-personagens` na lista e
   `mundo-carregado` quando a cena abrir.
4. Conferir o observável de referência: personagem na posição salva, HP/MP visíveis e ausência de
   “Falha ao conectar” (T6 de `referência do cliente 7662`).

**Saída esperada:** mesmo formato de `A1`; ficha com quatro marcas do operador além das do ECAP.

**Aceite:** `complete=true` com `handshake_end`, e ficha com a posição e o HP/MP que a tela mostrava.
Erro de render (`Error in Init Render Target Texture`) é ambiente gráfico: registrar separado do
conteúdo, como o T6 de referência orienta; serve de pré-requisito para `B`/`C`.

## 6. `B` — nome de personagem com acentuação

**Pré-requisito:** `A2`; `seeds/dev.sql` aplicado (personagem sintético).

**Passos automáticos:** `start --scenario B`; `stop`, `verify`, `restore`.

**Passos do operador:** criar personagem com nome acentuado conhecido (ex.: `Ação`) e classe; marcar
`nome-digitado` ao digitar. A confirmação é observável: **o personagem aparece na lista** com o nome
literal — é o critério do T5 de `referência do cliente 7662`; marcar `nome-aceito`
esse momento e copiar o nome para a ficha. O mesmo T5 registra o teto de 4 slots: se a criação for
recusada, registrar a recusa em vez de insistir.

**Saída esperada:** `complete=true`; ficha com o nome literal, o slot e o instante.

**Aceite:** bytes e texto visível no mesmo registro datado. O guia **não** afirma qual encoding o nome
usa: o CP-1252 está provado para nome de item (`docs/specs/formato-itemlist-e-itemname.md` §2.4), não
para nome de personagem; a conclusão é do `wyd-protocol` com o golden `G-text-01`, citado em
`payloads/tipos-e-encoding.md` após a segunda leitura.

## 7. `C` — chat com acentuação e campo cheio

**Pré-requisito:** `B`; personagem no mundo.

**Passos automáticos:** `start --scenario C`; `stop`, `verify`, `restore`.

**Passos do operador:** enviar no chat social — sem comando iniciado por `/` — uma linha com acento;
marcar `chat-enviado` ao confirmar e `chat-exibido` quando a linha aparecer na janela; capturar a tela e
copiar o texto literal. Depois, digitar uma linha longa **até o campo parar de aceitar** e registrar
quantos caracteres couberam e se o excedente foi cortado ou recusado. O guia não fixa limite de campo: o
frame `MessageChat` tem `text[128]` (`referência do cliente 7662`), mas isso é payload, não o que
a caixa de texto aceita.

O servidor trata `0x0333` (`MessageChat`, `/cp` e chat social) segundo a tabela de
`referência do cliente 7662`; se a linha não aparecer, registrar o comportamento
em vez de concluir encoding.

**Saída esperada:** `complete=true`; ficha com as duas linhas literais, o número de caracteres aceito e
o comportamento no excesso.

**Aceite:** encoding e terminador provados pelo par linha/bytes; golden citado por
`payloads/tipos-e-encoding.md`.

## 8. `F-login` — autenticação

**Pré-requisito:** `C`.

**Passos automáticos:** `start --scenario F-login`; `stop`, `verify`, `restore`. Repetir em sessão
separada para a **recusa** (credencial inválida).

**Passos do operador:** digitar usuário sintético e senha sintética; marcar `credencial-enviada` ao
confirmar e `resposta` quando a tela responder — ou registrar que nada mudou. Se a conta tiver PIN, o
cliente pede a senha numérica antes da lista (`referência do cliente 7662` §3; T4 do
`roteiro-teste-manual.md`).

Na sessão de recusa, registrar **o que a tela faz**, inclusive silêncio: o 7662 não desenha `0x0117`
(`NewAccountFail`), e a recusa de senha pode ficar muda — é o `BUG-01`/`DIV-01` de
`referência do cliente 7662` e o T3 do `roteiro-teste-manual.md`. Não inventar texto de erro.

**Saída esperada:** `complete=true` nas duas sessões; ficha com usuário (nunca a senha) e o literal
exibido, ou `sem mensagem visível`.

**Aceite:** golden da família `autenticacao` com pergunta **e** resposta; a recusa conta com o
comportamento observado, mesmo que seja ausência de mensagem.

## 9. `F-personagem` — lista, seleção e criação

**Pré-requisito:** `F-login`.

**Passos automáticos:** `start --scenario F-personagem`; `stop`, `verify`, `restore`.

**Passos do operador:** abrir a lista e conferir que os personagens da conta aparecem; selecionar um e
entrar — o critério do T5 de `referência do cliente 7662` é o roster refletir o
banco a cada volta. Marcar `lista-aberta` e `personagem-escolhido`. Em sessão separada, iniciar a
criação e marcar `criacao-iniciada`; concluir só se a tela permitir, registrando o literal.

**Saída esperada:** `complete=true`; ficha com o nome literal e o slot.

**Aceite:** golden da família `personagem` provando lista, seleção e nome. A conferência dos 14 campos
visíveis (nome, classe, nível, EXP, HP/MP, ouro, PvP, posição, slot, guilda) é a do T5 referência, e o
`STRUCT_SELCHAR` continua `rust-v1` até a captura `CLIENT-06`: campo trocado é achado, não correção.

## 10. `F-cena` — entrada e troca de mapa

**Pré-requisito:** `F-personagem`.

**Passos automáticos:** `start --scenario F-cena`; `stop`, `verify`, `restore`.

**Passos do operador:** entrar no mundo e marcar `cena-carregada` quando a cena abrir. Se houver
passagem a pé a partir do ponto inicial, atravessar e voltar, marcando `mapa-trocado` na ida e na volta;
se não houver, registrar `sem passagem a pé` e não forçar teleporte — a referência não tem caminho de
teleporte (`roteiro-teste-manual.md` §4).

**Saída esperada:** `complete=true`; ficha com a coordenada visível antes e depois e o identificador de
mapa **se a tela exibir**. Nome de mapa não é garantido como rótulo: a ficha registra o literal ou
`não exibido`.

**Aceite:** golden da família `cena-e-mundo` com o carregamento e as entidades visíveis — o T7 do
`roteiro-teste-manual.md` usa print amplo com coordenada e os NPCs do Campo como observáveis.

## 11. `F-movimento` — andar, correr, colisão e teleporte

**Pré-requisito:** `F-cena`.

**Passos automáticos:** `start --scenario F-movimento`; `stop`, `verify`, `restore`.

**Passos do operador:** andar em linha reta, na diagonal e em volta de um NPC; tentar atravessar uma
parede ou obstáculo. Marcar `andar-inicio` ao primeiro passo e `colisao` ao testar a parede. O
comportamento esperado de referência é o personagem **atravessar**: colisão de jogador não existe
(`DIV-10`/`PAR-MOV-02`, T8 do `roteiro-teste-manual.md`) — atravessar é achado registrado, não falha
nova.

`teleporte` não tem caminho no cliente (`roteiro-teste-manual.md` §0 e §4, “sem payload”), e `correr` não
aparece como ação separada em nenhuma fonte referência: registrar as duas marcas só se a ação existir e for
observada; caso contrário, registrar `ação não disponível`.

**Saída esperada:** `complete=true`; ficha com a coordenada visível antes e depois de cada marca.

**Aceite:** golden da família `movimento` com posição e a decisão do servidor; o orçamento de passo e a
recusa de salto são os que o T8 de referência associa a `teleporte_forjado_nao_move_nem_publica`.

## 12. `F-combate` — ataque, dano, morte e respawn

**Pré-requisito:** `F-movimento`.

**Passos automáticos:** `start --scenario F-combate`; `stop`, `verify`, `restore`.

**Passos do operador:** atacar um monstro com o ataque básico até ele morrer, anotando o dano por golpe e
a barra de HP do alvo. Marcar `ataque` no primeiro golpe e `dano-recebido` quando o personagem levar
dano. Morte e renascimento do personagem **não** estão provados no cliente: se acontecerem naturalmente,
marcar `morte`/`respawn` e registrar o literal; não forçar alterando HP no banco.

O T9 do `roteiro-teste-manual.md` fixa o observável (dano por golpe, HP do alvo e desaparecimento no
golpe fatal) e avisa que o bônus de equipamento pode ficar fora do score (`GAME-19`): registrar o número
exato e o item equipado.

**Saída esperada:** `complete=true`; ficha com os números por marca e o item equipado.

**Aceite:** golden da família `combate`; **não** concluir fórmula (isso é `wyd-sim`).

## 13. `F-habilidades` — aprender, usar e cooldown

**Pré-requisito:** `F-combate`; família `habilidades` decidida (`D-CAP-3`).

**Passos automáticos:** `start --scenario F-habilidades`; `stop`, `verify`, `restore`.

**Passos do operador:** abrir a janela de habilidades e usar uma habilidade aprendida, se a tela
oferecer; marcar `skill-usada` ao confirmar e `cooldown-fim` só se o cliente exibir o fim da recarga,
copiando nome, custo e dano visíveis.

**Limite provado:** a referência classifica `skill` como **“sem payload”** — não testável no cliente hoje
(`referência do cliente 7662` §0 e §4). A sessão pode terminar com `complete=true` no
fio (o handshake aconteceu), mas não prova skill.

**Saída esperada:** `complete=true` com as marcas que o operador conseguir produzir; ficha com o que a
tela mostrou, inclusive `sem janela de habilidade` ou `sem cooldown visível`.

**Aceite:** o golden da família `habilidades` **não pode ser emitido** enquanto skill não tiver payload
no fio; a captura entra como evidência negativa, não como prova da família.

## 14. `F-inventario` — pegar, equipar, usar e dropar

**Pré-requisito:** `F-combate`.

**Passos automáticos:** `start --scenario F-inventario`; `stop`, `verify`, `restore`.

**Passos do operador:** matar o monstro de prova e conferir a mochila; marcar `item-pego` quando o item
entrar no inventário. Equipar o item e marcar `item-equipado`; usar um consumível e marcar `item-usado`.
Anotar nome e slot em cada marca.

**Limite provado:** caixa no chão e pickup não existem — `CreateItem`/`GetItem`/`DecayItem` sem handler
(`GAME-11`) e “caixa no chão não existe” no T10 de `referência do cliente 7662`. Por
isso `item-pego` só é marcado pelo item que entra na mochila, e `item-dropado` não tem ação
correspondente hoje: registrar `drop no chão indisponível` em vez de tentar.

**Saída esperada:** `complete=true`; ficha com item e slot por marca.

**Aceite:** golden da família `inventario` limitado a inventário/equipar/usar; o drop no chão fica como
lacuna `GAME-11`, e a captura alimenta a curadoria de `ItemList`.

## 15. `F-comercio` — compra, venda e troca

**Pré-requisito:** `F-inventario`.

**Passos automáticos:** `start --scenario F-comercio`; `stop`, `verify`, `restore`.

**Passos do operador:** abrir a loja de um NPC e comprar um item barato, marcando `compra` ao confirmar;
conferir ouro e item antes/depois. Vender só se a janela oferecer a ação, marcando `venda` e registrando
o literal. O T14 do `roteiro-teste-manual.md` fixa o observável da compra (`ShopList`/`Buy`, débito de
ouro, recusa sem ouro) e registra que a UI da loja no 7662 ainda é pendência (`DIV-09`).

**Limite provado:** troca jogador↔jogador não é capturável hoje: o layout de 156 B × 154 B está sem
captura (`CLIENT-10`) e trade/party/guilda não estão implementados (`roteiro-teste-manual.md` §4). O
suporte a dois clientes no ECAP/CLI foi implementado em 2026-12-17: cada sessão usa seu próprio diretório
de cliente (`--client-dir`) — a CLI recusa o mesmo `--client-dir` em duas sessões abertas ou um diretório já adaptado, para o backup não gravar `serverlist.bin` apontando para loopback — e uma escuta de loopback distinta (`127.0.0.1:8281` e `127.0.0.2:8281`),
com `serverlist.bin` próprio; `--listen` continua exigindo a porta fixa 8281 e cada processo ECAP aceita
um cliente. `troca-inicio`/`troca-fim` ficam sem execução até existir o handler e a captura do layout, não
por falta de suporte a dois clientes.

**Saída esperada:** `complete=true`; ficha com os valores por marca.

**Aceite:** golden da família `comercio` cobrindo compra (e venda, se observada); a troca entre jogadores
fica bloqueada por `CLIENT-10`, não por falta de guia.

## 16. `F-quest` — aceitar, progredir e concluir

**Pré-requisito:** `F-comercio`.

**Passos automáticos:** `start --scenario F-quest`; `stop`, `verify`, `restore`.

**Passos do operador:** repetir o fluxo do T12 de `referência do cliente 7662` e do
B2 de `roteiro-prova-visual-7662.md`: falar com o Treinador1 (2080, 2018) e aceitar a etapa, marcando
`quest-aceita` quando a tela aceitar; matar o Gremlin Decoy, pegar a prova 451 e entregar ao treinador,
marcando `progresso` a cada etapa; marcar `quest-concluida` na recompensa final.

O literal que a referência registra para a aceitação é `Campo de Treinamento: etapa 1/4 (aceita)`; copiar o
que a tela mostrar, mesmo que divirja — o texto do cliente é a evidência, não o do guia.

**Saída esperada:** `complete=true`; ficha com o texto e o contador por fase.

**Aceite:** golden da família `quest-e-eventos` cobrindo aceitar, progredir e concluir; o estado
`character_quest.step`/`progress` é a segunda leitura do T12, não parte da captura.

## 17. `F-guilda` — criar, convidar e guerra

**Pré-requisito:** `F-quest`; dois clientes na mesma captura (suporte a duas sessões ECAP em loopbacks
distintos implementado em 2026-12-17; procedimento de dois clientes reais em
[`roteiro-manual-de-captura-a1.md`](roteiro-manual-de-captura-a1.md) §12, execução pendente do operador).

**Passos automáticos:** `start --scenario F-guilda` numa sessão; `stop`, `verify`, `restore`.

**Limite provado:** guilda, party e duelo não estão implementados
(`referência do cliente 7662` §4), então a captura segue como evidência negativa. Desde 2026-12-17 o
ECAP/CLI suportam duas sessões simultâneas: cada uma usa um IP de loopback distinto (`127.0.0.1:8281` e
`127.0.0.2:8281`), seu próprio diretório de cliente (`--client-dir`) — a CLI recusa `--client-dir` já adaptado ou compartilhado entre duas sessões abertas — e seu `serverlist.bin`/`sn.bin`
próprios; cada processo ECAP continua aceitando **um** cliente.

**Passos do operador:** abrir a interface de guilda, se houver, e registrar o que ela mostra; marcar
`guilda-criada`/`convite`/`guerra` **somente** se a ação for observada. O esperado é não haver caminho:
registrar `guilda indisponível no cliente/servidor` como evidência negativa.

**Saída esperada:** `complete=true` no fio, sem prova de guilda; ficha com o que a tela mostrou.

**Aceite:** o golden da família `guilda-e-guerra` fica **bloqueado** até existir handler de guilda e
captura com dois clientes; a sessão de hoje é registro, não prova.

## 18. `F-chat` — canais, sussurro e party

**Pré-requisito:** `C`; para sussurro e party, dois clientes na mesma captura (duas sessões ECAP em
loopbacks distintos e `serverlist.bin` misto gerado pelo adaptador com `--dois-canais`; procedimento
de dois clientes reais em [`roteiro-manual-de-captura-a1.md`](roteiro-manual-de-captura-a1.md) §12,
execução pendente do operador).

**Passos automáticos:** `start --scenario F-chat` (com `--adapter serverlist-7662 --dois-canais` em
cada cliente, quando houver dois); `stop`, `verify`, `restore`.

**Passos do operador:** falar no chat comum e marcar `chat-geral` quando a linha aparecer, copiando o
texto literal. Para o sussurro, o alvo do `/w` é um único token (sem espaço): use um personagem cujo
nome não tenha espaço (por exemplo `Aprendiz` ou `Guardião`), não `[GM] Artur`.

**Limite provado:** o servidor trata `MessageChat` (`0x0333`) e `MessageWhisper` (`0x0334`), segundo a
tabela de `referência do cliente 7662`; party não está implementada (`roteiro-teste-manual.md` §4). O
ECAP/CLI passaram a suportar duas sessões simultâneas em 2026-12-17 e, em 2026-12-18, o adaptador
ganhou `--dois-canais` (canal 1 `127.0.0.1`, canal 2 `127.0.0.2`) e o `bootstrap/contas` passou a
criar todas as contas declaradas em `WYD_SERVER_ACCOUNTS_SEED`; o sussurro pode ser capturado com
dois clientes em diretórios distintos e escutas `127.0.0.1:8281`/`127.0.0.2:8281` (cada processo ECAP
captura um cliente). O procedimento real com o servidor nos canais 1 e 2, incluindo `/srv 2` e `/w`,
está em [`roteiro-manual-de-captura-a1.md`](roteiro-manual-de-captura-a1.md) §12 (escrito em
2026-12-18, não executado); a execução real segue pendente do operador.

**Saída esperada:** `complete=true`; ficha com o texto literal de `chat-geral` e, se houver, o
comportamento observado ao tentar sussurrar.

**Aceite:** golden da família `ui-e-chat` com texto acentuado no chat comum; o sussurro fica pendente
da execução real com dois clientes (procedimento em §12 do roteiro) e a party fica bloqueada pela
ausência de handler no servidor, não pelo guia.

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
$ wyd-captura start --scenario A1 --client... --client-dir... --adapter serverlist-7662 \
    --listen 127.0.0.1:8281 --capture-root... --session-id a1-ensaio-final --ecap... --operator ensaio-automatico
{"event":"peer_started","peer":"127.0.0.1:60441"}
{"event":"adapted","serverlist_sha256":"aabfd2cc...","sn_sha256":"6ab77fae..."}
{"event":"ready","listen":"127.0.0.1:8281",...,"mode":"capture"}
{"event":"started","pid":8516,"session_dir":"..."}

$ wyd-captura status --capture-root... --session-id a1-ensaio-final
state=proxying client=true c2s=12 s2c=12 records=6 elapsed_ms=1252 marks=capture_start,client_connected,peer_connected,client_eof

$ wyd-captura mark handshake_end --capture-root... --session-id a1-ensaio-final
{"event":"ok"}

$ wyd-captura stop --capture-root... --session-id a1-ensaio-final
{"event":"ok","complete":true,"reason":"stop","records":9,"bytes_c2s":12,"bytes_s2c":12}
restored=serverlist.bin sha256=aabfd2cc...
restored=sn.bin sha256=6ab77fae...
capture=...\capture.wydcap complete=true reason=stop records=9 c2s=12 s2c=12 client_changed=false sha256=040cb9d7...

$ wyd-captura verify --capture-root... --session-id a1-ensaio-final
capture=...\capture.wydcap complete=true reason=stop records=9 c2s=12 s2c=12 \
  marks=capture_start,client_connected,peer_connected,client_eof,handshake_end,capture_stop events=...
verify_exit=0

$ wyd-captura restore --capture-root... --session-id a1-ensaio-final
restored=serverlist.bin sha256=aabfd2cc...
restored=sn.bin sha256=6ab77fae...
restore_exit=0
```

A `ficha.md` gerada traz `Início (UTC) | 2026-12-04T18:16:29Z`, `Completa | true`, `Bytes
cliente→servidor | 12`, `Bytes servidor→cliente | 12`, a tabela de marcas para o operador preencher e a
seção de segunda leitura.

### 19.3 O `verify` reprova o que não é prova

```text
$ wyd-captura stop... --session-id a1-ensaio-sem-mark      # sem mark handshake_end
{"event":"ok","complete":false,"reason":"stop","records":8,"bytes_c2s":12,"bytes_s2c":12}

$ wyd-captura verify... --session-id a1-ensaio-sem-mark
capture=... complete=false reason=stop records=8 c2s=12 s2c=12 \
  marks=capture_start,client_connected,peer_connected,client_eof,capture_stop
verify_exit=3

$ head -c 40 capture.wydcap > truncado.wydcap && wyd-captura verify --capture truncado.wydcap
E_CAPTURE:...\truncado.wydcap: arquivo sem END
verify_exit=3
```

### 19.4 O que o ensaio consertou

| Achado | Correção |
|---|---|
| `stop` derrubava o peer com panic ao escrever `closed` num stdout já fechado | escrita tolerante a pipe fechado em `peer-a1` |
| `ficha.md` sem data/hora UTC e sem campos para o operador | `started_at_utc` no estado da sessão e na ficha; tabela de marcas e seção de segunda leitura |
| texto fixo "Sem `handshake_end`..." mesmo em captura completa | frase condicional ao resultado |
| guia não deixava claro que `mark handshake_end` é o que torna a captura completa | §4 deste guia e §6 do roteiro |

### 19.5 Primeira execução real do cliente 7662 — 2026-12-19 (registro)

**Render target destravado.** O `WYD.exe` 7662 cria as seis texturas de render target com
`D3DPOOL_MANAGED` (`pool=1`), combinação recusada pelo Direct3D 9 moderno com `D3DERR_INVALIDCALL`
(`0x8876086c`), o que gerava `Error in Init Render Target Texture` e deixava a janela sem desenhar.
O `WYDLauncher.exe` novo (release `x86_64-pc-windows-gnu`, `88292785…`, com a guarda de execução)
aplica em tempo de execução a troca dos seis imediatos para `D3DPOOL_DEFAULT` (`pool=0`) por um
processo auxiliar do próprio launcher e restaura o `WYD.exe` original quando o último cliente
termina. Antes de ajustar, grava o backup `WYD.exe.original-wydlauncher`; a escrita é serializada
por `WYDLauncher.guarda.lock` e cada auxiliar segura uma trava compartilhada em
`WYDLauncher.execucao.lock`, então vários clientes compartilham o ajuste e só o último a sair
restaura o original. A guarda coordena só auxiliares desta versão; não use o launcher antigo em
paralelo. Se o auxiliar cair, a próxima abertura do launcher restaura o original; com um cliente
antigo ainda em uso, o backup é mantido e a recuperação adiada é registrada no `WYDLauncher.log`.
Em disco, o `WYD.exe` permaneceu original (`04c9d2a1…27ddf8`) no início e no fim da sessão válida.
O launcher foi instalado em `D:\wyd-client\client\WYDLauncher.exe`, com `WebView2Loader.dll` ao
lado (build GNU); versões
anteriores ficaram em `D:\wyd-client\WYDLauncher.antigo-2026-12-04.exe`,
`D:\wyd-client\WYDLauncher.antes-guarda-2026-12-19.exe`,
`D:\wyd-client\WYDLauncher.antes-abertura-2026-12-19.exe` e
`D:\wyd-client\WYDLauncher.antes-revisao-2026-12-19.exe`.

**Execução real.** O launcher abriu com `CLIENTE ENCONTRADO`, o botão JOGAR iniciou o cliente com a
janela de seleção de servidor renderizada (`WYD.log` só com `VertexShader HW Accel Enabled`), o grupo 1
/ canal 1 (`WYD-1`) foi selecionado e `Conectar` abriu a tela de **Login** (`ID` e `Senha`) do cliente,
sem abrir conexão TCP com o ECAP. O `status` ficou em `state=listening client=false c2s=0 s2c=0`;
não houve credencial digitada e o cliente foi fechado antes do `stop`.

| Sessão | Resultado medido | Situação |
|---|---|---|
| `a1-7662-2026-12-19-05` | `complete=false reason=stop records=4 c2s=0 s2c=0 client_changed=false`, marcas `capture_start,handshake_end,capture_stop`; `verify` exit 3; `serverlist.bin`/`sn.bin` restaurados (`d835aef9…`/`6ab77fae…`) | registro, não prova; o `handshake_end` foi marcado na ida para o Login, mas não houve byte nos dois sentidos |
| `a1-7662-2026-12-19-04` | timeout `sem_cliente` com o cliente ainda aberto; `client_changed=true` | inválida como evidência, preservada; `WYD.exe` restaurado ao fechar o cliente depois |

**Conclusão.** O ambiente gráfico deixou de ser bloqueio. A1 continua sem bruto porque o cliente 7662
não abre o CPSock antes do envio do login — o mesmo resultado de `registro-do-cliente.md` §7.1. Para
virar captura completa falta cumprir a entrada escolhida (opção A; requisitos e comparação em
[`pacote-de-decisao-captura-a1.md`](../specs/pacote-de-decisao-captura-a1.md) §3.1) e, depois, a
segunda leitura por QA designado.

### 19.6 Capturas reais de 2026-12-20 e 2026-12-21 (medidas, nenhuma aceita)

**Registro medido:** `registro-do-cliente.md` §7.3. Foram medidas 34 sessões com `capture.wydcap`:
28 incompletas (16 A1 anteriores, 10 tentativas F-login e 2 diagnósticos) e 6 completas
(`captura-login-2026-12-20-13`, `captura-personagem-2026-12-20-14`,
`captura-cena-2026-12-20-15`, `a1-7662-2026-12-21-01`, `captura-personagem-2026-12-21-16` e
`captura-cena-2026-12-21-17`). Todas as completas têm `verify` exit 0, `complete=true`,
`reason=stop`, `client_changed=false` e bruto restaurado/fora do repositório; nenhuma tem segunda
leitura assinada, e o catálogo segue em 0 goldens / 0 de 5 famílias.

**Limites medidos:** `F-personagem` 14 tem as marcas `lista-aberta`/`personagem-escolhido`, mas o bruto
não contém `CharacterLogin`; `F-cena` 15 contém `CharacterLogin` (slot 0, force 0), `CNFCharacterLogin`
(1832 B) e `CreateMob` (232 B), mas não tem as marcas `cena-carregada`/`mapa-trocado`; as duas
sessões novas de 2026-12-21 em `C:\Users\Canta\AppData\Local\WYD\capture-f-20261221\` fecham as
lacunas de conteúdo: `F-personagem` 16 tem `CharacterLogin` (`0x0213`, 36 B) e as marcas
`lista-aberta`/`personagem-escolhido`; `F-cena` 17 tem `cena-carregada` e os frames `CharacterLogin`
(36 B), `CNFCharacterLogin` (1832 B) e `CreateMob` (232 B); as duas têm `ChangeCity` (`0x0291`,
16 B, corpo zero), tolerado pelo servidor (`tolerado camada=selecao size=16`) sem handler.
`mapa-trocado` continua não observado na `F-cena` 17: não há passagem a pé no ponto inicial e o
teleporte não tem caminho no cliente; a cena abriu (`Localização: Armia`, `[Campo de Treino] Quest`).
`A1` 21-01 foi capturada com o `wyd-server` local como peer (`--peer 127.0.0.1:18281`,
`peer_spawned=false`), parou na tela do PIN e contém a credencial sintética local no frame
`AccountLogin` (exceção de 2026-12-20). Nenhuma dessas capturas vira golden nem promove lacuna sem
segunda leitura independente e anonimização aprovada.

## 20. O que estes guias não fazem

- não executam a captura real nem substituem a segunda leitura;
- não afirmam byte, encoding ou `KeyWord` — isso é conclusão do `wyd-protocol` após o golden;
- não prometem que cada tela do cliente 7662 tem o rótulo descrito: o operador registra o literal na
  ficha e o guia não inventa conclusão;
- não tratam skill, trade, drop no chão, party/guilda e teleporte como capturáveis: a referência os
  classifica como sem caminho no cliente (`roteiro-teste-manual.md` §0 e §4), e os guias registram a
  limitação em vez de passo inventado;
- não cobrem os fluxos internos `game ↔ db` (`0.8.0`), que são golden de servidor.
