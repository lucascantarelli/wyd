# `wyd-client` — registro medido do cliente local

> Pergunta: "o que já foi medido do cliente real, com que comando e o que essa medição **não** prova?"
> Público: pesquisa (RE), arquitetura e QA
> Dono: equipe do `wyd-client`
> Base: `LPRT-10` (processo de captura), `goldens/como-capturar.md` (procedimento)
> Revisado em: 2026-12-21 (seção 7.3: capturas reais medidas — A1 incompleta e completa, F-login/F-personagem/F-cena —, validação visual local do personagem inicial em 7.3.3, fechamento das lacunas de conteúdo em 7.3.4, passo autoritativo no mapa real em 7.3.5, validação das demais classes e de personagem criado pelo CPSock em 7.3.6 e investigação das teclas RIGHT/D sem Action em 7.3.7; nenhuma captura aceita, sem segunda leitura independente)

**Estado:** registro medido (`V`), 2026-11-22. Substitui qualquer estimativa anterior de tamanho,
contagem ou build. **Não** é captura de protocolo: não há um byte de tráfego aqui.

## 1. Regras deste registro

1. Só entra número que sai de comando, com data. Número sem comando é `H` e vira lacuna.
2. **Nenhum dado de jogador**: conta, personagem, nome, IP, chat ou configuração pessoal não são
   lidos nem gravados.
3. **Nenhum conteúdo do cliente no git**: a árvore é ignorada e este registro guarda metadados
   (contagem, tamanho, hash), não arquivo. Ignorar é salvaguarda, não conclusão sobre titularidade:
   o que pode ser publicado ou redistribuído foi decidido na `LCLI-05`
   (`docs/specs/propriedade-intelectual-e-distribuicao.md`): uso técnico autorizado em 2026-12-04,
   distribuição de conteúdo congelada.
4. Não se afirma comportamento do jogo a partir de nome de arquivo. Extensão e pasta são indício,
   não prova (`AGENTS.md` §3).

## 2. Ambiente medido

| Item | Valor |
|---|---|
| Sistema | Windows, estação de desenvolvimento do dono |
| Raiz local | `wyd-client/files/` (ignorada pelo git) |
| Versionado no git | 7 arquivos versionados e `src/contas.rs` novo no working tree, todos da CLI em `wyd-client/tools/` (`Cargo.toml`, 5 em `src/` no estado atual, 1 em `tests/` e `.gitkeep`); nenhum arquivo do cliente (`V`, 2026-12-19) |
| Data da medição | 2026-11-22 |

## 3. Totais

| Medida | Valor | Comando |
|---|---:|---|
| Arquivos | 7.147 | `find wyd-client/files -type f \| wc -l` |
| Tamanho da árvore | 567 MB | `du -sh wyd-client/files` |
| Pacote compactado | 192.652.447 bytes | `ls -l wyd-client/files/client.zip` |

O inventário item a item, com caminho relativo, tamanho e `sha256`, está em
[`docs/specs/inventario-da-arvore.md`](docs/specs/inventario-da-arvore.md); o total lógico exato é
576.124.039 bytes e `du -sh` continua 567 MB.

## 4. Identidade dos binários

| Arquivo | Bytes | Data de modificação | SHA-256 |
|---|---:|---|---|
| `client/WYD.exe` | 2.347.008 | 2026-06-22 09:18 | `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8` |
| `client/WYDLauncher.exe` | 13.271.552 | 2026-11-11 22:26 | `4c1d3ff59d5b080eb4759daa0141b3e8ce13fde5798876a4c7d00a86d4a2cd3e` |
| `client/Mesh/halfframe.exe` | 176.182 | 2026-06-22 09:18 | não medido (auxiliar de malha) |
| `client.zip` | 192.652.447 | 2026-11-11 20:55 | `cd06047525b1f9b3cbcafb4d15f970a4ab2f5e0136c64f93f4373749c3975471` |

Comando: `sha256sum wyd-client/files/client.zip wyd-client/files/client/WYD.exe`.
O hash de `WYD.exe` é a identidade do build-alvo desde 2026-11-23 (`Q-PRT-1`/`LPRT-09`, opção A: cliente
7662 com versão e SHA-256 completos). Era candidato até a decisão; a medição não escolhe o alvo.

## 5. Distribuição por extensão (top 20)

| Extensão | Arquivos | Extensão | Arquivos |
|---|---:|---|---:|
| `wys` | 2.601 | `dat` | 117 |
| `msa` | 1.745 | `trn` | 104 |
| `msh` | 903 | `bin` | 95 |
| `ani` | 776 | `bon` | 81 |
| `wav` | 350 | `txt` | 54 |
| `wyt` | 261 | `mp3` | 13 |
| | | `dll` | 9 |
| | | `bmp` | 7 |
| | | `exe` | 3 |

Comando:

```bash
find wyd-client/files -type f | awk -F. '{n=NF>1?tolower($NF):"(sem)"; c[n]++} END{for(k in c) print c[k], k}' | sort -rn
```

## 5.1 Lista fechada do patch da 0.1.0 (`LCLI-02`, 2026-11-25)

`LCLI-02` fechou em 2026-11-25 pela opção A do bloco de decisão: **dados + launcher próprio**, sem
binário de terceiro. A tabela abaixo é a entrada do manifesto do patch
(`planejamento-0.1.0/wyd-launcher/docs/specs/patch-1.0.0.json`, formato do `ADR-LCH-0001`); cada linha
foi medida nesta máquina em 2026-11-25 com `sha256sum`. A tabela é declarada **antes** do bloco de
comando de §5 porque é ela que fixa o conteúdo do patch; o comando de §5 continua sendo o da
distribuição por extensão.

| # | Caminho no cliente | Papel | Origem | Bytes | `sha256` medido |
|---|---|---|---|---:|---|
| 1 | `client/UI/strdef.bin` | tabela de strings binária | terceiro (base medida) | 255.992 | `26a6140b9a31258b018e17c53ca47df17c532e3ae362d73ba6c764d38686a81f` |
| 2 | `client/UI/strdef.txt` | tabela de strings legível | terceiro (base medida) | 56.792 | `295cab75ab23f371d28d1bd2a2a462098d1cc8244e819b4e3f8fd684b31ba347` |
| 3 | `client/UI/UI_strdef.bin` | tabela de strings da UI | terceiro (base medida) | 56.324 | `af5f22b80ee4333dd52b603eb48cf84477e7e830b1a790727709e4e8fcdbdb89` |

**O que o patch entrega.** Os três arquivos byte a byte: o patch da `0.1.0` fixa a base de tabelas
contra a qual o servidor foi construído, e não uma tabela modificada. Tabela modificada — nome novo de
item, skill ou mob — só existe quando houver conteúdo novo na área de conteúdo (`M21`) e passa pela
mesma verificação antes de entrar. Nenhum executável de terceiro entra no pacote; o launcher é peça
própria.

**Versionamento.** `version` é a versão do patch (`0.1.0`), `min_version` é `0.1.0`, `channel` é
`stable` e `client_build` é o `sha256` do `WYD.exe` alvo (`Q-PRT-1`/`LPRT-09`): patch aplicado sobre
outro build é recusado pelo manifesto. O campo `url` fica ausente enquanto não houver host de release
(`OPS-04`) e o manifesto não é assinado até `LLCH-03`; nem um nem outro impedem a verificação de
integridade da lista.

**Verificação.** `crates/wyd-launcher` lê o manifesto (`src/manifest.rs`) e compara tamanho e `sha256`
de cada arquivo (`src/verify.rs`); qualquer divergência recusa o patch inteiro e o relatório diz qual
arquivo e por quê. Os testes estão em `tests/manifesto.rs` (fixtures centralizados em `tests/fixtures/`,
com hash divergente, tamanho divergente e arquivo ausente) e `tests/patch_1_0_0.rs`, que verifica este
manifesto contra a árvore local quando ela existe.

**O que isso não libera.** A lista é metadado; a distribuição de conteúdo segue congelada. `LCLI-05`
fechou em **2026-12-04** por decisão de uso do dono, sem pedido formal e sem evidência documental do
titular; a decisão não autoriza publicar o patch. Fechar `LCLI-02` decide **o que** o patch entrega e
como verifica; não autoriza publicá-lo.

## 6. O que esta medição prova — e o que não prova

| Prova | Não prova |
|---|---|
| que existe um cliente local com 7.147 arquivos e 567 MB, nesta máquina, nesta data | que o cliente fala o protocolo descrito em `wyd-protocol` |
| que `WYD.exe` tem 2.347.008 bytes e hash `04c9d2a1…` | que este deva ser o alvo — isso é decisão (`LPRT-09`, 2026-11-23), não medição |
| que o pacote `client.zip` é idêntico ao conteúdo extraído ou não | que `strdef.bin`, assets ou patch têm o conteúdo esperado |
| a distribuição de formatos presentes | qualquer regra de jogo, dano, drop ou progressão |

Qualquer afirmação das colunas da direita exige **captura datada** ou leitura de conteúdo com fonte
declarada, não inferência a partir desta tabela.

## 6.1 Evidência estática local e auditoria de `acervo de referência do jogo` (2026-11-26)

**Escopo medido:** análise offline do `WYD.exe` local e leitura de amostras de assets. Isso não executa
o cliente, não captura tráfego e não valida comportamento em runtime. A pasta `referência do jogo` é ignorada
pelo git e continua sendo referência de investigação, não fonte normativa (`AGENTS.md` §3).

**Reprodução da análise do executável** (Node v26.13.0 e `objdump` disponível nesta estação):

```bash
cd acervo de referência do jogo
node tools/client/analyse.mjs../wyd-client/files/client/WYD.exe
```

O comando terminou com exit 0 e conferiu o executável contra o build-alvo 7662 já registrado em §4.
Gerou localmente `referência do cliente 7662` e
`ancoras.txt`; esses arquivos ficam sob uma árvore ignorada, não são evidência versionada e não
substituem este registro.

| Medição reproduzida | Resultado | Limite da conclusão |
|---|---|---|
| Formato PE | PE32 / i386; 4 seções; 18 DLLs importadas e 268 funções | inventário estático do executável, não comportamento em runtime |
| Endereços herdados no pipeline | 6/6 endereços são início de instrução no disassemble; apenas 1/6 coincide com prólogo detectado | os nomes herdados não provam entradas de função; cinco endereços são pontos internos, não funções confirmadas |
| Sites de checksum | 3/3 contêm instrução `jmp rel8` (`EB`) nos endereços herdados | prova os bytes/opcodes no arquivo local; não prova o efeito dinâmico de cada fluxo |
| CPSock | bloco de tabela de 512 bytes idêntico à tabela usada pelo analisador; constante `INITCODE` localizada como dado | a conclusão do pipeline para o header de 12 bytes é **indireta**; offsets/campos continuam sem trace dinâmico |
| Candidatos de limite | padrão imediato `0x2000` encontrado em seis posições | são candidatos estáticos, não prova isolada de regra de enquadramento |

**Amostras de assets**, lidas sem exportar ou versionar conteúdo. Comando reproduzível, a partir de
`referência do jogo`:

```bash
node --input-type=module -e "import { analyseFormats } from './tools/client/formats.mjs'; console.log(JSON.stringify(analyseFormats({root:'../wyd-client/files/client'}), null, 2));"
```

| Amostra | Resultado observado | Estado da interpretação |
|---|---|---|
| `client/NUI/ServerList.wyt` | magic `WT10`, 287×280, 32 bpp | estrutura raster decodificada nesta amostra |
| `client/NUI/ccmode.wyt` | magic `WT10`, 64×64, 24 bpp | estrutura raster decodificada nesta amostra |
| `client/UI/AutoTrade.wyt` | magic `WT10`, 220×199, 24 bpp | estrutura raster decodificada nesta amostra |
| `client/UI/Combine102.wyt` | magic `WT10`, 228×313, 32 bpp | estrutura raster decodificada nesta amostra |
| `client/Mesh/Bownew1.msa`, `client/Mesh/CharmPowder.msa` | em ambas: `u32 @0 = 274`, `u32 @4 = 32`, `u32 @8 = 1`; caminho de textura lido em `@34` | analisador mantém geometria, esqueleto e animação opacos; os valores repetidos são candidatos, não semântica aprovada |
| `client/sn.bin` | leitura por NUL encontra rótulos; primeiro byte `0xd6` não explicado | primeiro byte continua não verificado |
| `client/serverlist.bin` | 7.040 bytes; tentativas do analisador não produziram estrutura textual coerente | layout permanece opaco; grupo, índice, IP e porta não foram provados |

**Auditoria dos artefatos referência de captura:** `referência do jogo` declara que gera
fixtures sintéticas; a validação `node tools/client/captura.mjs --check` terminou 0 e aceitou 5/5 desses
fixtures como válidos para o codec. Isso não é prova de comportamento do cliente. O arquiva referência
`referência do jogo` tem `conexoes: []`, não
contém `frames` nem bytes capturados, e registra endereço `0.0.0.0:8281`; portanto não comprova handshake
nem é golden. O conversor `referência do jogo` também oferece modos de servidor
falso e proxy para um alvo configurável, com armazenamento de fluxo bruto; ele não implementa o
contrato ECAP aprovado para A1 e **não foi executado** nesta medição.

**Conclusão e rastreabilidade:** há evidência estática reproduzida sobre a identidade do executável,
alguns endereços/instruções e amostras de formatos; não há evidência dinâmica de comunicação cliente–servidor.
Os resultados que sugerem layout ou semântica permanecem `H` vinculadas a `LPRT-03`/`LPRT-06`, e dados
que aparecem só na referência não são promovidos a regra. A captura completa continua dependendo do aceite
técnico do ECAP, da implementação do peer A + ECAP + CLI, do operador nomeado em `LCLI-03` e da segunda
leitura prevista em `goldens/como-capturar.md`. Esta seção não aceita o mapa funcional nem fecha qualquer
lacuna.

## 7. Plano de captura — o que falta para a base real

O procedimento é do `wyd-protocol` (`goldens/como-capturar.md`) e não é replicado aqui. O que este
registro fixa é o **estado**:

| Passo | Situação | Depende de |
|---|---|---|
| identidade do build-alvo | medida e promovida a alvo em 2026-11-23 | `Q-PRT-1`/`LPRT-09` (decidida); `LCLI-01` fecha nela |
| ferramenta de gravação de tráfego | existe: CLI `wyd-captura` em `wyd-client/tools/`, restaurada em 2026-12-15 e membro do workspace (56 testes; suporte a duas sessões em loopbacks distintos desde 2026-12-17; guarda de `--client-dir` já adaptado ou compartilhado entre sessões e cliente TCP de controle com prazos e erro tipificado desde 2026-12-18; `contas` gera/confere `contas.seed`/`contas.dev` a partir do `.env` desde 2026-12-19) | `LCLI-04` (D3–D6 decididos; implementação entregue) |
| endpoint que aceita a conexão do cliente | existe: peer da opção A, `ECAP` e CLI no `wyd-server` (`lacunas.md` §5/§6); capturas reais executadas em 2026-12-20/21 (§7.3) | operador/ambiente |
| ficha de origem + anonimização | processo decidido (`LPRT-10`); QA designado: **Lucas Cantarelli** (dono do produto), que **não é o operador**; quem captura não assina; fichas geradas pela CLI, com campo 11 (segunda leitura) em branco | `LCLI-03` fechada em 2026-12-16 como registro |
| primeira captura aceita | **0 capturas aceitas** (34 sessões com bruto medidas em §7.3: 28 incompletas e 6 completas; nenhuma tem segunda leitura) | operador nomeado, ficha datada, `capture.wydcap`/`capture.sha256`, anonimização e segunda leitura |

O endpoint e a ferramenta existem, e as capturas reais foram executadas (2026-12-20/21; §7.3). Por isso
`LPRT-03` e `LPRT-06` foram fechadas em 2026-12-16 como decisão de escopo/registro, mas a prova de byte
e o golden seguem pendentes até a ficha datada, a anonimização e a segunda leitura independente; nenhuma
delas foi respondida por estimativa. `LPRT-09` não esperou captura: fechou por decisão de alvo em
2026-11-23.

### 7.1 Tentativa de captura real (2026-11-26, medida e sem captura)

Execução local nesta estação, para medir até onde o cliente chega sem peer. Não gerou `capture.wydcap`,
não gerou golden e não alterou o cliente de forma permanente.

| Passo | Execução | Resultado observado |
|---|---|---|
| 1. apontar o cliente para loopback | `serverlist.bin` e `local-serverlist.bin` reescritos no formato 10×11×64 (grupo 1, canal 1 = `127.0.0.1`) | `--print` devolveu `1 1 127.0.0.1` nos dois; originais restaurados depois (`serverlist.bin` com hash `d835aef985d7256683f5370a526bf783c72a611cccb62eba714e483370e8cec0`) |
| 2. responder o status | listener HTTP em `0.0.0.0:80` devolvendo o `serv00.htm` mínimo | `GET /serv00.htm HTTP/1.1` recebido do cliente — tráfego real do binário, mas não é handshake |
| 3. abrir o CPSock | listener TCP em `127.0.0.1:8281`, janela de 240 s | nenhuma conexão; `netstat -ano` listou apenas o listener |
| 4. dirigir o cliente | `WYD.exe` elevado (`requireAdministrator`) e cliques por `SendInput` `MOVE\\|ABSOLUTE` em servidor (330,318), canal (465,318) e Conectar (330,504) | o cliente chegou à tela de Login sem abrir socket |
| 5. enviar o login | não executado | exigiria credencial, e [`como-capturar.md`](../../wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md) §8 proíbe capturar senha, PIN ou token |

**O que a tentativa prova.** O cliente não abre o CPSock antes do envio do login: chegou ao Login com o
listener ativo e nenhuma conexão em 240 s. O `GET /serv00.htm` é tráfego real e foi atendido; a coluna
Canal depende dele, mas ele não é handshake e não vira golden.

**Entrada decidida (2026-12-19).** O cliente só abre o CPSock depois do envio do login. O dono escolheu
a **opção A — conta de teste em peer que responda ao CPSock**; a opção B não foi escolhida. A decisão
e os requisitos pendentes estão em
[`docs/specs/pacote-de-decisao-captura-a1.md`](docs/specs/pacote-de-decisao-captura-a1.md) §3.1: falta
a decisão sobre a credencial do login no bruto/artefato, um peer local que aceite login e a conta de
teste sintética. Não há conta configurada para A1; o nome do operador na ficha continua pendente em
`LCLI-03`. Sem cumprir esses requisitos, `LPRT-03`/`LPRT-06` não têm bruto para golden.

**Evidência do estado:** `planejamento-0.1.0/wyd-ops/inventario-depreciacao.tsv` (CAP-01 e CAP-02).

### 7.2 Confirmação após o ajuste de render target (2026-12-19, medida)

| Passo | Execução | Resultado observado |
|---|---|---|
| 1. destravar o render | `WYDLauncher.exe` novo aplica em tempo de execução a troca dos seis `D3DPOOL_MANAGED` para `D3DPOOL_DEFAULT` no `WYD.exe` e restaura o original ao fechar o último cliente (backup e travas em `guias-de-captura.md` §19.5) | janela de seleção de servidor desenhada e `WYD.log` sem `Error in Init Render Target Texture`; `WYD.exe` original `04c9d2a1…27ddf8` no início e no fim |
| 2. apontar e subir o ECAP | `wyd-captura start` com `--adapter serverlist-7662 --listen 127.0.0.1:8281` e `wyd-peer-a1` | `ready 127.0.0.1:8281`; `serverlist.bin`/`sn.bin` adaptados e depois restaurados (`d835aef9…`/`6ab77fae…`) |
| 3. dirigir o cliente | launcher → JOGAR → servidor `WYD` → canal `WYD-1` → `Conectar` | abriu a tela de Login (`ID`/`Senha`) local, **sem conexão TCP**; `status` em `state=listening client=false c2s=0 s2c=0` |
| 4. credencial | não executada (critério de parada do A1) | cliente fechado antes do `stop`; sessão `a1-7662-2026-12-19-05` ficou `complete=false reason=stop c2s=0 s2c=0 client_changed=false`; `verify` exit 3 |

**O que a confirmação prova.** O bloqueio gráfico deixou de impedir a execução e o `WYD.exe` foi
restaurado sem alteração permanente; o cliente continua sem abrir o CPSock antes do login. A entrada do
§7.1 foi decidida pela opção A (conta de teste em peer que responda ao CPSock) e continua pendente da
decisão sobre a credencial no bruto, do peer validador e da conta sintética. A sessão
`a1-7662-2026-12-19-04` fechou por timeout `sem_cliente` com o cliente aberto e ficou com
`client_changed=true`; é registro inválido, não prova.

### 7.3 Capturas reais executadas (2026-12-20 e 2026-12-21, medidas)

**Escopo medido.** Leitura e validação dos brutos em `C:\Users\Canta\AppData\Local\WYD\capture\`
(sessões de 2026-12-20) e da nova captura A1 em `C:\Users\Canta\AppData\Local\WYD\capture-a1\`
(2026-12-21) e das duas sessões de 2026-12-21 em `C:\Users\Canta\AppData\Local\WYD\capture-f-20261221\` (§7.3.4). Nenhum `capture.wydcap` foi editado; `sha256sum -c capture.sha256` conferiu todos os
brutos que têm esse arquivo. Nenhum bruto entrou no repositório; não houve commit nem push.

**Resumo.** 34 sessões com `capture.wydcap` medidas: **28 incompletas e 6 completas**
(`complete=true`, `reason=stop`). As completas são `captura-login-2026-12-20-13`,
`captura-personagem-2026-12-20-14`, `captura-cena-2026-12-20-15`, `a1-7662-2026-12-21-01`,
`captura-personagem-2026-12-21-16` e `captura-cena-2026-12-21-17`.
**Nenhuma é captura aceita:** as fichas estão sem a segunda leitura, não há `segunda-leitura.md` e o
catálogo segue com **0 goldens aceitos e 0 de 5 famílias**. O aviso do dono em 2026-12-21 ("revisei
todas as capturas que vc executou") não foi registrado como segunda leitura formal de QA; o campo 11
segue em branco. Os brutos fora do repositório contêm a credencial sintética de teste local no frame
`AccountLogin` (exceção local de 2026-12-20) e não podem virar golden sem segunda leitura e
anonimização aprovada.

#### 7.3.1 A1 — 16 sessões anteriores, todas incompletas

Todas as 16 fecharam com `c2s=0` e `s2c=0`; `verify` saiu com exit 3 em todas. As sessões de
2026-12-19-01 e 2026-12-19-05 têm a marca `handshake_end`, mas sem byte em nenhum sentido; a sessão
2026-12-04-r4 não tem `END` (`verify`: `arquivo sem END`). Nenhuma prova handshake.

| Sessão | completo / motivo | c2s | s2c | reg. | SHA-256 do bruto |
|---|---|---:|---:|---:|---|
| `a1-7662-2026-12-03` | false / sem_cliente | 0 | 0 | 3 | `7c8264446b2b6b7652997a3f378669abc052fd57e9cb84fcfe233afbb0cffab9` |
| `a1-7662-2026-12-03-r1` | false / stop | 0 | 0 | 3 | `23f6268efb02d223a0a498e0d177cd54f108bcd2be01f8eff1c1c1ee232d5379` |
| `a1-7662-2026-12-03-r2` | false / stop | 0 | 0 | 3 | `e11804db0afabb3ea5b25d953ad074d780d735ecb79e02c8659e8aee5c623e13` |
| `a1-7662-2026-12-03-r3` | false / stop | 0 | 0 | 3 | `f68ed9870bd0b0a7cb1b992fc45de56cd6532ba4e15cf938d9ee8415f92a9f80` |
| `a1-7662-2026-12-03-r4` | false / stop | 0 | 0 | 3 | `c048f71483b6af0f2c16861335247133216568f71c53075bfc644ac62fc823f9` |
| `a1-7662-2026-12-03-r5` | false / sem_cliente | 0 | 0 | 3 | `b2cd9657375d35f91de662ddad85d086586ffbb037dfad946d679414718c3491` |
| `a1-7662-2026-12-04-diag-ambiente` | false / stop | 0 | 0 | 3 | `a88738938087affdb327c7ac24ddf925683b645ce9e83cc52d02765a9e90412b` |
| `a1-7662-2026-12-04-r1` | false / sem_cliente | 0 | 0 | 3 | `d7524870ca10b280c53e353917c4de3bd2af7709aa7dfdd6c39406dafc4a04fb` |
| `a1-7662-2026-12-04-r2` | false / stop | 0 | 0 | 3 | `c589eb3a31a2bf38f135475c8212127e754074f7fafc698c6586804f4a10be3b` |
| `a1-7662-2026-12-04-r3-timeout` | false / sem_cliente | 0 | 0 | 3 | `481e3a306839b2f3db09f477be997edfa3da7317f161db5b6bf7446bc38655c1` |
| `a1-7662-2026-12-04-r4` | ausente / sem END | 0 | 0 | 2 | `71e298687dff30ab2832e9e714483e55c352d439ad3f5f51ce3acffc3ce22bf5` |
| `a1-7662-2026-12-19-01` | false / stop | 0 | 0 | 4 | `1f13f6ad137604be9dbd1fe9d7ccc5c4d3d4dccab9a23fca7ce194eb3a15f21e` |
| `a1-7662-2026-12-19-02` | false / sem_cliente | 0 | 0 | 3 | `6b79a46ae52469ee850c675ee9a632bcfccfc47bb1fa05104b0721d4e80a1c36` |
| `a1-7662-2026-12-19-03` | false / sem_cliente | 0 | 0 | 3 | `2793d2164738f9d4dd6410dd495e5449689960b6657b97a1b09740d3cda49f3b` |
| `a1-7662-2026-12-19-04` | false / sem_cliente | 0 | 0 | 3 | `b7e918216fa237764ee99f4756c14072c95a2f74036249e9179abb3bbf1431df` |
| `a1-7662-2026-12-19-05` | false / stop | 0 | 0 | 4 | `be95c22e16928e4d3c421e18e41355c0b4890e2132f6c555151b866598c2866a` |

#### 7.3.2 F-login, F-personagem, F-cena e diagnóstico — 2026-12-20

Das 15 sessões de 2026-12-20 com bruto, 12 são incompletas: 2 `diagnostico` (`captura-debug-04` e
`-05`, `c2s=0`, `s2c=0`, `peer_eof`) e 10 tentativas `F-login` (`01`, `02`, `03`, `06`, `07`, `08`,
`09`, `10`, `11` e `12`; todas `complete=false`; `11` e `12` chegaram a ter os dois sentidos e
`handshake_end`, mas fecharam em `peer_eof`/`stop`). Os SHA-256 e as marcas estão em `capture.sha256`,
`ficha.md` e `events.jsonl` de cada sessão; nenhuma delas é prova.

As três sessões completas de 2026-12-20 e a A1 completa de 2026-12-21 estão abaixo. Todas têm build
`04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`, `client_changed=false`, restauração
`serverlist.bin`/`sn.bin` (`d835aef9…`/`6ab77fae…`), `verify` exit 0 e `capture.sha256` conferido.

| Sessão | Cenário | Início UTC | completo / motivo | c2s | s2c | reg. | SHA-256 do bruto |
|---|---|---|---|---:|---:|---:|---|
| `captura-login-2026-12-20-13` | F-login | 2026-12-20T02:19:34Z | true / stop | 164 | 2008 | 12 | `e236f4f0d96e03098beb0f6eadcf919abdd9edae91525380f37a65713bbce102` |
| `captura-personagem-2026-12-20-14` | F-personagem | 2026-12-20T02:23:22Z | true / stop | 164 | 2008 | 14 | `a1edd74c5e7ef6ea6de0c6afe846b9cc0ee628aed8aeaa65336d4773fa758b8d` |
| `captura-cena-2026-12-20-15` | F-cena | 2026-12-20T02:26:32Z | true / stop | 200 | 4072 | 15 | `bafef1bd15cdc80648ee3877007b1cc2019c74cfa0a28e7d58c6e0c0fa8e7fcd` |
| `a1-7662-2026-12-21-01` | A1 | 2026-12-21T02:20:51Z | true / stop | 132 | 2008 | 10 | `2707de74e42bd54ae0a9f3a2246c8cb70490320badafa05a237a8cf5f78d6db4` |

**O que os bytes mostram (desofuscação e checksum estrito conferidos; sem transcrever corpo de
credencial):**

- `F-login` 13 (operador `Lucas Cantarelli`, peer `127.0.0.1:18281`, escuta `127.0.0.1:8281`): c2s
  `INITCODE` de 4 B `11f3111f` + `AccountLogin` 116 B (`0x020d`, `KeyWord=0xa5`, checksum confere) +
  `Ping` 12 B (`0x03a0`, `KeyWord=0xc5`) + `AccountSecure` 32 B (`0x0fde`, `KeyWord=0xf8`); s2c
  `CNFAccountLogin` 2008 B (`0x010a`, `KeyWord=0xa5`). Marcas: `capture_start`,
  `credencial-enviada`, `client_connected`, `peer_connected`, `handshake_end`, `resposta`,
  `capture_stop`.
- `F-personagem` 14: mesmo fluxo de bytes do login (164/2008; mesmos opcodes, senão `KeyWord` novo),
  marcas extras `lista-aberta` e `personagem-escolhido`. **Não há frame `CharacterLogin` no bruto** —
  as marcas de seleção não têm bytes de seleção correspondentes; criação/seleção não são provadas.
- `F-cena` 15: o fluxo de login mais `CharacterLogin` 36 B (`0x0213`, `KeyWord=0x06`, `slot=0`,
  `force=0`); s2c soma `CNFCharacterLogin` 1832 B (`0x0114`, `KeyWord=0x06`) e `CreateMob` 232 B
  (`0x0364`, `KeyWord=0x06`). Marcas: só as de login/resposta, **sem `cena-carregada` nem
  `mapa-trocado`**; a captura é completa pelo critério da CLI, mas não tem marcas de entrada/troca de mapa.
- `A1` 21-01 (operador `Automacao Dev`, peer `wyd-server` local em `127.0.0.1:18281`,
  `peer_spawned=false`): c2s `INITCODE` 4 B + `AccountLogin` 116 B (`KeyWord=0x72`, checksum `0xa0`
  confere) + `Ping` 12 B (`0x03a0`, `KeyWord=0xb8`, checksum `0xda`); s2c `CNFAccountLogin` 2008 B
  (`0x010a`, `KeyWord=0x72`, checksum `0x45`). Marcas: `capture_start`, `credencial-enviada`,
  `client_connected`, `peer_connected`, `handshake_end`, `capture_stop`. A sessão parou na tela do PIN;
  o bruto tem a credencial sintética local no frame `AccountLogin`.

**O que falta para fechar o golden.** (1) segunda leitura independente assinada por QA designado (nunca
quem operou), com `segunda-leitura.md` em cada sessão; (2) anonimização aprovada do frame e ficha
resumida (`tests/golden/` só existe depois da aceitação); (3) alocar `G-<familia>-<nn>` no catálogo e
criar o teste consumidor; (4) as lacunas de conteúdo de `F-personagem` (sem `CharacterLogin`) e
`F-cena` (sem marcas de cena/troca de mapa) foram cobertas em 2026-12-21 (§7.3.4): a sessão 16 tem
`CharacterLogin` (36 B, `0x0213`) e a 17 tem `cena-carregada`; `mapa-trocado` não foi observado
porque não há passagem a pé no ponto inicial e o teleporte não tem caminho no cliente; (5) descarte
do bruto 30 dias após a segunda leitura.
Enquanto isso, o catálogo continua vazio e `LPRT-03`/`LPRT-06` seguem fechadas apenas como
escopo/registro.

#### 7.3.3 Validação visual local de personagem inicial — 2026-12-21

**Escopo medido (`V`).** Sessões reais do cliente 7662 no servidor local de canal 1
(`127.0.0.1:18281`, health `17101`), com o Aprendiz da conta `teste01` (personagem 4, slot 0,
TK nível 1 do seed). Evidências fora do repositório em
`%LOCALAPPDATA%\WYD\automacoes\evidencias\validacao-mundo-20261221-083322` (sessão 267) e
`...\validacao-mundo4-20261221-084440` (sessão 268); ambas com ficha completa (`motivo=stop`,
`verify=0`, `restore=0`, `cliente_restaurado=True`, `arquivos_originais=True`, certificados
`d0fe70e1cc292b88b980d20142cf1acd0f38f8c1c67973289631a408a96ce34a` e
`75a0a3923adc1fb920f439da27d914990fb96c51c040f63cf93bce135d4a2c11`). Nenhum bruto foi editado.

- **Nível e ficha:** o OCR do painel leu `Aprendiz`, `TransKnight`, `Level 1`, `Experiência 0`,
  `FOR 8 / INT 4 / DES 7 / CON 6` e `Ouro 10.000`; o HUD da cena leu `Nv 1 Aprendiz`, com HP
  `83/83` e MP `46/46` nas imagens (`02-painel.png`, `03-mundo-antes.png`, `03-antes-b.png`).
- **Kit visível:** o modelo da ficha mostra o kit inicial completo no corpo (capacete/rosto,
  armadura, manoplas, calças, botas e arma na mão); o sprite no mundo aparece equipado
  (elmo/armadura/botas), não com o corpo sem itens (`02-painel.png`, `03-antes-b.png`).
- **Nome sem PK:** no mundo o rótulo `Aprendiz` foi medido em 95 pixels de cor RGB
  `(255, 255, 76)` (amarelo-claro), sem pixels vermelhos/rosados de PK; bate com a fórmula da
  referência do cliente para o nome sem PK (`PKPoint = 75`): `0xFFFFFF4C` em `0xAARRGGBB` = RGB
  `(255, 255, 76)`, **não branco puro** `(255, 255, 255)` (`03-mundo-antes.png`, `03-antes-b.png`;
  fórmula em `../wyd/classes.md` §1.2). O fio usa `MobName[12]=75` (`PK_NEUTRAL`, kill mark 547
  no slot 79) desde a correção de 2026-12-21.
- **Movimento observado no cliente:** dois cliques no chão enviaram `Action` e o servidor registrou
  `result=passo sessao=268 pos_x=0 pos_y=0 client_tick=13845` e `... client_tick=19866` (sessão
  267: `client_tick=11036`). As imagens mostram deslocamento progressivo do sprite/cenário após
  cada clique: antes estável (`03-antes-a.png`→`03-antes-b.png`, 2,5 s, diferença média amostrada
  0,22/765 por pixel), depois do 1º clique `03-antes-b`→`04a-clique-035` (350 ms) 44,18,
  `04a`→`04b-clique-100` (1 s) 45,29, e parada em `04b`→`04c-clique-200` (2 s) 0,88 e
  `04c`→`04d-clique-400` (4 s) 0,87; o 2º clique mudou de novo `04d`→`05-clique2` (1,5 s) 54,24.
  Teclas `RIGHT` e `D` não geraram linha `result=passo` no log; após parado, `05`→`06` com `D`
  ficou estável (diferença média 0,42/765 por pixel na sessão 267). O que foi medido depois
  sobre `RIGHT` e `D` está em §7.3.7.
- **Limite medido no servidor:** o motor do canal usa cena `0x0` (`MotorDoCanal`,
  `Cena::nova(nome, 0, 0)` — `LCORE-01`/`S5`), então todo passo é limitado a `(0,0)`; após o
  release, o banco de desenvolvimento ficou com o Aprendiz em `pos_x=0, pos_y=0` (id 4; `recall`
  2096 preservado e usado como posição inicial quando `pos` é zero). **Restauração medida em
  2026-12-21T14:59Z (`V`):** no banco `wyd` (container `db`, usuário `wyd`), o Aprendiz (id 4) já
  estava em `pos_x=2096, pos_y=2096`, com `recall_x=2096, recall_y=2096`, `version=31` e
  `updated_at=2026-12-21 13:04:29.751578+00`; nenhum `UPDATE` foi necessário. O deslocamento local
  do cliente foi observado, mas **andar autoritativo no servidor não foi validado** naquela sessão;
  superado em 2026-12-21 (§7.3.5), com a cena 4096×4096 e o passo autoritativo medido no cliente
  7662.

#### 7.3.4 Fechamento das lacunas de conteúdo de F-personagem e F-cena — 2026-12-21

**Escopo medido (`V`).** Duas sessões reais novas com o cliente 7662 no servidor local de canal 1
(`127.0.0.1:18281`, health `17101`), conta `teste01`, Aprendiz (personagem 4, slot 0), operador
`Automacao Dev`. Os brutos ficam fora do repositório em
`%LOCALAPPDATA%\WYD\capture-f-20261221\` (root novo, vazio antes das sessões); nenhum bruto
existente foi editado e as sessões antigas de `WYD\capture\` e `WYD\capture-a1\` foram preservadas
com os mesmos SHA-256 (`captura-login-2026-12-20-13` `e236f4f0…`, `captura-personagem-2026-12-20-14`
`a1edd74c…`, `captura-cena-2026-12-20-15` `bafef1bd…`, `a1-7662-2026-12-21-01` `2707de74…`). A
gravação no root antigo `WYD\capture` foi interrompida na recuperação pendente da sessão antiga
`a1-7662-2026-12-03-r5` (sem `ficha.md`; `client_dir` relativo `wyd-client/files/client`): o log de
recuperação tem `inicio ... ficha=False` sem `fim`, nenhum bruto foi gerado nessa tentativa e o
processo foi encerrado por timeout. As duas fichas novas estão datadas e preenchidas pelo operador
(segunda leitura em branco); o cliente terminou restaurado (`client_changed=false`,
`serverlist.bin`/`sn.bin` originais, `WYD.exe` `04c9d2a1…27ddf8`) e sem processos remanescentes.

| Sessão | Cenário | Início UTC | completo / motivo | c2s | s2c | reg. | SHA-256 do bruto |
|---|---|---|---|---:|---:|---:|---|
| `captura-personagem-2026-12-21-16` | F-personagem | 2026-12-21T13:00:46Z | true / stop | 216 | 4084 | 19 | `3b0442e01b7942e3237803ee78403abd1a38845478ad630a83a5f4e22c12dce1` |
| `captura-cena-2026-12-21-17` | F-cena | 2026-12-21T13:03:44Z | true / stop | 216 | 4084 | 17 | `9139e777f2e78f5b1df062aeb68e28bdc6e6bab2071948bf22cd01f704d92151` |

As duas têm `verify` exit 0, `restore` exit 0, `client_changed=false`, `capture.sha256` conferido e
marcas no bruto. Evidências visuais fora do repositório em
`%LOCALAPPDATA%\WYD\automacoes\evidencias\captura-f-personagem-20261221-100045` e
`...\captura-f-cena-20261221-100343` (`00-login.png`, `01-selecao.png`, `02-painel.png`,
`03-mundo.png`).

**O que os bytes mostram (desofuscação e checksum estrito conferidos; sem transcrever corpo de credencial):**

- `F-personagem` 16: c2s `INITCODE` 4 B + `AccountLogin` 116 B (`0x020d`, `KeyWord=0x7a`) + `Ping`
  12 B (`0x03a0`, `KeyWord=0xea`) + `AccountSecure` 32 B (`0x0fde`, `KeyWord=0x81`) +
  **`CharacterLogin` 36 B (`0x0213`, `KeyWord=0xe5`, `slot=0`, `force=0`, checksum confere)** +
  `ChangeCity` 16 B (`0x0291`, `KeyWord=0x43`, `id=269`, corpo 4 B zeros); s2c `CNFAccountLogin`
  2008 B (`0x010a`, `KeyWord=0x7a`), `AccountSecure` 12 B (`0x0fde`, `KeyWord=0x81`),
  `CNFCharacterLogin` 1832 B (`0x0114`, `KeyWord=0xe5`) e `CreateMob` 232 B (`0x0364`,
  `KeyWord=0xe5`). Marcas: `capture_start`, `credencial-enviada`, `client_connected`,
  `peer_connected`, `handshake_end`, `resposta`, `lista-aberta`, `personagem-escolhido`,
  `capture_stop`. O log do servidor registrou `result=em_cena sessao=269 conta=1 personagem=4
  slot=0 client_id=269`. **A lacuna de conteúdo de `F-personagem` (CharacterLogin no bruto) está
  coberta por esta sessão.**
- `F-cena` 17: mesmos frames de login e `CharacterLogin` 36 B (`0x0213`, `KeyWord=0x4c`, `slot=0`,
  `force=0`) + `ChangeCity` 16 B (`0x0291`, `KeyWord=0x06`, `id=270`, corpo 4 B zeros) no c2s; s2c
  `CNFAccountLogin` 2008 B, `AccountSecure` 12 B, `CNFCharacterLogin` 1832 B (`KeyWord=0x4c`) e
  `CreateMob` 232 B (`KeyWord=0x4c`). Marcas: `capture_start`, `credencial-enviada`,
  `client_connected`, `peer_connected`, `handshake_end`, `resposta`, **`cena-carregada`**,
  `capture_stop`. O log do servidor registrou `result=em_cena sessao=270 conta=1 personagem=4
  slot=0 client_id=270`. A cena abriu visualmente (`dif=0.734`, `mean=246.4`, `cores=68`,
  `escuro=0.024`, `falha_tilemap=False`; a 16 marcou `dif=0.732` com os mesmos demais valores):
  HUD `Nv 1 Aprendiz`, HP `83/83`, MP `46/46`, barra `[Campo de Treino] Quest`; o painel do
  personagem exibiu `Localização: Armia`. `mapa-trocado` **não** foi marcado: não foi observada
  passagem a pé no ponto inicial e o teleporte não tem caminho no cliente (referência, §4); o
  servidor registrou `tolerado camada=selecao size=16` para o `ChangeCity` (`0x0291`), que não tem
  handler. A marca de cena foi coberta; a troca de mapa segue como limite não observado.
- Contraste com as sessões antigas: `F-personagem` 14 tem c2s 164 B (4 B de `INITCODE` + 160 B em
  3 frames) e não tem `CharacterLogin`; `F-cena` 15 tem c2s 200 B (4 + 196 B em 4 frames) com
  `CharacterLogin`, mas não tem `ChangeCity` nem as marcas `cena-carregada`/`mapa-trocado` (só as de
  login/resposta).

Nenhuma das duas é captura aceita: continuam faltando segunda leitura independente e anonimização
aprovada; o catálogo segue em 0 goldens / 0 de 5 famílias.

#### 7.3.5 Passo autoritativo no mapa real — 2026-12-21

**Escopo medido (`V`).** Sessão real nova com o cliente 7662 no servidor local de canal 1
(`127.0.0.1:18281`, `health`/`ready` em `17101`), conta `teste01`, Aprendiz (personagem 4, slot 0),
binário final do `wyd-server` com `LADO_DO_MAPA = 4096` (`lacunas.md` §39). Probe
`%LOCALAPPDATA%\WYD\automacoes\bin\probe-mundo5.ps1`; evidência fora do repo em
`%LOCALAPPDATA%\WYD\automacoes\evidencias\validacao-mundo5-20261221-123644` e sessão
`mundo5-123644`; ficha completa (`motivo=stop`, `verify=0`, `restore=0`, `cliente_restaurado=True`,
`arquivos_originais=True`, 24 registros, 352 B c2s/4.188 B s2c, cliente SHA-256
`04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8` antes/depois,
`client_changed=false`).

**Movimento e banco.** Antes da sessão o banco tinha o Aprendiz em `pos_x=2098, pos_y=2092`,
`recall=2096/2096`, `version=32`, `updated_at=2026-12-21 15:28:59.155781+00`. O log do servidor
registrou `result=em_cena sessao=272 conta=1 personagem=4 slot=0 client_id=272`, `result=passo
sessao=272 pos_x=2098 pos_y=2090 client_tick=13651` e `result=passo sessao=272 pos_x=2100
pos_y=2088 client_tick=20476`; `LOG_SETA=` ficou vazio. Após o release, o banco ficou com
`pos_x=2100, pos_y=2088`, `recall=2096/2096`, `version=33`, `updated_at=2026-12-21
15:37:59.372696+00`, sem `UPDATE` manual. Início da ficha em UTC: `2026-12-21T15:36:49Z`.

**Imagens.** Rótulo amarelo estável em `(377, 211, 415, 220, 95)`; diferença média amostrada
(0–765): `03-antes-a→03-antes-b` 0,24; `03-antes-b→04a-clique-035` 44,33; `04a→04b` 44,93;
`04b→04c` 0,36; `04c→04d` 0,32; `04d→05-clique2` 49,86; `05-clique2→06-seta` 0,38 (sem
`result=passo` da seta no log; causa medida em §7.3.7).

**Limites.** O passo autoritativo no mundo real foi medido e gravado; catálogo de mapas
(`content.map_definition`), colisão por tile, C1/C2 e aceite da captura seguem pendentes
(`lacunas.md` §39). A sessão 271 anterior (evidência `validacao-mundo5-20261221-122720`) tinha
medido `(2096,2094)` e `(2098,2092)`; a tentativa `mundo5-122617` falhou na abertura do cliente
(`processo nao apareceu: WYD`) antes do login, sem tráfego.

#### 7.3.6 Validação visual das outras classes e de personagem criado pelo CPSock — 2026-12-21

**Escopo medido (`V`).** Sessões reais do cliente 7662 no servidor local de canal 1
(`127.0.0.1:18281`, `health`/`ready` em `17101`), com o probe
`%LOCALAPPDATA%\WYD\automacoes\bin\probe-classes.ps1` (e `excluir-criado.ps1` para a limpeza).
As evidências ficam fora do repositório em `%LOCALAPPDATA%\WYD\automacoes\evidencias\`
(`validacao-classes-20261221-132324-foema`, `...-132631-huntress`, `...-132750-beastmaster`,
`...-133219-criado`, `...-133528-criadocps` e `...-133957-exclusao`); nenhuma captura aceita, sem
segunda leitura independente. Todas as fichas fecharam com `motivo=stop`, `verify=0`, `restore=0`,
`cliente_restaurado=True`, `arquivos_originais=True`, `processos_limpos=True` e `client_changed=false`;
o `WYD.exe` restaurado tem SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`.

| Personagem (conta, slot) | Classe no painel | Nível / EXP / Ouro no painel | FOR/INT/DES/CON | HUD (Nv, HP, MP) | Sessão (`result=em_cena`) |
|---|---|---|---|---|---|
| Feiticeira (`teste01`, slot 2, id 2) | Foema | 120 / 14.764.995 / 250.000 | 30 / 70 / 34 / 30 | `Nv 120 Feiticeira`, HP `230/230`, MP `549/549` | 273 (`conta=1 personagem=2 slot=2`) |
| Caçadora (`teste01`, slot 3, id 1) | Huntress | 250 / 164.046.770 / 500.000 | 72 / 60 / 135 / 93 | `Nv 250 Caçadora`, HP `749/749`, MP `412/412` | 274 (`conta=1 personagem=1 slot=3`) |
| Guardião (`admin1`, slot 1, id 5) | BeastMaster | 60 / 1.068.035 / 75.000 | 30 / 22 / 25 / 25 | `Nv 60 Guardião`, HP `170/170`, MP `207/207` | 275 (`conta=2 personagem=5 slot=1`) |
| CriadoCPS (`admin1`, slot 2, id 194) | Huntress | 1 / 0 / 5.000.000 | 8 / 9 / 13 / 6 | `Nv 1 CriadoCPS`, HP `77/77`, MP `61/61` | 278 (`conta=2 personagem=194 slot=2`) |

**Painel, OCR e imagens.** O OCR do painel leu os nomes e classes (`Feiticeira`/`Foema`,
`Caçadora`/`Huntress`, `Guardião`/`BeastMaster`, `CriadoCPS`/`Huntress`) e os atributos
`30 70 34 30`, `72 60 135 93`, `30 22 25 25` e `9 13 6` (o `8` de FOR do CriadoCPS foi lido na
imagem `02-painel.png`). Níveis, EXP, ouro e os valores de HP/MP do HUD foram lidos nas imagens
`02-painel.png`/`03-mundo.png` (mesmos valores das linhas do banco); o OCR do HUD leu `Nv 120
Feiticeira`, `Nv 250 Caçadora`, `Nv 60 Guardião` e `CriadoCPS`. O modelo no painel e o sprite no
mundo aparecem equipados nas quatro telas (Caçadora e CriadoCPS com arco visível no painel); o
painel exibe `Localização Armia`. O log das quatro entradas registrou
`tolerado camada=selecao size=16` para o `ChangeCity` (`0x0291`), sem handler.

**Criação pelo CPSock.** Na sessão `classe-criado-1335` (evidência `...-133219-criado`), a UI
`Criar` → Huntress → nome `CriadoCPS` → `Criar` enviou `CreateCharacter`; o log registrou
`result=personagem_criado conta=2 slot=2 classe=3` e a lista da seleção mostrou o personagem no
slot 2 (`02d-criado.png`). A sessão fechou na seleção (sem `em_cena`); a entrada no mundo foi
medida na sessão `classe-criadocps-1341` (`...-133528-criadocps`), com `result=em_cena sessao=278
conta=2 personagem=194 slot=2 client_id=278`. O banco após a criação tinha `id=194`,
`name=CriadoCPS`, `account_id=2`, `slot=2`, `class=3`, `tier=mortal`, `level=1`, `exp=0`,
`coin=5000000`; `character_status` com HP `77/77` e MP `61/61`, `pvp_points=0`, `regen_*=0`,
`resist_*=-11`; `character_scores` base/current FOR 8 / INT 9 / DES 13 / CON 6, AC 4, Damage 5,
AttackRun 82, Direction 204, ChaosRate 75; 12 linhas em `character_item` (`0:31`, `1:1553`,
`2:1556`, `3:1559`, `4:1562`, `5:1565`, `6:816`, `16:401 qty 120`, `17:406 qty 120`, `18:4130`,
`19:4144`, `79:547`). Depois da validação, a sessão `classe-criadocps-del-1350`
(`...-133957-exclusao`) apagou o personagem pela UI (senha da conta conferida): log
`result=personagem_excluido conta=2 slot=2 personagem=CriadoCPS`; no banco a linha 194 ficou com
`deleted_at=2026-12-21 16:40:45.204094+00`, liberando o slot 2. A tentativa `classe-criado-1330`
(`...-132858-criado`) não enviou `CreateCharacter` porque o clique em `(597,405)` ficou fora do
botão `Criar`; a repetição com o clique em `(568,405)` foi a que criou o personagem.

| Sessão | Evidência | Registros / c2s / s2c | Certificado do bruto |
|---|---|---:|---|
| `classe-foema-1323` | `...-132324-foema` | 17 / 216 / 4084 | `563858b42dabf09aab8a2a625e849c3c6700a11639b846e006719d07a34db898` |
| `classe-huntress-1326` | `...-132631-huntress` | 17 / 216 / 4084 | `d379b4cc472f6be0fd9c67d4b90925a2b1eb6d3be3d38bb101b9a6a37bb9de6c` |
| `classe-beast-1328` | `...-132750-beastmaster` | 18 / 216 / 4084 | `4ec53e1c0b2a34801976378bb0d4feda3225739ebf10b2cb732214983531899d` |
| `classe-criado-1335` | `...-133219-criado` | 15 / 200 / 2876 | `2a09b85c8c4fa2868b99fc5dcc19e1b01d9e64123766310aaf5b7b66a8358b59` |
| `classe-criadocps-1341` | `...-133528-criadocps` | 17 / 216 / 4084 | `ad99481981847adc318b83f346cf16dfd96a1ce67aebb141a34cb583fb121172` |
| `classe-criadocps-del-1350` | `...-133957-exclusao` | 16 / 208 / 2876 | `94f418310219beca4472ea94ad1a60534a481ccdda21a42986108d25a3a6898a` |

**Limites.** Nenhuma dessas sessões é captura aceita (mesma pendência de segunda leitura e
anonimização de §7.3). A validação cobre aparição visual, painel, HUD e entrada em cena das três
outras classes e do personagem criado pelo CPSock; movimento autoritativo por classe não foi
medido (só o Aprendiz em §7.3.5). `ChangeCity` continua sem handler e a troca de mapa não foi
observada.

#### 7.3.7 Teclas RIGHT e D sem Action/passo no cliente 7662 — 2026-12-21

**Pergunta.** Por que `RIGHT` e `D` não geraram `Action`/`passo` nos testes de §7.3.3 e §7.3.5.

**Sessões medidas (`V`).** Servidor local de canal 1 (`127.0.0.1:18281`, `health`/`ready` em
`17101`), cliente 7662 (`WYD.exe` SHA-256
`04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`), conta `teste01`, Aprendiz
(personagem 4, slot 0). Probe externo `%LOCALAPPDATA%\WYD\automacoes\bin\probe-teclas.ps1`
(evidências `...\evidencias\teclas-20261221-141731`, sessão `teclas-141731`/283) e
`probe-teclas2.ps1` (`...\evidencias\teclas-20261221-142406`, sessão `teclas-142406`/284). Fichas
completas: `teclas-141731` 43 registros, 284 B c2s/4.136 B s2c, início UTC
`2026-12-21T17:17:34Z`, certificado
`46ae8c8f8683816c734512470c5db8be8f62ec0d7a77f220e79729c6b92e2976`; `teclas-142406` 39
registros, 320 B c2s/4.136 B s2c, início UTC `2026-12-21T17:24:08Z`, certificado
`66fd922f661edcc6f64d91f8375cd2d460f3a76975939ec544573cf5c7037761`; ambas `motivo=stop`,
`verify=0`, `restore=0`, `cliente_restaurado=True`, `arquivos_originais=True`.

**Clique de controle.** Na sessão 283, o clique no chão em `(520,340)` (cliente 800×600) gerou
`Action` (`0x036c`, 52 B, tick 7151) + `NoViewMob` (`0x0369`, 16 B, tick 7165) e o log registrou
`result=passo sessao=283 pos_x=2100 pos_y=2080 client_tick=7151`; diferença média de imagem
`55,52/765`. O clique repetido na sessão 284 deu `result=passo sessao=284 pos_x=2100 pos_y=2078
client_tick=6985` (diferença `59,54/765`).

**RIGHT e D (sessão 283).** Nove testes, com ~1,8 s de observação cada, nenhum gerou quadro C2S
(último C2S da sessão às 50,314 s; `capture_stop` às 89,062 s), linha de log ou `result=passo`, e
as imagens ficaram estáveis (diferença média amostrada em relação à imagem anterior, 0–765):

| Teste | Método | Diferença | C2S / log / passo |
|---|---|---:|---|
| `03-old-right` | `keybd_event(0x27, scan=0)` | 1,33 | nenhum |
| `04-bd-scan-right` | `keybd_event(0x27, scan 0x4D + EXTENDEDKEY)` | 1,21 | nenhum |
| `05-si-vk-right` | `SendInput` VK 0x27 + scan 0x4D + extended | 1,27 | nenhum |
| `06-si-scan-right` | `SendInput` só scan 0x4D + extended | 1,40 | nenhum |
| `07-old-d` | `keybd_event(0x44, scan=0)` | 1,03 | nenhum |
| `08-si-vk-d` | `SendInput` VK 0x44 + scan 0x20 | 1,65 | nenhum |
| `09-si-scan-d` | `SendInput` só scan 0x20 | 1,26 | nenhum |
| `10-pm-right` | `PostMessage` WM_KEYDOWN/UP na janela principal, scan 0x4D extended | 1,12 | nenhum |
| `11-pm-d` | `PostMessage` WM_KEYDOWN/UP, scan 0x20 | 1,75 | nenhum |

**Controle de injeção na mesma sessão.** `SendInput` com Enter (`0x0D`) abriu a entrada de chat
(`12-chat-enter.png`, canal `Comum`); duas injeções de `D` (`0x44`/scan `0x20`) apareceram como
`dd` no campo (`13-chat-dd.png`, lido na imagem); `Esc` fechou o chat (`14-chat-esc.png`). Nenhum
`MessageChat` foi enviado (o log não teve linha de chat e a captura não teve C2S depois do
clique). Assim, o cliente recebe teclado injetado e o `D` chega à UI; RIGHT/D não viram `Action` no
mundo.

**Outras teclas na sessão 284.** Com o mesmo `SendInput` (VK+scan, 700 ms), `W` (`0x57`) gerou um
quadro `0x0373` (`UseItem`, 36 B no fio, tick 11517, corpo
`0100000001000000000000000000000034081d0800000000`) e o log registrou `result=tolerado
camada=selecao size=36`, sem `Action`/`passo` (diferença `3,58/765`); `A` (`0x41`) não gerou C2S
nem linha (diferença `3,45/765`); `S` (`0x53`) abriu localmente o painel `Técnicas`, sem C2S nem
linha (diferença `35,17/765`). `D` e as setas seguintes (UP/DOWN/LEFT/RIGHT) foram testados com o
painel `Técnicas` aberto e também não geraram C2S nem linha (diferenças 4,04; 2,40; 3,81; 3,09;
3,07/765). Nenhuma tecla testada produziu `Action` (`0x036c`) ou `result=passo`; o único caminho
medido para `Action`/`passo` nestas sessões foi o clique no chão.

**Tecla R (andar/correr) na sessão 285.** Sessão `teclas-143927` (evidência
`...\evidencias\teclas-20261221-143927`, 37 registros, 420 B c2s/4.240 B s2c, início UTC
`2026-12-21T17:39:29Z`, certificado
`4034b17939164a2c06c214d48734c60efe0791d086e344c9456b0f922181e956`, `motivo=stop`, `verify=0`,
`restore=0`, `cliente_restaurado=True`, `arquivos_originais=True`). `SendInput` com `R` (`0x52`,
150 ms) não gerou C2S entre as marcas `teste-r1-antes/depois` e `teste-r2-antes/depois`; os três
cliques no chão (antes de `R`, depois de `R`, depois de `R` de novo) enviaram `Action` (`0x036c`)
com `speed=2` e `effect=0`, e o servidor registrou `result=passo sessao=285` em `(2100,2076)`,
`(2100,2074)` e `(2100,2072)` (2 unidades por clique em todos). O efeito visual da animação
(andar ou correr) não foi medido; só o campo `speed` e o deslocamento. Após a sessão, o banco
ficou com o Aprendiz em `pos_x=2100, pos_y=2072`, `recall=2096/2096`, `version=39`; a posição foi
restaurada para `2096/2096` em `2026-12-21T18:59:24Z` (`lacunas.md` §39).

**Animação visual com `Action.speed=2` e tecla `R` na sessão 286.** Sessão `corrida-163413`
(evidência `...\evidencias\corrida-20261221-163413`, 36 registros, 420 B c2s/4.240 B s2c, início
UTC `2026-12-21T19:34:14Z`, certificado
`bf3519d673fc7a333b090302f5d2caaa20407e4622a7e34baf3a639c81d0b1a7`, `motivo=stop`, `verify=0`,
`restore=0`, `cliente_restaurado=True`, `arquivos_originais=True`, `client_changed=false`). Foram
capturados quadros de um recorte de 120×130 px em volta do sprite a cada ~30–60 ms por 2,4 s após
cada clique em `(520,340)`: 70 quadros antes de `R`, 68 depois de `R` e 68 depois de `R` de novo.
Os três cliques enviaram `Action` (`0x036c`, 52 B) com `speed=2` e `effect=0` (ticks 9082, 16048 e
22999), e o servidor registrou `result=passo sessao=286` em `(2096,2094)`, `(2096,2092)` e
`(2096,2090)` (2 unidades por clique em todos). Nos três cliques, a mudança quadro a quadro do
recorte permaneceu alta até ~1,46–1,50 s e caiu ao nível de fundo por volta de 1,71–1,73 s; as
poses nos mesmos instantes (0–1,5 s) foram visualmente iguais antes e depois de `R`, sem ciclo ou
cadência diferentes entre os três cliques. `SendInput` com `R` (`0x52`, 150 ms) antes do segundo e
do terceiro cliques não gerou C2S entre as marcas `corrida-r1-antes/depois` e
`corrida-r2-antes/depois` nem linha no log, e o `Action.speed` seguinte permaneceu 2. Com o
personagem parado na mesma posição, o quadro após `R` ficou praticamente igual ao último quadro
antes de `R` (diferença média de 0,57/255 e 0,51/255 por canal em `default-2370ms.png` ×
`idle-r1.png` e `r1-2374ms.png` × `idle-r2.png`; a pose inicial em perfil mudou para a frontal
por causa da direção do clique, não por `R`). Medido: com `Action.speed=2` o cliente exibiu o
mesmo ciclo único de deslocamento com ou sem `R`; não foi observada animação de corrida
distinta. Não foi medido `speed != 2`; o teste não distingue se o cliente ignorou `R` ou se `R`
não tem efeito visual nesse estado. Após a sessão, o Aprendiz ficou em `pos_x=2096, pos_y=2090`,
`recall=2096/2096`, `version=41`; a posição foi restaurada para `2096/2096` em
`2026-12-21T19:43:32Z` (`lacunas.md` §39).

**Controle positivo de teclado e animação antes/depois de `R` na sessão 287.** Sessão
`controle-r-191747` (evidência `...\evidencias\controle-r-20261221-191747`, 41 registros, 420 B
c2s/4.240 B s2c, início UTC `2026-12-21T22:17:49Z`, certificado
`4ae1ccca15d177a99e55ff81bbe9c78fc66c283be59276e469d338a2153d80f1`, `motivo=stop`, `verify=0`,
`restore=0`, `cliente_restaurado=True`, `arquivos_originais=True`, `client_changed=false`), probe
externo `%LOCALAPPDATA%\WYD\automacoes\bin\probe-r-controle.ps1`. **Controle positivo na mesma
sessão:** `SendInput` com Enter (`0x0D`, 80 ms) abriu o chat, e duas injeções de `R` (`0x52`/scan,
80 ms, 120 ms entre elas) apareceram como `rr` no campo de entrada (`01-chat-aberto-chat.png` vazio,
`02-chat-rr-chat.png` com `rr`; `Esc` `0x1B` fechou em `03-chat-fechado-chat.png`); entre as marcas
`controle-chat-antes` e `controle-chat-depois` houve 0 B C2S, 0 B S2C e nenhuma linha no log do
servidor. Assim, a tecla `R` injetada chega à UI do cliente. **Em jogo (chat fechado):** `R` com
`0x52`/150 ms parado não gerou C2S/S2C nem linha no log entre `r1-idle-antes/depois` e
`r2-idle-antes/depois`; a diferença média do recorte de 120×130 px foi de 0,249/255 por canal em
`idle-antes-r1.png` × `idle-depois-r1.png` e 0,232/255 em `idle-antes-r2.png` ×
`idle-depois-r2.png`, contra 0,537/255 de linha de base em `idle-base-a.png` × `idle-base-b.png`
(sem mudança visual). Os três cliques em `(520,340)` (antes de `R`, depois de `R` e depois de `R`
de novo) enviaram `Action` (`0x036c`, 52 B) com `effect=0` e `speed=2` (ticks 12675, 19994 e
27251) mais `NoViewMob` (`0x0369`, 16 B; ticks 12686, 20008 e 27261), e o servidor registrou
`result=passo sessao=287` em `(2096,2094)`, `(2096,2092)` e `(2096,2090)` (2 unidades por clique).
Foram capturados 64 quadros por clique em 0–~2,4 s do mesmo recorte (origem 340,195; intervalo
mediano de 32–35 ms, mín. 24 ms, máx. 70 ms) e medidos a mudança quadro a quadro média por canal
(0–255): no clique antes de `R`, `>5` de 58 a 1436 ms, `<1` em 1480 ms e máxima 16,63; depois de
`R`, `>5` de 30 a 1425 ms, `<1` em 1456 ms e máxima 16,50; depois do segundo `R`, `>5` de 31 a
1416 ms, `<1` em 1448 ms e máxima 15,11. A correlação das curvas de mudança entre 0 e 1500 ms (grade
de 25 ms) foi 0,868 (`default`×`r1`), 0,885 (`r1`×`r2`) e 0,895 (`default`×`r2`), com diferença
média absoluta de 1,27, 1,30 e 1,09. Nas folhas de contato `sheet-a.png`/`sheet-b.png` (0–1500 ms),
as poses foram visualmente iguais nas três séries (mesmo ciclo de passada), sem animação de corrida
distinta. Não foi medido `Action.speed != 2`; o teste não distingue se o cliente não trata `R` em
jogo ou se `R` não tem efeito visual nesse estado. Após a sessão, o Aprendiz ficou em `pos_x=2096,
pos_y=2090`, `recall=2096/2096`, `version=43`; a posição foi restaurada para `2096/2096` em
`2026-12-21T22:23:13Z` (`lacunas.md` §39).

**Binário (`WYD.exe`, análise estática, `V`).** O PE32 i386 importa `DINPUT8.dll`
(`DirectInput8Create`) e `USER32` (`GetAsyncKeyState`, `GetKeyState`); o único GUID de dispositivo
DirectInput embutido é `GUID_SysMouse` (VA `0x604cac`, arquivo `0x204cac`, referenciado em
`0x4b4cec`/`0x4b4ced`); não há `GUID_SysKeyboard` no arquivo. Teclado entra por mensagens de
janela: `WndProc` em `0x54e1fa` chama `0x54bfbd`; `WM_KEYDOWN` (`0x100`) em `0x54c62f` chama
`0x4b5803` e `WM_KEYUP` (`0x101`) em `0x54c88f` chama `0x4b584b`; ambos gravam/limpam o estado no
array em `[0x277c018]+0x170` (array em `+0x34`, índice pelo VK) quando o objeto UI em `[0x277c024]`
está presente e notificam sua vtable (`+0x10`/`+0x14`); `WM_CHAR` (`0x102`) em `0x54c966` chama
`0x4b5893` (`vtable+0x18`). Fora o teste de repetição dentro dessas duas rotinas, o array de
estado não é lido; o ponteiro `0x277c024` vem de `[app+0x178]` em `0x54d580`. Não foi identificado
caminho de movimento por teclado, e isso é compatível com o medido: o teclado vai para a UI/chat e
o movimento observado vem do clique do mouse.

**Limites.** Só foram medidos os métodos e teclas acima, na conta/personagem citados (Aprendiz,
cliente 7662, servidor local); não foram medidos teclas combinadas, repetição/segurar por mais de
700 ms, outro mapa ou outra versão do cliente. A análise estática não prova a execução de todos
os caminhos; a captura continua sem aceite e sem segunda leitura independente.

#### 7.3.8 Barra de skills do Aprendiz e alinhamento do seed — 2026-12-22

**Escopo medido (`V`).** Sessões reais do cliente 7662 no servidor local de canal 1
(`127.0.0.1:18281`, `health`/`ready` em `17101`), conta `teste01`, Aprendiz (personagem 4, slot 0),
com o probe externo `%LOCALAPPDATA%\Temp\probe-skill3.ps1` (fora do repositório e de `wyd-ops`).
Evidências fora do repo em `%LOCALAPPDATA%\WYD\automacoes\evidencias\skill-20261222-215106` e
`%LOCALAPPDATA%\WYD\automacoes\evidencias\skill-20261222-220559`.

- **Depois das correções de cabeçalho e de lista:** na sessão `skill-20261222-215106`, `05-mundo.png`
  mostrou a barra inferior com 4 ícones (antes, a evidência antiga `crop-aprendiz.jpg` mostrava 8
  ícones duplicados) e `06-skill.png` mostrou a janela de skills com 2 skills aprendidas na linha
  `Confiança`. Isso reproduziu a incoerência restante do seed: `learned_skill_mask=3` e atalhos
  `[1,5,8,12]` para um Aprendiz sem skills suficientes para os quatro atalhos.
- **Depois de alinhar o seed ao personagem inicial:** o Aprendiz passou a `learned_skill_mask=0`,
  `character_short_skill` com `255` nos quatro slots e sem linhas em
  `character_skill`/`character_learned_skill` (`lacunas.md` §42; `plano-seeds-dev.md`). A sessão
  `skill-20261222-220559` fechou com ficha `completa=True`, `motivo=stop`, `verify=0`, `restore=0`,
  `cliente_restaurado=True`, `arquivos_originais=True` e certificado do bruto
  `ffe0c10ffca625935d23b20bb8b2e6bff59a4fd0efb58b8e7f328ab045884029`.
  `05-mundo.png` mostra a barra inferior sem nenhum ícone; `06-skill.png` mostra a janela
  `Técnicas` com as grades vazias (o diálogo `Informação` do NPC sobreposto não contém skill).
- **Banco após a sessão:** Aprendiz id 4 com `learned_skill_mask=0`, atalhos
  `255/255/255/255`, 0 linhas em `character_skill` e 0 em `character_learned_skill`; `character`,
  `status` e `scores` preservados.

**Limites.** As duas sessões são validação visual local, não captura aceita: seguem sem segunda
leitura independente e sem anonimização aprovada. O probe externo usa cliques e teclas na janela
(`AREA=3,26,800,600`) e não foi movido para o repositório.

## 8. Como re-medir

```bash
find wyd-client/files -type f | wc -l
du -sh wyd-client/files
sha256sum wyd-client/files/client.zip wyd-client/files/client/WYD.exe
```

Se qualquer número divergir do §3–§5, este registro está vencido: a atualização é de quem mediu, com
data nova — não se corrige número sem rodar o comando.

## 9. `ItemList.bin` e `Itemname.bin`

O layout dos dois arquivos está provado campo a campo, com todos os 140 B do registro do `ItemList` e
os 68 B do `Itemname` atribuídos, em
[`docs/specs/formato-itemlist-e-itemname.md`](docs/specs/formato-itemlist-e-itemname.md). A página traz
as contagens, os domínios de valor, o charset e as 54 divergências entre os dois arquivos, cada uma com
`V` e data. Este registro não repete número: cita.

A semântica de enums do motor está fechada em `LCLI-06` (2026-12-03): ids de efeito, bits de `pos`,
`unique` como código de comportamento, `grade` N/M/A/Le e nome vencedor `ItemList.Name`. O resíduo
(`unique` 145…148 e blocos de `extra`) segue opaco e não é semeado.

O `InitItem.bin` tem página própria — [`docs/specs/formato-inititem.md`](docs/specs/formato-inititem.md)
— com a conta, a codificação e a semântica contra o servidor (2026-11-27; fechada em 2026-12-03). Este
registro não repete número: a página mostra que o binário é **espelho de uma tabela do servidor**
(`TMSRV/Run/InitItem.csv`, string medida no `WYD.exe` do build-alvo), que `PosX`/`PosY`/`ItemIndex`/`Rotate`
são as quatro colunas e que `CreateItem` cria item de chão. Não é loja de NPC, registro de minimapa nem
eixo de classe. `LCLI-07` **fechou em 2026-12-03**; só o ângulo visual de `Rotate` `0…3` segue aberto,
sem bloquear o seed.
