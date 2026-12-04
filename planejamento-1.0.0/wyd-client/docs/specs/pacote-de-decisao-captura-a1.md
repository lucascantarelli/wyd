# Pacote de decisão — direitos do cliente 7662 e captura A1

> Pergunta: "o que o dono precisa decidir e enviar para a captura A1 do cliente 7662 poder começar, e o que o operador faz quando ela for autorizada?"
> Público: dono do produto, revisão jurídica, operador da captura e QA da segunda leitura
> Dono: equipe do `wyd-client` (pacote); autorização de direitos por Lucas Cantarelli; captura A1 por `wyd-server`/QA
> Base: [`pedido-ao-titular.md`](pedido-ao-titular.md); [`roteiro-manual-de-captura-a1.md`](../planos/roteiro-manual-de-captura-a1.md); [`endpoint-de-captura.md`](../../../wyd-server/docs/specs/endpoint-de-captura.md); [`como-capturar.md`](../../../wyd-protocol/goldens/como-capturar.md); `wyd-client/lacunas.md` `LCLI-03`/`LCLI-04`/`LCLI-05`
> Revisado em: 2026-12-04

**Estado:** proposto (2026-12-04) — **pacote escrito; pedido encerrado; captura não executada.**
Este documento não substitui o roteiro: ele amarra a decisão de uso à sequência operacional e define o
que conta como evidência antes de qualquer execução.

**Atualização de 2026-12-04:** o dono declarou o uso técnico do cliente 7662 **autorizado**, sem pedido
formal, e a #199 foi fechada como decisão de uso — **não** como evidência documental do titular. A minuta
abaixo fica arquivada e **não deve ser enviada**. A captura pode ser agendada, mas ainda não foi
executada; a distribuição de conteúdo do cliente continua congelada.

**Recomendação:** **agendar a captura A1** com operador nomeado e QA independente, usando o runbook §4.
Não há mais pedido a enviar; a autorização registrada é a decisão do dono. `LPRT-03`/`LPRT-06` só
fecham com captura completa, segunda leitura e golden.

## 1. Sequência recomendada

```text
1. Dono autoriza o uso técnico e encerra o pedido formal (feito em 2026-12-04).
2. Minuta e pacote do pedido ficam arquivados; nenhum ticket é aberto.
3. Dono agenda operador e QA designado; o QA não pode ser quem captura.
4. Operador executa A1 (§4), o `stop`/`verify` e entrega os artefatos.
5. QA faz a segunda leitura; só então o frame anonimizado pode virar golden.
6. Distribuição de conteúdo continua congelada e exige decisão separada.
```

A captura **não começa** se qualquer um destes faltar: decisão de uso registrada, operador nomeado,
host isolado, cliente 7662 disponível e QA que não seja o operador.

## 2. Minuta do pedido formal — cliente 7662

Esta minuta é para revisão e envio pelo **dono**, não pelo agente. Ela preserva o escopo **B —
árvore inteira** já decidido em 2026-11-23; a captura A1 é o uso prioritário dentro do pedido, não
uma redução silenciosa do escopo. O pedido não afirma titularidade, não interpreta a resposta e não
considera silêncio como autorização.

**Assunto:** Proveniência e autorização escrita — cliente WYD2 / With Your Destiny (build 7662)

> Prezados,
>
> O projeto WYD 1.0.0 é uma reimplementação independente em fase de planejamento. Mantemos uma cópia
> local do cliente WYD2/With Your Destiny, build **7662**, e precisamos confirmar a proveniência e obter
> autorização escrita antes de usar, modificar ou redistribuir qualquer parte dela.
>
> O pedido cobre a árvore inteira do cliente, inventariada apenas por caminho relativo, tamanho e
> SHA-256. Nenhum arquivo, binário, asset, screenshot ou conteúdo do cliente segue anexado a este
> pedido.
>
> Pedimos:
>
> 1. confirmação da proveniência verificável de cada classe ou item, com o titular ou titulares
>    aplicáveis;
> 2. autorização escrita para reproduzir, modificar e redistribuir os itens indicados no contexto do
>    patch e do release do projeto;
> 3. delimitação de canais, territórios, prazo, revogação, condições de atribuição e necessidade de
>    autorização de terceiros;
> 4. resposta itemizada por classe ou arquivo, indicando **autorizado**, **não autorizado** ou
>    **condicionado**, com a condição correspondente;
> 5. indicação de qualquer desenvolvedora, licenciante ou outro titular cuja autorização também seja
>    necessária, e de como contatá-lo; e
> 6. resposta escrita com signatário identificado, data, poderes ou vínculo com o titular e canal
>    verificável.
>
> Para a próxima etapa técnica, pedimos que a resposta cubra expressamente a captura de tráfego de
> interoperabilidade do cliente 7662 em ambiente isolado — lista de servidores e handshake —, incluindo
> a retenção local dos bytes brutos, a anonimização e a segunda leitura por QA. Essa captura não é
> publicação, não é operação de servidor e não inclui conta, personagem ou dado de jogador real.
>
> Não pedimos o envio de arquivos, binários, assets ou screenshots; não pedimos aprovação de release,
> publicação ou operação do jogo; e não pedimos cessão, exclusividade, renúncia, pagamento ou alteração
> de licença. Se a resposta exigir decisão de negócio ou jurídica, ela volta ao dono do projeto antes
> de qualquer uso.
>
> Podem responder por este canal ou indicar o contato jurídico competente. Obrigado.

### 2.1 Campos que o dono preenche (não inventar)

| Campo | Regra |
|---|---|
| Remetente e assinatura | nome, cargo e vínculo com o projeto; o agente não preenche |
| Destinatário | titular ou representante confirmado pela revisão jurídica; a rota provisória existente é indício, não prova |
| Canal | suporte com pedido de encaminhamento ao jurídico, salvo canal contratual indicado pela revisão |
| Anexo técnico | somente inventário de metadados (caminho, tamanho e SHA-256); nenhum arquivo do cliente |
| Data e protocolo | data do envio e número do ticket, preservados no registro de `LCLI-05` |
| Revisão jurídica | quem revisou a minuta, quando e com quais alterações |

### 2.2 O que a resposta precisa conter

| Item | Conteúdo mínimo |
|---|---|
| Proveniência | origem de cada classe/item e se o signatário age em nome próprio ou de terceiro |
| Autorização | sim, não ou condicionada; operações cobertas (reproduzir, modificar, redistribuir) |
| Escopo | itens/classes, canais, territórios, prazo e revogação |
| Captura A1 | autorização expressa para captura de interoperabilidade, retenção local e segunda leitura |
| Terceiros | quem mais precisa autorizar e como contatar |
| Evidência | documento ou ticket integral, com protocolo, data e identificação do signatário |
| Condições | qualquer obrigação de atribuição, aviso ou restrição que o projeto deva cumprir |

## 3. Decisões do dono antes do envio (histórico — superado em 2026-12-04)

> **Não execute esta seção:** o pedido foi encerrado e o uso técnico foi autorizado em 2026-12-04. A
tabela fica como registro da cadeia que levou à decisão.

| ID | Decisão | Recomendação | O que destrava |
|---|---|---|---|
| `D-A1-1` | Enviar agora ou aguardar revisão jurídica? | **Revisão jurídica primeiro**; o texto trata de direitos e não deve sair como pedido informal | Um pedido consistente, com canal e signatário corretos |
| `D-A1-2` | Manter o escopo B ou pedir só a captura? | **Manter B**; pedir a captura expressamente dentro dele. Não reduzir o escopo sem nova decisão registrada | Alinhamento com a decisão de 2026-11-23 e possibilidade de resposta itemizada |
| `D-A1-3` | Quem envia? | **O dono**, depois de confirmar assinatura e poderes | `LCLI-05` e o registro de `Q-IP-1`/`Q-IP-2` |
| `D-A1-4` | Qual canal? | **Suporte com pedido explícito de encaminhamento ao jurídico**, salvo canal contratual indicado pela revisão | Protocolo verificável e resposta integral |
| `D-A1-5` | O que fazer se a resposta não vier? | **Um follow-up documentado e escalada jurídica**; silêncio não autoriza nada | Evita tratar ausência de resposta como permissão |
| `D-A1-6` | O que fazer se a resposta for condicional? | **Revisão jurídica decide**; captura só começa se a condição estiver satisfeita e registrada | Escopo claro para captura sem violar condição |
| `D-A1-7` | O que fazer se a resposta negar? | **Registrar a negativa e não capturar**; nenhum golden do cliente 7662 é produzido | Mantém os bloqueios e evita uso não autorizado |

**Estado:** `D-A1-1`–`D-A1-4` foram superadas pela decisão de 2026-12-04; `LCLI-05` fechou por decisão
de uso e a captura pode ser agendada.

## 4. Runbook do operador — captura A1 e segunda leitura

Este é um checklist para executar **depois** da autorização. Não execute a captura para "ver se
funciona": uma sessão sem autorização, operador nomeado e QA designado não produz evidência válida.

### 4.1 Pré-requisitos verificáveis

| Item | Verificação | Se falhar |
|---|---|---|
| Autorização aplicável | resposta do titular registrada e classificada pela revisão jurídica | **Pare**; não abra o cliente |
| Operador nomeado | nome na ficha e ciência de que não assina a segunda leitura | **Pare**; escolha outro operador |
| QA designado | pessoa diferente do operador, nomeada antes da captura | **Pare**; sem segunda leitura não há prova |
| Cliente autorizado | build 7662 no caminho aprovado; SHA-256 medido | **Pare**; não use outra build |
| Host isolado | sem conta real, sem servidor público e sem tráfego de terceiros | **Pare** |
| Porta 8281 livre | `netstat -ano \| findstr :8281` sem `LISTENING` | Feche o processo que ocupa a porta |
| Backup | `serverlist.bin`, `sn.bin` e hashes originais copiados | **Pare**; sem restauração não capture |
| Sessão nova | `capture.wydcap` ainda não existe na pasta da sessão | Use outro `--session-id`; não sobrescreva |

### 4.2 Preparar a sessão (PowerShell)

```powershell
$repo = "D:\dolorestec\wyd2"
$raiz = Join-Path $env:LOCALAPPDATA "WYD\capture"
$sessao = "a1-7662-AAAA-MM-DD"
$ecap = Join-Path $repo "crates\wyd-server\target\debug\wyd-capture-endpoint.exe"
$peer = Join-Path $repo "crates\wyd-server\target\debug\wyd-peer-a1.exe"
$cli  = Join-Path $repo "wyd-client\tools\target\debug\wyd-captura.exe"
$dir  = Join-Path $raiz $sessao
```

Compile o ECAP, o peer e a CLI antes de iniciar:

```powershell
cargo build --manifest-path crates\wyd-server\Cargo.toml --bin wyd-capture-endpoint --bin wyd-peer-a1
cargo build --manifest-path wyd-client\tools\Cargo.toml
Get-FileHash $ecap, $peer, $cli -Algorithm SHA256
```

O `start` mede o SHA-256 e o tamanho do cliente **antes** de abrir a sessão e grava o backup. Não
inicie o cliente antes do evento `ready`.

### 4.3 Iniciar a sessão

```powershell
& $cli start --scenario A1 `
  --client "C:\caminho\autorizado\client\WYD.exe" `
  --client-dir "C:\caminho\autorizado\client" `
  --adapter serverlist-7662 `
  --listen 127.0.0.1:8281 `
  --capture-root $raiz --session-id $sessao `
  --ecap $ecap --operator "NOME-DO-OPERADOR"
```

`--peer` é omitido de propósito: sem ele, o `start` sobe o `wyd-peer-a1` ao lado do ECAP, lê a porta
efêmera do `ready` e a repassa ao endpoint. Só use `--peer-bin` se o peer não estiver ao lado do ECAP.
Não use `--peer` para apontar um peer que você não verificou.

**Saídas esperadas, nesta ordem:**

```text
{"event":"peer_started","peer":"127.0.0.1:<porta>"}
{"event":"adapted",...}          # só com --adapter
{"event":"ready","listen":"127.0.0.1:8281",...}
{"event":"started","pid":<pid>,...}
```

Se `ready` não citar `127.0.0.1:8281`, **pare** e rode `abort`. Se o `start` falhar, não abra o
cliente: registre o erro e não reutilize a pasta da sessão.

### 4.4 Conferir a lista antes de abrir o cliente

```powershell
node deprecated\tools\client\serverlist.mjs --print "C:\caminho\autorizado\client\serverlist.bin"
```

Esperado: a célula 0 do grupo 1 é uma URL de status e as células 1 e 2 do grupo 1 apontam para
`127.0.0.1`; outros grupos/canais continuam como estavam. Se houver canal antigo no grupo 1, a
adaptação foi errada: rode `abort` e comece de novo.

### 4.5 Executar a captura (operador, manualmente)

1. Abra o cliente 7662 **elevado**, no caminho autorizado, e pare na tela de seleção de servidor.
2. Grave um screenshot dessa tela com data/hora visível.
3. Selecione o grupo 1 e o canal 1 (`127.0.0.1`) e clique em `Conectar`.
4. Grave vídeo curto da tela desde o clique até o fim do handshake visível.
5. Quando a tela mudar de estado (personagem/mundo), marque o instante:

```powershell
& $cli mark handshake_end --session-dir $dir
```

6. Confira o estado vivo antes de fechar:

```powershell
& $cli status --session-dir $dir
```

Esperado: `state=` com cliente conectado, `c2s` e `s2c` maiores que zero, `records` maior que zero,
marcas contendo `capture_start` e `handshake_end`, e caminho de `events.jsonl`.

7. Feche o cliente e encerre a sessão:

```powershell
& $cli stop --session-dir $dir
```

O `stop` deve restaurar `serverlist.bin`/`sn.bin` do backup, gravar `capture.sha256` e `ficha.md`.
Se ele falhar ou não mostrar `restored=`:

```powershell
& $cli restore --session-dir $dir
```

A restauração é obrigatória: o cliente não pode ficar apontando para o loopback. Confira que os
hashes restaurados são iguais aos originais.

8. Valide o bruto:

```powershell
& $cli verify --session-dir $dir
```

**Critério de captura completa:** `complete=true`, `c2s>0`, `s2c>0`, marcas mínimas
`capture_start`, `client_connected`, `peer_connected`, `handshake_end` e `capture_stop`; o SHA-256 do
`capture.wydcap` confere com `capture.sha256`; e `client_changed=false`. Se qualquer item falhar, a
sessão é **registro**, não prova: preserve a ficha e o motivo, não edite o `.wydcap` e não crie golden.

### 4.6 Evidências esperadas na pasta da sessão

Fora do repositório, em `%LOCALAPPDATA%\WYD\capture\<sessão>\`:

| Caminho | O que prova |
|---|---|
| `capture.wydcap` | fluxo bruto dos dois sentidos, com marcas e `END` |
| `capture.sha256` | integridade do bruto fechado |
| `ficha.md` | build, hashes, operador, peer, caminhos, restauração e o que não foi medido |
| `events.jsonl` | eventos do ECAP, incluindo `ready`, marcas e fechamento |
| `cli-state.json` | peer, porta efêmera, controle, captura e adaptação usados |
| `originais\serverlist.bin`, `originais\sn.bin`, `originais\sha256.txt` | backup e hashes anteriores à adaptação |
| `tela-servidores.png` | estado da tela antes de conectar |
| `handshake.mp4` | sequência observada até o fim do handshake |
| `verify.txt` | saída literal de `verify`, com `complete`, `c2s`, `s2c` e marcas |
| `segunda-leitura.md` | parecer do QA, com hashes, data e assinatura |

Nada disso entra no git: binário, bruto e captura de tela são artefatos locais. O repositório recebe,
quando aceito, apenas o frame **anonimizado**, a ficha resumida e o ID do golden.

### 4.7 Segunda leitura (QA, independente)

O QA designado recebe uma cópia somente leitura da sessão e da ficha e **não** assiste à captura ao
vivo para "combinar" o resultado. Ele:

1. recomputa o SHA-256 de `capture.wydcap` e compara com `capture.sha256`;
2. roda `& $cli verify --session-dir <cópia-da-sessão>` e confere `complete=true`, `c2s>0`, `s2c>0`;
3. abre `events.jsonl` e confere as marcas e a ordem dos eventos;
4. compara `ficha.md` com o estado do cliente, build, operador, peer e restauração;
5. assiste ao vídeo/screenshot e registra o que é visível, sem completar o que não aparece;
6. escreve `segunda-leitura.md` com veredito **concorda**, **discorda** ou **inconclusivo**, os
   hashes conferidos, a data e a assinatura.

Discordância ou dúvida mantém a captura **inconclusiva**. Não se "corrige" a ficha para fazer a
segunda leitura concordar; repete-se a captura com uma sessão nova.

## 5. O que cada resposta do titular destrava

| Resposta | Captura A1 | Distribuição | Efeito nos bloqueios |
|---|---|---|---|
| Autoriza captura e segunda leitura, mas não distribuição | **pode começar**, com operador/QA e escopo registrados | não | Destrava a prova de fio; `LPRT-03` pode fechar após golden, `LPRT-06` continua |
| Autoriza a árvore inteira (escopo B) | **pode começar**, respeitando as condições | conforme os itens autorizados | Permite planejar distribuição; cada item ainda precisa de registro |
| Confirma só proveniência | **não começa** até a revisão jurídica dizer que a captura está coberta | não | Não destrava; registra a limitação |
| Condiciona | **só começa** se a condição for satisfeita e registrada | conforme a condição | Revisão jurídica decide; condição não atendida mantém bloqueio |
| Nega | **não começa** | não | Mantém `LPRT-03`/`LPRT-06` e `LCLI-05` bloqueados |
| Diz que não é o titular | **não começa**; redirecionar ao titular indicado | não | Reinicia a busca de titular; nada é presumido |
| Silêncio | **não começa** | não | Silêncio não é autorização; follow-up e escalada |

## 6. Critérios de parada

Pare a captura e registre o motivo, sem tentar "resolver" na hora, se:

- o cliente pedir conta, personagem, senha, PIN ou conexão com servidor real;
- aparecer tráfego de terceiro, produção ou dado pessoal no bruto;
- o `ready` não estiver em `127.0.0.1:8281`;
- `client_changed=true` ou o SHA-256 do cliente mudar durante a sessão;
- o backup estiver ausente, corrompido ou a restauração não conferir;
- o ECAP/peer falhar e `verify` sair com `complete=false`;
- o QA designado não puder fazer a segunda leitura.

Captura interrompida é resultado: preserve `ficha.md` e `events.jsonl`, não apague o motivo e não
transforme o bruto em golden.

## 7. Fechamento e rastreabilidade

| Issue | O que este pacote entrega | Quando fecha |
|---|---|---|
| #199 | minuta revisada, protocolo do pedido e resposta itemizada | só com a resposta registrada em `LCLI-05` |
| #321 | peer A1 e captura completa com segunda leitura | só após `complete=true` e QA assinar |
| #172–#181 | prova de fio que destrava as fatias do protocolo | só após golden anonimizado e catálogo |
| #118/#121, #158, #144, #294 | não são destravadas por este pacote | continuam com seus donos |

Este pacote **não** envia o pedido, **não** abre ticket, **não** executa a captura, **não** cria
golden e **não** promove página de `proposto` para `aceito`. Ele fecha apenas quando o dono registrar
o envio e a resposta, e quando o QA assinar a segunda leitura.
