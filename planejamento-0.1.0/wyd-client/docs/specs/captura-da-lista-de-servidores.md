# Captura da lista de servidores — o que a célula 0 significa e em que porta o cliente disca

> Pergunta: "como capturar do cliente 7662, com evidência datada, o significado da célula 0 do `serverlist.bin` e a porta em que cada canal é discado, fechando `Q-LC-1` e `Q-LC-2`?"
> Público: QA, dono do `wyd-client`, dono do `wyd-launcher`, `wyd-protocol` (segunda leitura)
> Dono: equipe do `wyd-client` (procedimento); as perguntas `Q-LC-1`/`Q-LC-2` são do `wyd-launcher`
> Base: `planejamento-0.1.0/wyd-launcher/docs/specs/lista-de-canais.md`; `lacunas.md` `LCLI-03`/`LCLI-04`; `registro-do-cliente.md` §2; `deprecated/docs/cliente/formatos.md` §3–§4.1; `deprecated/crates/wyd-launcher/core/src/serverlist.rs`
> Revisado em: 2026-12-06

**Estado:** proposto (2026-12-02) — **procedimento escrito e não executado; decisão B (captura nova) em 2026-12-06.**

Nenhuma linha desta página afirma o que o cliente faz: as tabelas de §4 e §9 têm a coluna de
resultado **vazia por construção**, e é assim que elas ficam até existir ficha assinada. O que o
legado mapeia entra como **hipótese (`H`)**, com arquivo e linha de onde saiu; a captura é o que
fecha `Q-LC-1` e `Q-LC-2`. Um resultado sem screenshot e sem log é falha de procedimento, não
evidência.

## 1. O que precisa ser respondido

| ID | Pergunta | Onde ela mora | O que a fecha |
|---|---|---|---|
| `Q-LC-1` | A célula 0 de cada grupo é lida como **código** ou como **texto** (URL)? O cliente mostra os 10 grupos ou só os preenchidos? | [§6 de `lista-de-canais.md`](../../../wyd-launcher/docs/specs/lista-de-canais.md#6-o-que-continua-aberto) | variantes `V1`–`V5` desta página, com tela e log |
| `Q-LC-2` | O cliente **disca uma porta fixa** ou lê porta do host? De onde vem a porta? | [mesma seção](../../../wyd-launcher/docs/specs/lista-de-canais.md#6-o-que-continua-aberto) | variantes `P1`–`P2`, com log de listener |

O legado não fecha nenhuma das duas: `AGENTS.md` §3 põe `deprecated/` no nível 4, que **inspira e
não decide**. Um comportamento medido lá em 2026-11-08 é `H` até ser reproduzido aqui com data,
máquina, cliente e artefato anexados.

**Disciplina de captura que vale aqui:** `LCLI-03` (o operador é nomeado na ficha e a segunda
leitura é de outra pessoa, o QA designado — nunca quem capturou) e `LCLI-04` (a ferramenta nova de
captura em `wyd-client/tools/` **existe desde 2026-12-03**: `wyd-captura start|mark|status|stop|abort|restore|verify`;
o passo a passo manual abaixo continua como procedimento de evidência e o harness do legado serve só
como referência operacional). Esta captura é **pré-login**: não abre conta, não
digita senha e não grava sessão de jogador.

## 2. O que o legado mapeia (hipótese, com a fonte lida)

Tudo nesta tabela foi **lido no código/documento legado em 2026-12-02** e continua sendo `H`: a
árvore `deprecated/` é nível 4 (`AGENTS.md` §3), então **inspira e não decide**. A coluna "H" é o que
ainda precisa da captura; nenhuma linha desta página é leitura verificada do cliente.

| # | Hipótese sobre o cliente 7662 | De onde saiu (legado) | O que a refutaria |
|---|---|---|---|
| `H1` | Grade `10 × 11 × 64 B` = 7040 B, ordem grupo-maior (`(grupo × 11 + canal) × 64`), célula ASCII terminada em NUL | `deprecated/crates/wyd-launcher/core/src/serverlist.rs` (`GROUP_COUNT`, `CHANNEL_COUNT`, `ADDR_LEN`, `build`/`decode`); `deprecated/docs/cliente/formatos.md` §4 | arquivo de outro tamanho ou deslocamento que a tela leia |
| `H2` | Cada byte da célula é **somado** de `obfuscationKey[63 - i]` na geração e subtraído na leitura | `serverlist.rs` (`OBFUSCATION_KEY`, `build`, `decode`); `formatos.md` §4 | um `.bin` em ASCII puro que a tela leia |
| `H3` | Célula 0 = **URL de status** (`http://host/serv00.htm`), no máximo **32 caracteres**; acima disso o cliente não lista nada | `formatos.md` §4 (`32 caracteres` medido); `serverlist.rs` (`STATUS_URL_MAX`) | `V2`/`V4` listando canais sem URL, ou `V3` listando com 33 |
| `H4` | Células 1..10 = **host do canal**; a porta é **8281 fixa** e porta dentro da célula é inválida | `formatos.md` §4; `serverlist.rs` (`ChannelWithPort`) | `P1` com sonda chegando em outra porta, ou `P2` conectando |
| `H5` | Quem decide **quais linhas** a tela desenha é o `sn.bin` (143 B: 11 nomes de 9 B + 11 `int32` LE no offset 99; slot 0 reservado com contador `canais + 1`, slot `N` com contador `N + 1` = grupo `N`) | `formatos.md` §3 | tela desenhando linha que o `sn.bin` não pediu, ou ignorando a que pediu |
| `H6` | O cliente faz `GET` da célula 0 na porta **80** (WinInet, uma leitura de 0x400 B) e o corpo é **numérico** por canal, lido por `sscanf("%d")`; vírgula quebra a leitura | `formatos.md` §4.1 | corpo `0\n0\n` não aparecendo, ou CSV funcionando |
| `H7` | Antes do TCP, o cliente manda um datagrama UDP de **4 bytes** (`01 02 03 04`) ao host do canal e só habilita `Conectar` com o eco | `formatos.md` §4.1; `deprecated/tools/client/captura-sessao.ps1` (listeners 8281 + 80) | `Conectar` habilitado sem eco, ou sonda em outra porta |

## 3. Ambiente e pré-requisitos

| Item | Regra |
|---|---|
| Cliente | cópia de `wyd-client/files/client` (payload local, fora do git); `WYD.exe` com `sha256` `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`, igual ao `registro-do-cliente.md` §2 — conferir **antes** e registrar |
| Máquina | Windows com o cliente funcional; anotar versão do Windows, data/hora com fuso e nome da máquina |
| Privilégio | `H`: o cliente declara `requireAdministrator` no manifesto (harness legado); abrir elevado de qualquer forma |
| Porta 80 | livre na máquina, ou redirecionada; o `serv00.htm` é servido nela (`H6`) |
| Endereços | `127.0.0.1` e aliases de loopback (`127.0.0.2`, `127.0.0.3`) para um host por canal (`H4`) |
| Isolamento | sem conta real, sem servidor de produção, sem tráfego de terceiros; a captura para na tela de servidores (pré-login) |
| Backup | copiar `serverlist.bin`, `sn.bin` e `serverlist.txt` originais e o `sha256` de cada um antes de qualquer escrita |

## 4. Variantes — cada uma separa uma hipótese

Os valores abaixo são **entradas de teste**, não resultado. `127.0.0.1/serv00.htm` tem 31
caracteres; `http://127.0.0.1:8080/serv00.htm` tem 33 — é o par que testa o limite de 32 (`H3`).

| ID | Célula 0 | Canais 1..2 | `sn.bin` | Hipótese testada | Predição do legado (`H`) | Resultado (preencher na captura) |
|---|---|---|---|---|---|---|
| `V1` | `http://127.0.0.1/serv00.htm` (31) e HTTP 200 com corpo `0\n0\n` | `127.0.0.1`, `127.0.0.2` | slot 0 = 3; slot 1 = 2 | linha de canal aparece e o contador vem do corpo | duas linhas de canal, contador `0`, `Conectar` habilita só com eco UDP | |
| `V2` | `0` (não é URL) | iguais a `V1` | igual a `V1` | célula 0 **não** é código numérico disfarçado | canais continuam listados; coluna de status fica inválida/vazia | |
| `V3` | `http://127.0.0.1:8080/serv00.htm` (33) | iguais a `V1` | igual a `V1` | limite de 32 caracteres | **nada** é listado | |
| `V4` | vazia (64 zeros) | iguais a `V1` | igual a `V1` | célula 0 é obrigatória? | legado não mede — observar sem predição | |
| `V5` | grupo 1 e grupo 2 com URL de 31 cada | grupo 1: `.1`/`.2`; grupo 2: `.3`/`.4` | slot 0 = 3; slot 1 = 2; slot 2 = 3 | quantos grupos a tela mostra | dois servidores listados, cada um com dois canais | |
| `P1` | como `V1` | só `127.0.0.1` | slot 0 = 2; slot 1 = 2 | porta do canal (`H4`) | sonda UDP `01 02 03 04` chega em **8281**, não em 8299 | |
| `P2` | como `V1` | `127.0.0.1:8299` (fora do validador legado) | slot 0 = 2; slot 1 = 2 | porta dentro da célula é parseada? | nenhuma sonda, ou sonda em 8281 (host inválido) | |

`V2`, `V3`, `V4` e `P2` **não passam** pelo validador do gerador legado (ele recusa URL não-`http`,
URL acima de 32 e host com `:`). Para essas variantes, gere o `.bin` com o mesmo algoritmo de `H1`/
`H2` a partir de um diretório temporário e anexe o texto do gerador à ficha:

```text
para cada célula preenchida:
  slot = (grupo * 11 + canal) * 64
  escreva o ASCII do valor no slot, com o resto da célula em 0x00
para cada célula (inclusive as vazias):
  para i em 0..64: byte[slot + i] = (byte[slot + i] + key[63 - i]) mod 256
onde key é a tabela de 64 bytes de `OBFUSCATION_KEY`
```

## 5. Passo a passo

1. **Preparar e medir o estado inicial.** Crie `evidencias/AAAA-MM-DD-lista-de-servidores/`.
   Copie `serverlist.bin`, `sn.bin` e `serverlist.txt` para `originais/` e grave
   `sha256sum` (ou `Get-FileHash -Algorithm SHA256`) de cada um, mais o do `WYD.exe`.
2. **Subir os observadores.** Um servidor HTTP em `127.0.0.1:80` servindo `serv00.htm` com o corpo
   `0\n0\n` (uma linha por canal, conforme `H6`) e **dois** listeners UDP — `8281` e `8299` — que
   gravam, por datagrama, hora, IP:porta de origem e os bytes em hex. Guarde o log de acesso HTTP.
3. **Gerar a variante.** Para `V1`, `V5` e `P1`, use o gerador de referência do legado
   (`deprecated/tools/client/serverlist.mjs`) sobre um registro `<grupo> <canal> <endereço>` no
   diretório temporário, com `--out` e `--sn-out`. Para as demais, use o gerador mínimo de §4.
   Registre o `sha256` dos arquivos gerados **antes** de instalar.
4. **Instalar com backup.** Copie a variante para `client/serverlist.bin` e o `sn.bin`
   correspondente; regrave os `sha256` já instalados. Nunca edite o `.bin` no lugar.
5. **Abrir o cliente elevado** e parar na tela de seleção de servidor. Grave **vídeo curto** da tela
   e **screenshot** com o relógio do sistema visível (ou o carimbo do arquivo). Para `P1`/`P2`,
   selecionar o canal e clicar em `Conectar` para disparar o TCP, mantendo os listeners no ar.
6. **Fechar o cliente**, parar os listeners e os logs, e **decodificar** o que ficou instalado:
   `node deprecated/tools/client/serverlist.mjs --print client/serverlist.bin` e
   `--sn client/sn.bin`; salve as duas saídas como texto.
7. **Restaurar** os originais de `originais/` e conferir que os `sha256` voltaram aos do passo 1.
8. **Preencher a ficha** (§9) com o que foi observado em cada variante e conferir que cada linha tem
   screenshot **e** log correspondentes.

## 6. O que gravar, arquivo por arquivo

| Arquivo | Como é produzido | Por que é evidência |
|---|---|---|
| `ficha.md` | §9 preenchida à mão | liga data, operador, ambiente e veredito |
| `WYD.exe.sha256.txt` | `sha256sum`/`Get-FileHash` | prova qual build foi capturado |
| `serverlist-<variante>.bin` + `.sha256` | gerado no passo 3 | prova a entrada exata que a tela leu |
| `serverlist.decodificado.txt` | `--print` do passo 6 | prova o que estava nas células, sem ofuscação |
| `sn.bin` + `sn.decodificado.txt` | cópia + `--sn` | prova quais linhas o cliente foi mandado desenhar (`H5`) |
| `serv00.htm` + `http.log` | servidor local do passo 2 | prova o corpo e o `GET` (`H6`) |
| `udp-8281.log`, `udp-8299.log` | listeners do passo 2 | prova a porta da sonda (`H4`, `Q-LC-2`) |
| `tela-<variante>.png` | screenshot do passo 5 | prova o que foi desenhado (`Q-LC-1`) |
| `tela-<variante>.mp4` | gravação curta do passo 5 | prova a ordem (linha aparece/desaparece) |
| `ambiente.txt` | `ver`, fuso, data/hora, máquina | torna o número e a tela datados e reproduzíveis |

Nada disso entra no git: `.exe`, `.bin` e captura de tela são artefato local, como
`wyd-client/files/`. O que entra no repositório é **texto**: a ficha, os `.txt` decodificados e os
`sha256`, e só depois da segunda leitura.

## 7. Como anexar a evidência datada

1. Nomeie a pasta `evidencias/AAAA-MM-DD-lista-de-servidores/` e liste no topo da `ficha.md` o
   `sha256` de **todos** os arquivos dela.
2. Comente na issue `#147` (a dona da lista de canais no `wyd-launcher`) com: link da pasta, data, máquina, o `sha256` do
   `WYD.exe` e o veredito de `Q-LC-1`/`Q-LC-2` em uma linha cada.
3. O QA designado faz a **segunda leitura** na mesma pasta e assina a ficha (`LCLI-03`); quem
   capturou não assina a segunda leitura.
4. Só então [`lista-de-canais.md`](../../../wyd-launcher/docs/specs/lista-de-canais.md#6-o-que-continua-aberto) recebe a linha datada em `Q-LC-1`/`Q-LC-2`, com o link da
   ficha. Sem isso, as duas perguntas continuam abertas e a proposta de byte continua `P`.
5. Se a captura falhar, a ficha registra **falha** e o motivo (cliente não abriu, porta 80 ocupada,
   tela preta). Falha não vira conclusão e não autoriza "ajustar" o resultado.

## 8. Regra de decisão — o que cada observação permite concluir

| Observação (com tela **e** log) | Conclui |
|---|---|
| `V1` lista os dois canais com contador `0` e `V3` (33 caracteres) não lista nada | célula 0 é **URL de texto** com limite de 32 — `H3` confirmada, `Q-LC-1` = texto |
| `V2` (célula 0 = `0`) continua listando os canais com os mesmos hosts | o host vem das células 1..10 e a célula 0 não é código numérico — `Q-LC-1` = texto (ou irrelevante para a lista) |
| `V2` passa a listar contadores `0`/`1` conforme o número escrito | a célula 0 também é lida como número — `Q-LC-1` fica **ambígua**; repetir com outro número e registrar as duas leituras |
| `V4` (célula 0 vazia) lista os canais | a célula 0 não é obrigatória para desenhar a lista; registrar como fato novo |
| `V5` mostra os dois grupos, com dois canais cada | a tela segue o `sn.bin`, não "os 10 grupos" fixos — responder a segunda metade de `Q-LC-1` |
| `P1` recebe `01 02 03 04` só em `8281` | porta fixa **8281** — `Q-LC-2` = fixa, `H4` confirmada |
| `P1`/`P2` recebem a sonda em `8299` | a porta é lida do host — `Q-LC-2` = variável, `H4` refutada |
| `P2` não gera sonda em porta nenhuma | host com `:` não é parseado; registrar o sintoma exato |
| cliente não chega à tela, tela preta ou log vazio com `Conectar` habilitado | **inconclusivo**: defeito de ambiente, não resultado; corrigir e repetir |

## 9. Ficha de captura (modelo)

```text
# Ficha — lista de servidores (Q-LC-1 / Q-LC-2)

Data e hora (com fuso):
Máquina / Windows:
Operador:
Segunda leitura (QA, nome diferente do operador):
WYD.exe sha256:
serverlist.bin original sha256:
sn.bin original sha256:
Porta 80 livre? ( ) sim ( ) não — como foi servida:
Aliases de loopback usados:

## Variantes executadas

| ID | arquivo instalado (sha256) | tela | log | observação | veredito |
|---|---|---|---|---|---|
| V1 |  |  |  |  |  |
| V2 |  |  |  |  |  |
| V3 |  |  |  |  |  |
| V4 |  |  |  |  |  |
| V5 |  |  |  |  |  |
| P1 |  |  |  |  |  |
| P2 |  |  |  |  |  |

## Veredito

Q-LC-1 (código ou texto; grupos exibidos):
Q-LC-2 (porta fixa ou variável; de onde vem):
Hipóteses refutadas:
Hipóteses confirmadas:
O que ficou inconclusivo e por quê:

## Artefatos (sha256)

(listar cada arquivo da pasta)
```

## 10. Limites deste procedimento

- Não decide a semântica dos números do `serv00.htm` além de "contador por canal" (`formatos.md`
  §4.1 marca isso como `UNVERIFIED`), nem o efeito de contadores acima de 500.
- Não decide HTTPS, mais de 10 grupos, outro build do cliente ou o `serverlist.bin` de 7044 B com
  cabeçalho visto em cliente de terceiro.
- Não é captura de protocolo: não abre conta, não envia login e não grava tráfego de jogador; as
  regras de `LPRT-*` continuam no `wyd-protocol`.
- Não substitui a ferramenta de `LCLI-04`: enquanto ela não existir, este é um procedimento manual,
  e a ficha é o artefato que a futura ferramenta deve produzir.

## 11. Decisão do dono — o legado de 2026-11-08 não vale como evidência

`deprecated/docs/cliente/formatos.md` registra uma **medição de 2026-11-08** no cliente 7662: URL de
31 caracteres lista, URL de 36 não lista e `host:porta` na célula não conecta. Isso responde
`Q-LC-1`/`Q-LC-2` na prática, mas a fonte está no nível 4 de `AGENTS.md` §3: **inspira, não decide**.
**Decisão do dono (2026-12-06): B — exigir a captura nova.** A opção A (aceitar o legado de
2026-11-08) foi **recusada**; a formulação anterior — "segue em aberto" — fica **superada em
2026-12-06**; esta página registra a decisão e mantém o procedimento como o caminho de fechamento.

| Opção | O que acontece | Custo | Efeito |
|---|---|---|---|
| **A — aceitar o legado como exceção (recusada em 2026-12-06)** | registrar a medição de 2026-11-08 como evidência aceita por decisão, com data e link do documento legado, e fechar `Q-LC-1`/`Q-LC-2` sem captura nova | nenhuma execução; exige a decisão escrita e a segunda leitura de quem aceitar | as perguntas fecham por exceção, não por verificação desta árvore; este procedimento continua valendo para o build real e para o futuro |
| **B — exigir a captura nova (decidida em 2026-12-06)** | executar §4–§7 neste repositório e fechar as perguntas com ficha datada e segunda leitura | uma sessão de captura com o cliente elevado, porta 80 e os dois listeners UDP; uma revisão do QA | as perguntas fecham com observação datada desta árvore, que é o caminho que esta página descreve |

A decisão existe: **B**. `Q-LC-1` e `Q-LC-2` seguem abertas até a ficha datada e nenhuma linha desta
página afirma o comportamento do cliente.

## 12. Estado

**2026-12-02:** o procedimento não foi executado — nenhuma ficha assinada existe nesta árvore, então
`Q-LC-1` e `Q-LC-2` seguem abertas, a proposta de byte de `lista-de-canais.md` segue `P` e esta
página fica `proposto` até a primeira captura.

**2026-12-06:** decisão B — captura nova; a medição de 2026-11-08 do legado **não** é exceção. O
procedimento continua não executado; `Q-LC-1`/`Q-LC-2` seguem abertas até a ficha assinada.

## Referências

- Perguntas e proposta de byte: [`lista-de-canais.md`](../../../wyd-launcher/docs/specs/lista-de-canais.md) §6 e §9.
- Cliente medido: `planejamento-0.1.0/wyd-client/registro-do-cliente.md` §2.
- Captura e segunda leitura: `lacunas.md` `LCLI-03`, `LCLI-04`, `LPRT-10`.
- Legado (referência, nível 4): `deprecated/docs/cliente/formatos.md` §3–§4.1;
  `deprecated/crates/wyd-launcher/core/src/serverlist.rs`;
  `deprecated/tools/client/serverlist.mjs`; `deprecated/tools/client/captura-sessao.ps1`.
