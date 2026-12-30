# Lista de canais — `serverlist.bin`: célula de status e codificação do host

> Pergunta: "como o launcher monta o `serverlist.bin`: o que vai na célula 0 de cada grupo, como um host ocupa 64 B e o que ele recusa antes de escrever?"
> Público: desenvolvimento do launcher, `wyd-portal` (fonte da lista), `wyd-server` (presença), QA
> Dono: equipe do `wyd-launcher`; **aceite do byte é do dono do sistema**
> Base: `docs/proposta-decisoes-launcher.md` (`Q-LCH-2` = A); `lacunas.md` `LLCH-02`; `docs/specs/requisitos.md` `RF-LCH-005`; `docs/planos/reorganizacao-em-camadas.md`; `crates/wyd-db/migrations/0007_game_session.sql`; `crates/wyd-db/migrations/0023_views.sql`
> Revisado em: 2026-12-29

**Estado:** proposta de byte (2026-12-02) com implementação F2/L1 existente (2026-12-15) e fluxo de sync de canais existente (2026-12-29, `V`): `Q-LC-1`/`Q-LC-2` aguardam captura do cliente; `Q-LC-3` segue decidida em 2026-12-06 e `Q-LC-4` foi atualizada em 2026-12-29 (sync grava somente `serverlist.bin` e `sn.bin`, sem `serverlist.cache.json`). O byte da célula 0 e a porta do host ainda são **proposta do autor desta página, não decisão do dono**; não bloqueiam `L1`–`L6`.

**Autor da proposta:** agente, a pedido do dono, em 2026-12-02. **Quem aceita:** dono do
`wyd-launcher`. Tudo o que é escolha de byte está marcado como **proposta** (§2–§5) e numerado
(`E1`–`E9`) para o dono aceitar ou corrigir item a item; o que só uma captura do cliente ou uma
decisão do dono fecha está em §6, com o impacto declarado.

**Código existente:** `crates/wyd-launcher/src/adaptador/formato/serverlist/` implementa encode/decode de `serverlist.bin` e
`sn.bin` (fachada `serverlist.rs`), e desde 2026-12-15 a `L1` fixa o encoder igual ao golden byte a byte e as recusas de tamanho,
endereço (≤ 63 B), grupo/canal fora da grade, slot fora de 1..10, nome > 8 B e servidor ausente
(`tests/contrato/serverlist_golden.rs`, `tests/integracao/serverlist_integracao.rs`). O código atual
valida comprimento e coordenadas, e o fluxo de canais em
`crates/wyd-launcher/src/aplicacao/sincronizar_canais.rs` aplica as regras de conteúdo de `E9` e a
escrita atômica por arquivo de `E4` (`V`, 2026-12-29). Esse fluxo consulta `/api/canais` e grava
**somente** `serverlist.bin` e `sn.bin`; não grava `serverlist.cache.json` nem `serverlist.txt`
(`V`, 2026-12-29). A fonte HTTP está em `adaptador/http/canais.rs`, a porta em `porta/canais.rs` e a
API fina em `api/canais.rs`; a janela chama o sync ao abrir, em Jogar, em Atualizar e no modo
`--sincronizar-canais`, e a UI mostra os canais lidos de `serverlist.bin`/`sn.bin`
(`crates/wyd-launcher-ui/src/main.rs`, `estado.rs`, `web/tela.js`; `V`, 2026-12-29). A célula 0 recebe
texto/URL na fixture dourada (`0 0 http://status.teste/serv00.htm`); a proposta `E5` de 1 byte de
estado não está aplicada e aguarda `Q-LC-1`/`Q-LC-2` por captura. A fase e o critério de saída estão
em `docs/planos/reorganizacao-em-camadas.md`.

## 1. O que já está decidido

Estes fatos não são propostos por esta página; ela os transcreve e aponta o dono.

| # | Fato | Fonte | Marca |
|---|---|---|---|
| F1 | A lista de canais e o estado vêm do **portal/publicação**, com **cache local** no launcher; o launcher gera o `serverlist.bin` a partir da última lista boa | `Q-LCH-2` = A (2026-11-23), `docs/proposta-decisoes-launcher.md` §Q-LCH-2 | `V` |
| F2 | O arquivo tem **10 × 11 × 64 B**: **célula 0 = status**, **células 1–10 = host** | mesma decisão | `V` |
| F3 | `game.server_channel` tem `group_id` 0–9, `channel` 0–10, `host` (texto não vazio), `status_url` (≤ 32 caracteres), `enabled`, `max_players`, `maintenance`, `role` ∈ {`normal`, `verde`} e `note` | `crates/wyd-db/migrations/0007_game_session.sql` linhas 2–25 | `V`, 2026-12-02 |
| F4 | O canal 0 é a **linha de status** do grupo: `ck_server_channel_jogavel` exige `max_players`, `maintenance` e `role` **nulos** no canal 0 e **preenchidos** nos canais 1–10 | mesmo arquivo, `ck_server_channel_jogavel` | `V`, 2026-12-02 |
| F5 | A presença viva é `game.v_live_session`, que expõe `group_id` e `channel` das sessões com `released_at IS NULL` | `crates/wyd-db/migrations/0023_views.sql` linhas 9–23 | `V`, 2026-12-02 |
| F6 | `RF-LCH-005` exige: "canal fora do ar oculto; cache local" | `docs/specs/requisitos.md` §RF-LCH-005 | `V` |
| F7 | O critério de pronto da entrega exige: "lista vazia mostra estado vazio" e "canal inválido é recusado" | issue do `wyd-launcher` | `V` |

A decisão `Q-LCH-2` fixou **fonte** e **dimensões**; ela mesma lista a página
`docs/specs/lista-de-canais.md` como custo ainda não pago e **não** fixa o byte. É essa lacuna que esta
página propõe fechar.

O "cache local" de F1/F6 é atendido pela última lista boa já gravada em `serverlist.bin`/`sn.bin`:
em falha da consulta, o sync preserva esses arquivos. Não existe arquivo de cache separado
(`serverlist.cache.json`) nem outro sidecar (`V`, 2026-12-29; `Q-LC-4` em §6).

## 2. Forma do arquivo — proposta

| # | Escolha proposta | Alternativa recusada | Por quê |
|---|---|---|---|
| `E1` | Arquivo de **7040 bytes fixos** (10 × 11 × 64), **sem cabeçalho**, **sem magic** e **sem campo de versão** | cabeçalho com `magic` + versão + contagem | o formato é do cliente, que já existe e não negocia cabeçalho; versão nova se resolve por release do launcher, não por byte extra |
| `E2` | Ordem **grupo maior**: célula do grupo `g`, canal `c` começa em `(g × 11 + c) × 64` | ordem canal maior (`(c × 10 + g) × 64`) | grupo maior mantém as 11 células de um grupo contíguas, que é como a lista é exibida e como o DDL indexa (`group_id`, `channel`) |
| `E3` | Lista vazia = **arquivo de 7040 bytes zero** (nenhum grupo, nenhum canal) | não escrever o arquivo; arquivo de 0 byte | 7040 zeros é o único valor que um leitor de célula entende como "nada aqui" sem precisar de caso especial de tamanho |
| `E4` | Escrita **atômica**: buffer completo em memória → temporário → `rename`; nada é escrito se qualquer validação falhar | escrever célula a célula | a mesma disciplina do patch em `crates/wyd-launcher/src/aplicacao/aplicar_atualizacao.rs` sobre `porta/arquivo.rs` (fachada `patch.rs`); arquivo meio escrito é lista corrompida no cliente |

## 3. Célula 0 — status — proposta

`E5`: a célula 0 carrega **1 byte de código de estado** no deslocamento 0 da célula e **63 bytes
`0x00`** no resto. O código é derivado da linha de canal 0 do grupo e da presença, nesta precedência:

| Código | Estado | Condição derivada do banco | Marca |
|---:|---|---|---|
| `0x00` | sem canal | não há linha em `game.server_channel` para `(group_id, 0)` | `P` |
| `0x01` | disponível | `enabled` e `maintenance = false` e presença `< max_players` | `P` |
| `0x02` | manutenção | `maintenance = true` | `P` |
| `0x03` | cheio | `enabled` e presença `>= max_players` | `P` |
| `0x04` | desabilitado | `enabled = false` | `P` |
| `0x05`–`0xFF` | reservado | não usado na `0.1.0`; o launcher nunca escreve | `P` |

Precedência de avaliação: **desabilitado (4) → ausente (0) → manutenção (2) → cheio (3) → disponível
(1)**. O grupo com `enabled = false` não deve ser anunciado como cheio nem como em manutenção.

`E6`: a contagem de presença é `COUNT(*)` em `game.v_live_session` por `(group_id, channel)`, no
instante da montagem; o número **não** vai para o arquivo — só o estado derivado.

**Por que 1 byte + zeros, e não texto:** se o cliente lê a célula como string terminada em NUL, ele vê
`""` (célula vazia) em vez de lixo; se lê como código, vê o código. Um texto descritivo ("Servidor
cheio") quebraria a primeira leitura e não teria código nenhum para a segunda. O que o cliente
realmente faz com o byte é **`H`** — ver `Q-LC-1` em §6.

## 4. Célula de host (canais 1–10) — proposta

`E7`: o host ocupa a célula como **ASCII imprimível (0x20–0x7E), terminado em `0x00`**, com o resto da
célula em `0x00`; cabem **até 63 bytes** de host mais o terminador. Nada de prefixo de tamanho, nada de
preenchimento com espaço.

`E8`: a célula guarda **só o host** — sem esquema (`http://`), sem porta, sem caminho, sem barra final.
O DDL não tem coluna de porta (`F3`), então inventar `host:porta` seria decidir dado que não existe.
Se o cliente exigir porta, é `Q-LC-2` (§6).

`E9`: antes de escrever qualquer byte, o launcher **recusa a lista inteira** (não a célula) quando
encontra:

| Situação | Por quê |
|---|---|
| host vazio | `ck_server_channel_host` já proíbe no banco; o launcher repete a checagem porque a fonte é o portal, não o banco |
| host com mais de 63 bytes | estouraria a célula e cortaria o host em silêncio |
| byte fora de 0x20–0x7E (espaço, controle, acento, NUL) | o cliente lê ASCII; acento é ambiguidade de encoding e NUL corta o host |
| `(group_id, channel)` fora de 0–9 / 1–10 | canal 0 é status e não recebe host; `channel > 10` não existe |
| mais de uma linha para o mesmo `(group_id, channel)` | a chave do DDL é única; lista duplicada é fonte inconsistente |

Host repetido em canais diferentes **é permitido** (o mesmo servidor pode aparecer em mais de um
grupo); a unicidade é por chave `(group_id, channel)`.

## 5. Fluxo do launcher — implementado no sync (`V`, 2026-12-29)

1. Consulta `GET /api/canais` do portal.
2. Se a consulta falhar, preserva `serverlist.bin` e `sn.bin` atuais e informa o erro; não lê cache em
   sidecar nem reescreve os arquivos com lista velha.
3. Valida a lista inteira pelas regras de `E9`.
4. Monta o `serverlist.bin` (7040 bytes) e o `sn.bin` dos grupos ativos; a célula 0 recebe o
   `status_url` do portal (a proposta `E5` de 1 byte de estado ainda não está aplicada; `Q-LC-1`).
5. Escreve cada arquivo por temporário + `rename` (`E4`), somente quando o conteúdo muda.
6. Lista vazia: grava `serverlist.bin` de 7040 bytes zero (`E3`).

O launcher grava **somente** `serverlist.bin` e `sn.bin`; não grava `serverlist.cache.json` nem
`serverlist.txt`. O `list_version` do portal fica apenas no relatório de sync e no log, e não controla
cache nem gatilho. A política de **quando** atualizar está em `Q-LC-4` (§6): abertura da janela, Jogar,
Atualizar e `--sincronizar-canais`, sem TTL.

**Exceção da captura ECAP (`V`, 2026-12-29):** quando o fluxo real de captura inicia o launcher, a
automação passa `WYD_LAUNCHER_SEM_CANAIS=1` ao processo do launcher. Nesse modo o launcher não
consulta nem grava `serverlist.bin`/`sn.bin`, porque o `wyd-captura start --adapter serverlist-7662`
é o dono temporário da lista de loopback e guarda os originais para restauração. Fora desse modo, a
política normal de `Q-LC-4` continua valendo e `launcher validar` segue sincronizando com o portal.

## 6. O que continua aberto

| ID | Dúvida | O que a resolve | Impacto se ficar aberta |
|---|---|---|---|
| `Q-LC-1` | O cliente lê a célula 0 como **código** ou como **texto**? Ele exibe os 10 grupos ou só os que têm host? | [captura do cliente](../../../wyd-client/docs/specs/captura-da-lista-de-servidores.md) (variantes `V1`–`V5`; **decisão de 2026-12-06: B — captura nova**, sem exceção de referência) | `E5` continua proposta até a ficha datada; a implementação atual grava o endereço textual na célula 0 (fixture dourada), então o significado exibido pelo cliente não está provado |
| `Q-LC-2` | O cliente precisa de **porta** junto do host? Se sim, qual e de onde vem? | [captura do cliente](../../../wyd-client/docs/specs/captura-da-lista-de-servidores.md) (`P1`/`P2`; **decisão de 2026-12-06: B — captura nova**) | enquanto aberta, a proposta `E8` grava só o host; o código atual grava o endereço recebido e um cliente que exija porta não conecta |
| `Q-LC-3` | O `status_url` (≤ 32 caracteres, `F3`) vai para o cliente ou é só do launcher/portal? | **decisão de 2026-12-06: A — só launcher/portal** | o cliente **não** recebe `status_url`; nenhuma célula nova e o formato não muda |
| `Q-LC-4` | Qual é a política de atualização da lista (gatilho, versão e cache)? | **decisão atualizada em 2026-12-29 (revisão do dono):** sem cache em sidecar e sem TTL; o launcher consulta o portal na abertura da janela, no Jogar, no Atualizar e em `--sincronizar-canais`, e grava somente `serverlist.bin` e `sn.bin`; `list_version` fica só no relatório/log; falha preserva os arquivos atuais e aparece no log/avisos; durante captura ECAP a automação usa `WYD_LAUNCHER_SEM_CANAIS=1` e o sync é preservado (§5, `V`, 2026-12-29) | a decisão de 2026-12-06 (TTL 300 s e `serverlist.cache.json`) fica superada; `E3`/`E4` continuam valendo |

**Superação (2026-12-06 e 2026-12-29):** a formulação anterior que deixava Q-LC-1/Q-LC-2 em aberto
("captura **ou** aceite do risco") e a que dizia que a política de cache não era desta página ficam
**superadas** pela decisão B (captura nova) e pela decisão A (TTL/gatilho/versão) de 2026-12-06. A
política de cache de 2026-12-06 A (TTL 300 s + `serverlist.cache.json`) foi superada pela revisão do
dono em 2026-12-29: o sync grava só `serverlist.bin` e `sn.bin`, sem sidecar.

O [procedimento de captura](../../../wyd-client/docs/specs/captura-da-lista-de-servidores.md) existe e
está `proposto` (2026-12-02), sem execução. **Decisão de 2026-12-06: B — captura nova.** A opção A
(aceitar a medição de 2026-11-08 de referência como exceção) foi **recusada**; o procedimento e a ficha
datada continuam sendo o caminho de fechamento.

**Regra de aceite com dúvida aberta:** esta página só vira `aceito` quando `Q-LC-1`/`Q-LC-2` fecharem
por captura datada (`E5`/`E8` valem como `P` até lá); a opção de aceitar o risco foi recusada em
2026-12-06. Sem a ficha, ela fica `proposto` quanto ao byte. A implementação da F2 já existe e a `L1`
(2026-12-15) fixou seus testes. **Verificação 2026-12-29 (`V`):** o fluxo §5 de consulta ao portal e
escrita de `serverlist.bin`/`sn.bin` existe em `crates/wyd-launcher/src/aplicacao/sincronizar_canais.rs`
e não grava `serverlist.cache.json`; a rota pública `/api/canais` existe no portal
(`wyd-portal/src/app/api/canais/route.ts`). `E1`–`E9` seguem proposta até o aceite do dono e a captura
datada de `Q-LC-1`/`Q-LC-2`. `Q-LC-3` (2026-12-06 A) e `Q-LC-4` (atualizada em 2026-12-29) estão
respondidas. **Prova real no Windows/cliente 7662 em 2026-12-29 (`V`):**
`wyd-automacao launcher validar --client-dir D:\wyd-client\client --canais-url http://127.0.0.1:3000/api/canais --json`
abriu o `WYDLauncher.exe`, usou `http://172.25.163.142:3000/api/canais` na queda do loopback,
sincronizou 2 canais em 1 grupo com o `list_version` do portal, mudou `serverlist.bin` de
`d835aef985d7256683f5370a526bf783c72a611cccb62eba714e483370e8cec0` para
`30548513beab3ddfc10b40160bd4304dfc3b96c57154b917167cb74851935c0a`, manteve `sn.bin`
(`6ab77fae68f77b29d53f1375c6eaeabe85728b21b8a8f0013d0bf99513cd047a`) e `Config.bin`
(`b33f86a14960eb0c9d671b7390cb6caf5026703a05e5afd9845fb68992694e47`) inalterados; evidência em
`%LOCALAPPDATA%\WYD\automacoes\evidencias\launcher-canais-20261229-160209` (fora do repositório).
O comando fica em `wyd-client/automacoes/src/wyd_automacao/cli/launcher.py` e o teste de regressão em
`wyd-client/automacoes/tests/unidade/test_launcher_canais.py`.

**Prova real do fluxo de login com captura ECAP em 2026-12-29 (`V`):**
`wyd-automacao login fluxo --ate personagens --client-dir D:\wyd-client\client --json` contra o
Compose local (`WYD_CAPTURE_HEALTH_URL=http://172.25.163.142/health`,
`WYD_CAPTURE_PEER=172.25.163.142:8281`) e `WYDLauncher.exe` reconstruído
(`43c58d5c4faf0776eab53ed6d9f7e6055787e7a44cb3e5714e976bdff3215838`) terminou com `ok=true`,
etapa `personagens`, ficha completa (13 registros, `164 B` C2S/`2020 B` S2C),
`cliente_restaurado=true`, `arquivos_originais=true` e `processos_limpos=true`. O ECAP adaptou
`serverlist.bin` de `d835aef9...` para `1bc70a86...`; o launcher registrou
`canais: sincronização preservada para a captura (WYD_LAUNCHER_SEM_CANAIS)` e
`jogar: cliente iniciado PID 23588`, sem sobrescrever a lista com `/api/canais`; o servidor local
respondeu `event=pin result=ok account=teste01 mode=conferido change=0` e
`event=login result=aceito account=teste01`. Ao final, `serverlist.bin` voltou a `d835aef9...`,
`sn.bin` permaneceu `6ab77fae...` e `Config.bin` permaneceu `b33f86a1...`; evidência em
`%LOCALAPPDATA%\WYD\automacoes\evidencias\fluxo-login-20261229-172839` e sessão em
`%LOCALAPPDATA%\WYD\automacoes\sessoes\auto-login-20261229-172839`. Para o `peer` remoto do WSL
(o ECAP exige loopback), a automação abre um túnel TCP loopback efêmero no próprio processo do
fluxo; o `start` do ECAP pode levar dezenas de segundos com muitas sessões antigas, por isso a
espera de `ready` na automação é de 90 s.

## 7. DoD de aceite desta página

- [ ] o dono aceita ou corrige **cada** escolha `E1`–`E9`, com a correção escrita nesta página
- [ ] `Q-LC-1` e `Q-LC-2` fechadas por [captura](../../../wyd-client/docs/specs/captura-da-lista-de-servidores.md) com ficha datada — **decisão de 2026-12-06: B**; a opção A (referência de 2026-11-08) foi recusada
- [ ] `Q-LC-3` e `Q-LC-4` respondidas — **decisão de 2026-12-06: A/A** (só launcher/portal; TTL 300 s + gatilho + `list_version`); **revisão de 2026-12-29:** `Q-LC-4` sem sidecar/TTL, sync grava só `serverlist.bin` e `sn.bin`
- [x] a fixture byte-exata do `serverlist.bin` citada em
      `crates/wyd-launcher/tests/fixtures/serverlist/golden-7662.bin` (7040 B, gerada por
      gerador de referência do legado (`serverlist.mjs`, fora da árvore); L1 confere decoder e encoder byte a byte)
- [ ] `make doc-build` verde com esta página no censo

## 8. Prova planejada para a fatia F2

Estes são os cenários propostos para a fatia F2; a biblioteca já cobre parte deles (ver "Código existente"), e os que dependem das regras `E5`/`E9` seguem `P`. O fluxo de sync e a sobrescrita de `serverlist.bin`/`sn.bin` têm cobertura em `crates/wyd-launcher/tests/integracao/canais.rs` (`V`, 2026-12-29).

| Cenário | Entrada | Resultado esperado | Marca |
|---|---|---|---|
| `lista_vazia_arquivo_zerado` | lista sem grupos | 7040 bytes `0x00` | `P` |
| `host_valido_ocupa_64_b` | um grupo, canal 4, host `jogo.exemplo.test` | célula `(4)` com o host e NUL até o fim; demais células zeradas | `P` |
| `canal_invalido_recusa_antes_de_escrever` | linha com `channel = 0` como host, ou `channel = 11` | recusa; arquivo anterior intacto | `P` |
| `host_longo_ou_nao_ascii_recusa` | host de 64 bytes; host com `á` | recusa; nada escrito | `P` |
| `status_deriva_do_ddl` | quatro grupos: ausente, `maintenance`, `enabled = false`, presença `>= max_players` | bytes `0x00`, `0x02`, `0x04`, `0x03` | `P` |
| `escrita_atomica` | falha de I/O no meio | arquivo anterior preservado | `P` |

O "estado vazio" do `## DoD` da fatia tem duas metades: **byte** (arquivo de zeros, testável na
biblioteca) e **tela** (mensagem de lista vazia, que depende do shell Tauri inexistente hoje). Esta
página propõe declarar a metade de byte aqui e a de tela na fatia que criar o shell, em vez de fingir
que a biblioteca mostra tela.

## 9. Limites desta página

- Não decide o **`itemlist`**, o download do patch, a rota/BFF do portal nem a tela do launcher.
- Não afirma compatibilidade com o cliente: não há captura do binário aberto em lista de servidores
  (`H`, `Q-LC-1`/`Q-LC-2`).
- Fixa a política de sincronização em `Q-LC-4` (sem sidecar/TTL; consulta na abertura/Jogar/Atualizar/`--sincronizar-canais`; `list_version` só no relatório/log); não fixa o layout além de `E1`–`E9`.
- Não substitui `docs/specs/manifesto-e-patch.md`: o patch e a lista de canais são arquivos distintos,
  com donos distintos e nenhum byte em comum.

## Referências

- Decisão: `Q-LCH-2` = A (2026-11-23), `docs/proposta-decisoes-launcher.md`.
- Lacuna: `LLCH-02` em `lacunas.md` §1 (fechada como decisão; o byte é o que esta página propõe).
- Captura que fecha `Q-LC-1`/`Q-LC-2`: [`captura-da-lista-de-servidores.md`](../../../wyd-client/docs/specs/captura-da-lista-de-servidores.md).
- Requisito: `RF-LCH-005` em `docs/specs/requisitos.md`; contrato L2.
- Fase: `docs/planos/reorganizacao-em-camadas.md`.
- Fonte de dados: `crates/wyd-db/migrations/0007_game_session.sql` (`game.server_channel`) e
  `crates/wyd-db/migrations/0023_views.sql` (`game.v_live_session`).
- Código atual do crate: `crates/wyd-launcher/src/lib.rs` (módulos `canon`, `config_jogo`, `http`,
  `jogo`, `manifest`, `patch`, `serverlist`, `signature`, `verify` e `wyt`).
