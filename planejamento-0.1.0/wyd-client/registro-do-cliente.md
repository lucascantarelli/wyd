# `wyd-client` — registro medido do cliente local

> Pergunta: "o que já foi medido do cliente real, com que comando e o que essa medição **não** prova?"
> Público: pesquisa (RE), arquitetura e QA
> Dono: equipe do `wyd-client`
> Base: `LPRT-10` (processo de captura), `goldens/como-capturar.md` (procedimento)
> Revisado em: 2026-12-21 (seção 7.3: capturas reais medidas — A1 incompleta e completa, F-login/F-personagem/F-cena; nenhuma captura aceita, sem segunda leitura independente)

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
| primeira captura aceita | **0 capturas aceitas** (32 sessões com bruto medidas em §7.3: 28 incompletas e 4 completas; nenhuma tem segunda leitura) | operador nomeado, ficha datada, `capture.wydcap`/`capture.sha256`, anonimização e segunda leitura |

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
(2026-12-21). Nenhum `capture.wydcap` foi editado; `sha256sum -c capture.sha256` conferiu todos os
brutos que têm esse arquivo. Nenhum bruto entrou no repositório; não houve commit nem push.

**Resumo.** 32 sessões com `capture.wydcap` medidas: **28 incompletas e 4 completas**
(`complete=true`, `reason=stop`). As completas são `captura-login-2026-12-20-13`,
`captura-personagem-2026-12-20-14`, `captura-cena-2026-12-20-15` e `a1-7662-2026-12-21-01`.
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
criar o teste consumidor; (4) fechar as lacunas de conteúdo de `F-personagem` (sem `CharacterLogin`) e
`F-cena` (sem marcas de cena/troca de mapa); (5) descarte do bruto 30 dias após a segunda leitura.
Enquanto isso, o catálogo continua vazio e `LPRT-03`/`LPRT-06` seguem fechadas apenas como
escopo/registro.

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
