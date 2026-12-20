# `wyd-client` — registro medido do cliente local

> Pergunta: "o que já foi medido do cliente real, com que comando e o que essa medição **não** prova?"
> Público: pesquisa (RE), arquitetura e QA
> Dono: equipe do `wyd-client`
> Base: `LPRT-10` (processo de captura), `goldens/como-capturar.md` (procedimento)
> Revisado em: 2026-12-19 (seção 7.2: confirmação após o ajuste de render target, ainda sem socket antes do login)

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
| endpoint que aceita a conexão do cliente | existe: peer da opção A, `ECAP` e CLI no `wyd-server` (`lacunas.md` §5/§6); captura ainda não executada | operador/ambiente |
| ficha de origem + anonimização | processo decidido (`LPRT-10`); QA designado: **Lucas Cantarelli** (dono do produto), que **não é o operador**; quem captura não assina; o nome do operador entra na ficha quando ela existir | `LCLI-03` fechada em 2026-12-16 como registro |
| primeira captura aceita | **0 capturas** (tentativas medidas em 2026-11-26 e 2026-12-19 sem conexão CPSock; §7.1/§7.2) | operador nomeado, ficha datada, `capture.wydcap`/`capture.sha256` e segunda leitura |

O endpoint e a ferramenta existem; a captura ainda não foi executada. Por isso `LPRT-03` e `LPRT-06`
foram fechadas em 2026-12-16 como decisão de escopo/registro, mas a prova de byte e o golden seguem
pendentes até a ficha datada e a segunda leitura; nenhuma delas foi respondida por estimativa. `LPRT-09`
não esperou captura: fechou por decisão de alvo em 2026-11-23.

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
