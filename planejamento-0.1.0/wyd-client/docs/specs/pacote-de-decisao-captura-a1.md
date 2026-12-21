# Pacote de decisão — direitos do cliente 7662 e captura A1

> Pergunta: "o que já está decidido e o que falta cumprir para a captura A1 do cliente 7662 começar, e o que o operador faz quando ela for executada?"
> Público: dono do produto, revisão jurídica, operador da captura e QA da segunda leitura
> Dono: equipe do `wyd-client` (pacote); autorização de direitos por Lucas Cantarelli; captura A1 por `wyd-server`/QA
> Base: [`pedido-ao-titular.md`](pedido-ao-titular.md); [`roteiro-manual-de-captura-a1.md`](../planos/roteiro-manual-de-captura-a1.md); [`endpoint-de-captura.md`](../../../wyd-server/docs/specs/endpoint-de-captura.md); [`como-capturar.md`](../../../../wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md); `wyd-client/lacunas.md` `LCLI-03`/`LCLI-04`/`LCLI-05`; [`registro-do-cliente.md`](../../registro-do-cliente.md) §7.1–§7.3; `crates/wyd-server/src/adaptador/captura/{peer,ecap}/mod.rs`; `crates/wyd-protocol/src/payload/autenticacao.rs`; `wyd-client/tools/src/contas.rs`
> Revisado em: 2026-12-21 (capturas reais de 2026-12-20/21 medidas; nenhuma aceita)

**Estado:** proposto (2026-12-04; §3.1 em 2026-12-19) — **pacote escrito; pedido encerrado; capturas
reais executadas em 2026-12-20/21 (F-login, F-personagem, F-cena e A1 completa; `registro-do-cliente.md`
§7.3); nenhuma aceita: falta segunda leitura independente e anonimização.** Este documento não substitui
o roteiro: ele amarra a decisão de uso à sequência operacional e define o que conta como evidência antes
de qualquer execução.

**Atualização de 2026-12-04:** o dono declarou o uso técnico do cliente 7662 **autorizado**, sem pedido
formal, e a #199 foi fechada como decisão de uso — **não** como evidência documental do titular. A minuta
abaixo fica arquivada e **não deve ser enviada**. A captura pode ser preparada e foi executada em
2026-12-20/21, mas nenhuma foi aceita; a distribuição de conteúdo do cliente continua congelada.

**Recomendação:** **preparar a captura A1** com operador nomeado e QA independente, usando o runbook
§4 depois de cumprir os pré-requisitos de §4.1. Não há pedido a enviar; a autorização registrada é a
decisão do dono. `LPRT-03`/`LPRT-06` só fecham com captura completa, segunda leitura e golden.

## 1. Sequência recomendada

```text
1. Dono autoriza o uso técnico e encerra o pedido formal (feito em 2026-12-04).
2. Minuta e pacote do pedido ficam arquivados; nenhum ticket é aberto.
3. Dono prepara a entrada da opção A e agenda operador e QA designado; o QA não pode ser quem captura.
4. Operador executa A1 (§4), o `stop`/`verify` e entrega os artefatos.
5. QA faz a segunda leitura; só então o frame anonimizado pode virar golden.
6. Distribuição de conteúdo continua congelada e exige decisão separada.
```

A captura **não começa** enquanto faltar qualquer pré-requisito verificável de §4.1.

## 2. Minuta do pedido formal — cliente 7662 (registro histórico)

Esta minuta ficou arquivada como registro histórico e **não deve ser enviada** pelo dono nem pelo
agente. Ela preserva o escopo **B — árvore inteira** já decidido em 2026-11-23; a captura A1 é o uso
prioritário dentro do pedido, não uma redução silenciosa do escopo. O pedido não afirma titularidade,
não interpreta a resposta e não considera silêncio como autorização.

**Assunto:** Proveniência e autorização escrita — cliente WYD2 / With Your Destiny (build 7662)

> Prezados,
>
> O projeto WYD 0.1.0 é uma reimplementação independente em fase de planejamento. Mantemos uma cópia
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

### 2.1 Campos do pedido — registro histórico (não preencher)

| Campo | Regra |
|---|---|
| Remetente e assinatura | nome, cargo e vínculo com o projeto; o agente não preenche |
| Destinatário | titular ou representante confirmado pela revisão jurídica; a rota provisória existente é indício, não prova |
| Canal | suporte com pedido de encaminhamento ao jurídico, salvo canal contratual indicado pela revisão |
| Anexo técnico | somente inventário de metadados (caminho, tamanho e SHA-256); nenhum arquivo do cliente |
| Data e protocolo | data do envio e número do ticket, preservados no registro de `LCLI-05` |
| Revisão jurídica | quem revisou a minuta, quando e com quais alterações |

### 2.2 O que a resposta precisaria conter — registro histórico

| Item | Conteúdo mínimo |
|---|---|
| Proveniência | origem de cada classe/item e se o signatário age em nome próprio ou de terceiro |
| Autorização | sim, não ou condicionada; operações cobertas (reproduzir, modificar, redistribuir) |
| Escopo | itens/classes, canais, territórios, prazo e revogação |
| Captura A1 | autorização expressa para captura de interoperabilidade, retenção local e segunda leitura |
| Terceiros | quem mais precisa autorizar e como contatar |
| Evidência | documento ou ticket integral, com protocolo, data e identificação do signatário |
| Condições | qualquer obrigação de atribuição, aviso ou restrição que o projeto deva cumprir |

## 3. Decisões do dono registradas

> **Não execute esta tabela:** o pedido foi encerrado e o uso técnico foi autorizado em 2026-12-04. A
tabela abaixo é registro histórico da cadeia que levou à decisão.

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
de uso e a captura pode ser preparada, atendidos os pré-requisitos de §4.1.

### 3.1 Decisão da entrada da captura A1 — opção A (2026-12-19)

**Estado:** decidida pelo dono — **opção A** (conta de teste em peer que responda ao CPSock), com
**exceção local para a credencial** autorizada em 2026-12-20; executada com o `wyd-server` local como
peer. O bruto com credencial sintética fica restrito a `%LOCALAPPDATA%\WYD\capture` e
`%LOCALAPPDATA%\WYD\capture-a1`, fora do repositório; não é versionado, compartilhado nem promovido a
golden sem a segunda leitura e a anonimização do `wyd-protocol` (`como-capturar.md` §8). As sessões
medidas em 2026-12-20/21 estão em `registro-do-cliente.md` §7.3.

**Decisão do dono.** O cliente 7662 só abre o CPSock depois do envio do login (`V`, registro §7.1–§7.2;
guias §19.5). Fica registrada a escolha da **opção A — conta de teste em peer que responda ao CPSock**;
a opção B (credencial sintética sem gravar senha/PIN) não foi escolhida. A comparação abaixo fica como
registro da decisão (`como-capturar.md` §8; `LPRT-10`).

**Decisão de 2026-12-20 (exceção local da credencial).** Para destravar a execução, o dono autorizou
usar a conta sintética de teste local e gravar login, senha e PIN apenas no bruto em
`%LOCALAPPDATA%\WYD\capture`, fora do repositório. O bruto não é versionado nem compartilhado. A regra
de `como-capturar.md` §8 continua valendo para o repositório, para artefatos publicados e para golden;
a captura local com credencial sintética é registro de trabalho, não prova aceita.

**Dono da decisão:** Lucas Cantarelli (dono do produto); a regra de captura é do dono do `wyd-protocol`
(`como-capturar.md` §8); o `wyd-client` registra. A autorização de uso de 2026-12-04 (`LCLI-05`) não é
reaberta aqui; a distribuição de conteúdo segue congelada.

**Fatos medidos que limitam a escolha (`V`):**

| Fato | Evidência |
|---|---|
| O cliente abre o TCP só depois do login; a tela de Login sem login enviado não abriu conexão (`c2s=0`, `s2c=0`) | `registro-do-cliente.md` §7.1–§7.2; `guias-de-captura.md` §19.5 |
| O `wyd-peer-a1` atual responde ao primeiro `HEADER` com um `HEADER` de 12 B (resposta `H`) e não valida conta, senha, PIN nem personagem. A CLI aceita `--peer` loopback externo; o `wyd-server` local já implementa login CPSock, seleção e entrada em cena com PostgreSQL; `contas` gera/confere `contas.seed`/`contas.dev` do `.env` sem imprimir senha/PIN, e o CPSock valida PIN com `AccountSecure` (`0x0FDE`) desde 2026-12-20 | `crates/wyd-server/src/adaptador/captura/peer/mod.rs`; `endpoint-de-captura.md` §6.1 e §9.2; `wyd-0.1.0.md` §1.1; `roteiro-manual-de-captura-a1.md` §4 e §12.2–§12.5; `wyd-client/tools/src/contas.rs` |
| O `ECAP` é transparente, não interpreta nem filtra frames e grava todo `DATA` dos dois sentidos; captura completa exige primeiro `DATA` com `offset=0`, `seq`/`offset` contínuos e `verify` exit 0. O modelo `AccountLogin` carrega conta e senha; se o primeiro frame do cliente é o login, isso é `H` até a captura | `endpoint-de-captura.md` §4 e §7; `crates/wyd-server/src/adaptador/captura/ecap/mod.rs`; `crates/wyd-protocol/src/payload/autenticacao.rs`; `roteiro-manual-de-captura-a1.md` §12.5 |
| `como-capturar.md` §8 proíbe capturar senha, PIN, token ou credencial mesmo dentro de frame, manda descartar a captura inteira e não permite remover o campo e seguir | [`como-capturar.md`](../../../../wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md) §8 |

**Comparação das opções (registro da decisão):**

| Critério | A — conta de teste em peer que responda ao CPSock (escolhida) | B — credencial sintética sem gravar senha/PIN (não escolhida) |
|---|---|---|
| Peer necessário | `wyd-server` local (PostgreSQL, migrações, seeds e contas) atrás do `ECAP` com `--peer`, ou validar conta no peer (mudança em `wyd-server`); o `wyd-peer-a1` atual não valida conta | `wyd-peer-a1` atual, que responde ao primeiro `HEADER` e não precisa de conta; falta confirmar (`H`) se a resposta `H` leva a tela ao `handshake_end` |
| Conta e segredo | Conta de teste dedicada e sintética no banco/seed local, com senha/PIN descartáveis e fora do repositório; operador digita login, senha e PIN; nada disso entra em ficha, log, captura de tela ou vídeo | Credencial sintética descartável, que não existe em conta real nem no `.env`; operador digita login, senha e PIN; nada disso entra em ficha, log, captura de tela ou vídeo |
| Regra de credencial e aprovação | Exige decisão escrita sobre a credencial no bruto: o `ECAP` gravaria os bytes do login e `como-capturar.md` §8 proíbe credencial no bruto; sem exceção/ajuste, A não fecha o critério de prova | Exige aprovação escrita do dono do produto e do `wyd-protocol` para a sessão e para a exceção/ajuste à regra de `como-capturar.md` §8; definir se "sem gravar" vale para o bruto ou só para o artefato |
| Mudança necessária | Reaproveita login, `--peer` e `contas` do `wyd-server`; o ambiente PostgreSQL/seeds/contas precisa ser preparado. Se estender o `wyd-peer-a1`, exige mudança e testes em `wyd-server` | O `ECAP`/CLI atuais não filtram nem omitem o login; é preciso definir e implementar (ou aprovar procedimento para) não gravar senha/PIN e descartar os frames de login antes do artefato, com mudança em spec/código/testes se necessário |
| Efeito na prova A1 | Preserva o bruto desde o primeiro byte gravado pelo `ECAP`; pode trazer frames além do handshake do servidor local, a controlar por `handshake_end`/`stop` | Se os frames de login forem omitidos/redigidos, o primeiro `DATA` e a contiguidade podem deixar de valer como estão; o dono do protocolo precisa decidir se A1 ainda prova "desde o primeiro byte" e registrar a limitação do `verify`/hash |
| Custo operacional | Maior: subir PostgreSQL/seeds, preparar contas e `WYD_SERVER_*`/`WYD_DB_URL_GAME` locais, ligar o peer e passar `--peer` ao `ECAP`; sem rota de produção | Menor em infraestrutura: sem banco, sem conta e com o peer mínimo; maior em mudança de ferramenta/política e em risco de aceitação do golden |

**O que cada opção exige:**

- **A:** (1) peer local que aceite login: `wyd-server` local com PostgreSQL, migrações, seeds e canais
  atrás do `ECAP` via `--peer`, ou validação de conta no peer com mudança em `wyd-server`; (2) conta de
  teste dedicada e sintética, fora do repositório, com senha/PIN descartáveis e nunca registrados;
  (3) decisão escrita e procedimento/mecanismo para que a credencial do login não fique em artefato
  (o `ECAP` gravaria esses bytes); (4) confirmar em sessão (`H`) que o login leva ao `handshake_end` e a
  A1 completa; (5) operador nomeado, QA independente, host isolado, backup/restauração, porta 8281
  livre, ficha datada, `verify` exit 0, `client_changed=false` e segunda leitura.

- **B:** (1) aprovação escrita do dono do produto e do `wyd-protocol` para a sessão com credencial sintética e
  para a exceção/ajuste a `como-capturar.md` §8, com a redação da regra e as condições; (2) credencial
  sintética descartável, fora de conta real e do `.env`, nunca registrada, com tela mascarada;
  (3) definir se "sem gravar" vale para o bruto ou para o artefato e quem garante isso; hoje o `ECAP`
  grava todos os bytes e não filtra; (4) se os frames de login forem omitidos/redigidos, acordar com o
  `wyd-protocol` como A1 continua válida apesar do primeiro `DATA`/contiguidade do `verify`, registrar
  a limitação e atualizar spec/código/testes; (5) confirmar (`H`) que o `wyd-peer-a1` atual leva ao
  `handshake_end`; (6) os mesmos requisitos operacionais de A.

**Medido em 2026-12-21 (`V`):** o login contra o `wyd-server` local levou o cliente 7662 à tela de PIN,
com `handshake_end` marcado e captura A1 completa (`a1-7662-2026-12-21-01`, `complete=true`,
`verify` exit 0, c2s=132, s2c=2008; `registro-do-cliente.md` §7.3), parando na tela do PIN. **Segue sem
medição aceita (`H`):** como a credencial sintética do `AccountLogin` será mantida fora do artefato
publicado/`tests/golden/` e a segunda leitura independente que transforma a captura em golden. O
`wyd-peer-a1` mínimo continua sem validar conta; a A1 executada usou `--peer` externo apontando para o
`wyd-server` local.

## 4. Runbook do operador — captura A1 e segunda leitura

Este é um checklist para executar **depois da decisão de uso de 2026-12-04 (`LCLI-05`), com a opção A
de §3.1 e os pré-requisitos abaixo atendidos**. O pedido ao titular foi arquivado e não enviado; não se
exige resposta do titular. A decisão de uso não autoriza distribuição de conteúdo. Não execute a
captura para "ver se funciona": uma sessão sem operador nomeado, QA designado e os demais
pré-requisitos não produz evidência válida.

### 4.1 Pré-requisitos verificáveis

| Item | Verificação | Se falhar |
|---|---|---|
| Autorização aplicável | decisão de uso do dono registrada em 2026-12-04 (`LCLI-05`); pedido ao titular arquivado e não enviado, sem resposta do titular exigida | **Pare**; não abra o cliente sem a decisão registrada |
| Entrada da A1 (opção A) | peer local que aceite login e conta de teste sintética, fora do repositório; o `wyd-peer-a1` atual não valida conta e não atende à opção A sem mudança | **Pare**; prepare o peer validador e a conta antes de abrir o cliente |
| Credencial no bruto | exceção local de 2026-12-20 registrada em §3.1: credencial sintética só no bruto local fora do repositório; nunca versionar nem publicar | **Pare**; sem a decisão, não digite credencial |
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
$ecap = Join-Path $repo "target\debug\wyd-capture-endpoint.exe"
$cli  = Join-Path $repo "target\debug\wyd-captura.exe"
$dir  = Join-Path $raiz $sessao
```

Compile o ECAP, o `wyd-server` local (peer que aceita login) e a CLI antes de iniciar:

```powershell
cargo build --manifest-path crates\wyd-server\Cargo.toml --bin wyd-capture-endpoint --bin wyd-server
cargo build --manifest-path wyd-client\tools\Cargo.toml
Get-FileHash $ecap, $cli -Algorithm SHA256
```

A opção A exige peer local que aceite login; o `wyd-peer-a1` atual não valida conta. Prepare o
`wyd-server` local com PostgreSQL, migrações, seeds e conta de teste sintética conforme o
[`roteiro-manual-de-captura-a1.md`](../planos/roteiro-manual-de-captura-a1.md) §12.2–§12.3, e suba um
canal antes do `start`. O `start` mede o SHA-256 e o tamanho do cliente **antes** de abrir a sessão e
grava o backup. Não inicie o cliente antes do evento `ready`.

### 4.3 Iniciar a sessão

```powershell
& $cli start --scenario A1 `
  --client "C:\caminho\autorizado\client\WYD.exe" `
  --client-dir "C:\caminho\autorizado\client" `
  --adapter serverlist-7662 `
  --listen 127.0.0.1:8281 `
  --peer 127.0.0.1:<porta-do-peer-A> `
  --capture-root $raiz --session-id $sessao `
  --ecap $ecap --operator "NOME-DO-OPERADOR"
```

A opção A usa `--peer` para apontar o peer local que aceite login (por exemplo, o CPSock de um canal
do `wyd-server` local preparado em §4.2). Com `--peer`, o `start` **não** sobe o `wyd-peer-a1` e não
imprime `peer_started`; a porta do peer precisa estar escutando em loopback antes do `start`. Não use
`--peer` para apontar um peer que você não verificou; `--peer-bin` só serve para um peer local que
aceite login.

**Saídas esperadas, nesta ordem:**

```text
{"event":"adapted",...}          # só com --adapter
{"event":"ready","listen":"127.0.0.1:8281",...}
{"event":"started","pid":<pid>,...}
```

Se `ready` não citar `127.0.0.1:8281`, **pare** e rode `abort`. Se o `start` falhar, não abra o
cliente: registre o erro e não reutilize a pasta da sessão.

### 4.4 Conferir a lista antes de abrir o cliente

```powershell
node acervo de referência do jogo\tools\client\serverlist.mjs --print "C:\caminho\autorizado\client\serverlist.bin"
```

Esperado: a célula 0 do grupo 1 é uma URL de status e as células 1 e 2 do grupo 1 apontam para
`127.0.0.1`; outros grupos/canais continuam como estavam. Se houver canal antigo no grupo 1, a
adaptação foi errada: rode `abort` e comece de novo.

### 4.5 Executar a captura (operador, manualmente)

> **Credencial da opção A:** a exceção local de 2026-12-20 (§3.1) permite digitar login, senha e PIN da
> conta sintética para gerar o bruto local em `%LOCALAPPDATA%\WYD\capture`; não copie credencial para
> ficha, log, screenshot, vídeo ou repositório.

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

### 4.8 Modelo copiável de `segunda-leitura.md`

O bloco abaixo é o conteúdo mínimo do parecer do QA. Copie-o para a pasta da sessão, fora do
repositório, com o nome `segunda-leitura.md`; não altere o `.wydcap` nem os arquivos de `originais/`.
Na `ficha.md`, o QA só preenche o bloco de segunda leitura, sem reescrever os campos gerados pelo
operador. Nenhum campo está preenchido: a captura não foi executada.

````markdown
# Segunda leitura — captura A1

> Parecer do QA designado. O arquivo fica na pasta da sessão, fora do repositório.
> A leitura usa uma cópia de trabalho: bruto e originais somente leitura; o QA só preenche o bloco de
> segunda leitura da ficha.

## 1. Identificação

| Campo | Valor |
|---|---|
| Sessão (`session_id`) | `<session_id>` |
| Cenário | `A1` |
| Data e hora da captura (UTC) | `<AAAA-MM-DDTHH:MM:SSZ>` |
| Operador que capturou | `<nome do operador>` |
| QA que faz a segunda leitura | `<nome do QA>` |
| QA é diferente do operador? | `sim` |
| Build | `7662` |
| `WYD.exe` SHA-256 (ficha, antes) | `<64 hex>` |
| `WYD.exe` SHA-256 (ficha, depois) | `<64 hex>` |
| `client_changed` | `false` |
| Cópia de trabalho (bruto/originais somente leitura) | `<caminho fora do repositório>` |

## 2. Hashes conferidos

| Evidência | SHA-256 medido pelo QA | Hash declarado | Confere? |
|---|---|---|---|
| `capture.wydcap` | `<64 hex>` | `capture.sha256`: `<64 hex>` | `sim` |
| `originais/serverlist.bin` (backup) | `<64 hex>` | `originais/sha256.txt`: `<64 hex>` | `sim` |
| `originais/sn.bin` (backup) | `<64 hex>` | `originais/sha256.txt`: `<64 hex>` | `sim` |
| `WYD.exe` (se acessível) | `<64 hex ou não auditável>` | `ficha.md` (antes/depois): `<64 hex antes> / <64 hex depois>` | `sim / não auditável` |

## 3. `verify` e marcas

| Item | Valor observado |
|---|---|
| `complete` | `true` |
| `reason` | `<motivo registrado no END>` |
| `records` | `<n>` |
| `c2s` | `<n>` |
| `s2c` | `<n>` |
| `marks` | `capture_start, client_connected, peer_connected, handshake_end, capture_stop` |
| `timeout` / `error` / `E_SECURITY` | `ausente` |
| Saída de `verify` | exit `0` |

## 4. O que o QA refez

- [ ] Recomputou o SHA-256 do `capture.wydcap` e comparou com `capture.sha256`.
- [ ] Executou `verify` na cópia e confirmou `complete=true`, `c2s>0`, `s2c>0` e as marcas acima.
- [ ] Conferiu `events.jsonl` (`ready`, `marked`, `closed`) e a ordem das marcas.
- [ ] Comparou `ficha.md` com build, operador, peer, escuta `127.0.0.1:8281`, bruto e restauração.
- [ ] Conferiu os backups `originais/serverlist.bin` e `originais/sn.bin` contra `originais/sha256.txt`
      e a linha `restored=` da ficha; se o cliente estiver acessível, conferiu também os arquivos atuais.
- [ ] Assistiu ao vídeo/screenshot e registrou o estado visível no `handshake_end`, sem completar o que
      não aparece.
- [ ] Registrou abaixo o que foi medido e o que **não** foi medido.

## 5. Divergências e limites

| Item | Declarado na ficha | Medido pelo QA | Efeito |
|---|---|---|---|
| `<item>` | `<valor>` | `<valor>` | `<nenhum / inconclusivo / discorda>` |

Se não houver divergência, escreva `nenhuma` e explique o que foi conferido.

O que **não** foi medido (liste sem inferir):

- `<item>`: `<por que não foi possível medir>`
- `<item>`: `<...>`

## 6. Veredito

- [ ] **concorda** — a captura e a ficha são coerentes e a evidência está íntegra.
- [ ] **discorda** — há divergência reproduzível; a captura não vira golden.
- [ ] **inconclusivo** — falta artefato, leitura ambígua ou impossibilidade de conferir.

Justificativa objetiva:

```text
<o que sustenta o veredito, em uma ou duas frases; não escrever conclusão de protocolo>
```

Consequência: `LPRT-03` fechou em 2026-12-16 como decisão de escopo/registro; as capturas reais foram
executadas em 2026-12-20/21 (A1 completa em 2026-12-21; `registro-do-cliente.md` §7.3), mas o golden
anonimizado e sua aceitação no catálogo seguem pendentes da segunda leitura independente e da
anonimização. O veredito **concorda** é pré-condição para o golden, não fecha a lacuna sozinho.

## 7. Independência e assinatura

Declaro que não participei da captura, não combinei o resultado com o operador e trabalhei sobre a
cópia indicada acima, com bruto e originais somente leitura.

| Campo | Valor |
|---|---|
| Nome completo do QA | `<nome>` |
| Papel | QA designado (não operador) |
| Data e hora da assinatura (UTC) | `<AAAA-MM-DDTHH:MM:SSZ>` |
| Assinatura nominal | `__________________________` |

A assinatura é nominal, com nome, papel e data; o projeto não usa assinatura criptográfica neste
artefato. Depois de assinar, calcule o SHA-256 deste arquivo e registre-o na ficha, no campo da
segunda leitura, fora do próprio parecer.
````

### 4.9 Checklist de evidências da A1 — QA

O checklist é executado **depois** de a captura terminar e **antes** de qualquer golden. Se um item
falhar, o parecer é `discorda` ou `inconclusivo`; não se corrige a ficha para acompanhar o resultado.

#### A. Pré-condições

- [ ] O QA é uma pessoa diferente do operador e não assistiu à captura ao vivo para combinar o
      resultado (`LCLI-03`/`LPRT-10`).
- [ ] A sessão foi copiada para uma pasta de trabalho; bruto e originais são somente leitura; o QA só
      grava `segunda-leitura.md` e o bloco de segunda leitura da ficha.
- [ ] Existem `ficha.md`, `capture.wydcap`, `capture.sha256`, `events.jsonl`, `cli-state.json`,
      `originais/sha256.txt`, `verify.txt`, screenshot e vídeo. Se `verify.txt` faltar, o QA executa
      `verify` na cópia e anexa a saída ao parecer, sem alterar o bruto.
- [ ] A ficha identifica a build 7662 e o hash do `WYD.exe` é o mesmo antes e depois;
      `client_changed=false`. Se o executável estiver acessível, o QA recomputa o hash; se não, registra
      a conferência documental e a fonte do hash-alvo (`registro-do-cliente.md`/`LPRT-09`).
- [ ] O `ready` registrado aponta para `127.0.0.1:8281`; o `cli-state.json` registra o peer local e,
      quando o `start` o iniciou, `peer_spawned`/`peer_pid`. Se o peer foi passado por override, o QA
      confirma que o endereço é loopback e que ele foi iniciado fora da sessão.

#### B. Integridade dos arquivos

- [ ] O SHA-256 de `capture.wydcap` é igual ao conteúdo de `capture.sha256`.
- [ ] Os SHA-256 dos backups `originais/serverlist.bin` e `originais/sn.bin` são iguais aos de
      `originais/sha256.txt`, e a ficha registra `restored=` com os mesmos valores. Se o cliente estiver
      acessível, os arquivos atuais também foram conferidos.
- [ ] O SHA-256 de `WYD.exe` (antes e depois) é igual ao da ficha e não mudou durante a sessão. Se o
      executável não estiver na cópia, registre a conferência documental e a fonte do alvo; não invente
      um recálculo.
- [ ] `events.jsonl` contém `ready`, `marked` e `closed`, e a ordem é compatível com `ficha.md`.
- [ ] `verify.txt` é a saída literal de `verify`, não uma reconstrução manual.
- [ ] O hash de `segunda-leitura.md` foi calculado **depois** da assinatura e registrado na ficha, no
      campo da segunda leitura.

#### C. Captura completa

- [ ] `complete=true` no `END` e na saída de `verify`.
- [ ] `c2s>0` e `s2c>0`; os valores batem com `ficha.md`.
- [ ] `records>0`; `seq` e offsets foram validados pelo `verify` (CRC, `END` e `sha256_prefix`).
- [ ] As marcas contêm `capture_start`, `client_connected`, `peer_connected`, `handshake_end` e
      `capture_stop`, nesta ordem relativa.
- [ ] Não há `timeout`, `error` nem `E_SECURITY` não tratado que invalide a sessão.
- [ ] `verify` retornou exit `0` na cópia somente leitura.

#### D. Coerência com a ficha e a tela

- [ ] Sessão, cenário `A1`, operador, build, peer e escuta conferem com `ficha.md`.
- [ ] `records`, `c2s`, `s2c`, `reason` e marcas conferem com a ficha.
- [ ] A restauração automática está registrada e os originais voltaram; o cliente não ficou no loopback.
- [ ] O vídeo/screenshot mostra o fim do handshake no mesmo intervalo do `handshake_end`.
- [ ] O que não aparece na tela ou no bruto foi registrado como **não medido**, sem inferência.

#### E. Veredito e assinatura

- [ ] O veredito é exatamente `concorda`, `discorda` ou `inconclusivo`; não existe “concorda com
      ressalva” que vire golden.
- [ ] `concorda` só foi marcado com todos os itens de A–D verdes; qualquer falha levou a `discorda` ou
      `inconclusivo`.
- [ ] A justificativa descreve o que foi refeito e as divergências, sem afirmar byte ou conclusão de
      protocolo que o QA não conseguiu provar.
- [ ] Nome do QA, papel, data UTC e assinatura nominal estão preenchidos; quem capturou não assinou.
- [ ] O SHA-256 do parecer assinado foi registrado na ficha, no campo da segunda leitura.
- [ ] Nenhum golden, ID `G-<familia>-<nn>` ou frame anonimizado foi criado antes do veredito.

#### F. Reprovação imediata

O QA para e registra o motivo, sem tentar “consertar” a captura, se:

- o hash do bruto não confere com `capture.sha256`;
- falta `handshake_end`, um dos sentidos está vazio ou `complete=false`;
- o cliente mudou de hash ou a restauração não voltou aos originais;
- o operador e o QA são a mesma pessoa;
- o bruto ou a ficha contém credencial, dado de terceiro ou conteúdo de produção;
- o parecer precisaria de um byte que não está no bruto ou na tela.

## 5. Pedido ao titular — registro histórico (arquivado)

O pedido de `Q-IP-1`/`Q-IP-2` foi encerrado em 2026-12-04, sem envio e sem resposta do titular. A
decisão de uso registrada é a autorização aplicável (`LCLI-05`) e não autoriza distribuição de
conteúdo. A tabela de respostas possíveis do titular não se aplica mais; o histórico do pedido fica em
[`pedido-ao-titular.md`](pedido-ao-titular.md).

## 6. Critérios de parada

Pare a captura e registre o motivo, sem tentar "resolver" na hora, se:

- o cliente pedir conta, senha ou PIN fora da conta de teste sintética da opção A, ou pedir conexão
  com servidor real;
- aparecer credencial no bruto/artefato fora do procedimento registrado em §4.1;
- aparecer tráfego de terceiro, produção ou dado pessoal no bruto;
- o `ready` não estiver em `127.0.0.1:8281`;
- `client_changed=true` ou o SHA-256 do cliente mudar durante a sessão;
- o backup estiver ausente, corrompido ou a restauração não conferir;
- o ECAP/peer falhar e `verify` sair com `complete=false`;
- o QA designado não puder fazer a segunda leitura.

Captura interrompida é resultado: preserve `ficha.md` e `events.jsonl`, não apague o motivo e não
transforme o bruto em golden.

## 7. Fechamento e rastreabilidade

A #199 está fechada desde 2026-12-04 por decisão de uso (`LCLI-05`), sem pedido nem resposta do
titular; a linha dela é registro histórico. As demais linhas registram pendências e destravamentos
atuais.

| Issue | O que este pacote entrega | Situação |
|---|---|---|
| #199 | registro histórico: pedido arquivado e decisão de uso registrada | **fechada em 2026-12-04** por decisão de uso, sem evidência documental do titular |
| #321 | peer A1 e captura completa com segunda leitura | aberta; `complete=true` obtido em 2026-12-21 (`a1-7662-2026-12-21-01`), falta QA assinar a segunda leitura e fechar o golden |
| #172–#181 | prova de fio que destrava as fatias do protocolo | aberta; fecha só após golden anonimizado e catálogo |
| #118/#121, #158, #144, #294 | não são destravadas por este pacote | continuam com seus donos |

Este pacote **não** envia o pedido, **não** abre ticket, **não** executa a captura, **não** cria
golden e **não** promove página de `proposto` para `aceito`. A #199 é registro histórico; a captura
segue condicionada aos pré-requisitos de §4.1 e à segunda leitura do QA.
