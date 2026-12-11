# wyd-launcher 0.1.0 — abertura do planejamento

> Pergunta: "o que o launcher entrega, de quem ele recebe manifesto e patch, e o que falta para começar o código?"
> Público: Produto, arquitetura e equipe do `wyd-launcher`
> Dono: equipe do `wyd-launcher`
> Base: `wyd-portal/docs/arquitetura/fronteira.md` §2; `wyd-protocol-0.1.0.md` §1.2; `AGENTS.md` §6
> Revisado em: 2026-11-29
>
> Estado do conjunto: [`status-planejamento.md`](../status-planejamento.md) · decisões do dono:
> [`pauta-de-decisoes-pendentes.md`](../wyd-ops/docs/pauta-de-decisoes-pendentes.md) · inventário de
> issues: [`github-mapping.md`](../wyd-ops/docs/github-mapping.md) · lacunas: [`lacunas.md`](lacunas.md)
> (`V`, 2026-11-29).

**Estado:** proposto (2026-11-22). Abertura inicial: fronteira, contratos e lacunas nomeadas.
**Núcleo e janela implementados; instalador não.** `crates/wyd-launcher` tem canonização RFC 8785,
leitura de manifesto, verificação Ed25519 destacada, integridade de arquivo, configuração do jogo
(`Config.bin`) e abertura do `WYD.exe`; `crates/wyd-launcher-ui` é a janela Tauri v2 com página inicial
estática, menu de configuração e botão Jogar (`V`, 2026-12-04; suíte do núcleo no alvo do produto no job
`launcher /`). O **instalador NSIS** e o updater continuam fora: `LLCH-04` decide o formato, não o
artefato. Os **10 `RF-LCH` + 5 `RNF-LCH`** estão em `docs/specs/requisitos.md`, com `RF-LCH-009` e
`RF-LCH-010` acrescentados em 2026-12-04.

## 1. O que ele faz

Aplicação desktop que abre o jogo no estado certo: confere integridade dos arquivos locais, aplica
patch publicado, mostra notícias e a lista de servidores/canais, e então inicia o cliente. É o dono
do **manifesto, do patch e da integridade** do lado da máquina do jogador.

## 2. O que ele **não** faz

| Fora | Dono |
|---|---|
| conteúdo do patch e versão do cliente | `wyd-client` |
| hospedagem do artefato e da imagem de release | `wyd-ops` |
| lista canônica de canais e estado do servidor | `wyd-server` (topologia) |
| notícias, contas e login de pessoa | `wyd-portal` |
| login no jogo e handshake do fio | `wyd-net` / `wyd-protocol` |
| regra de jogo | `wyd-core` / `wyd-sim` |

## 3. Contratos

| # | Contrato | Direção | Forma | Garantia | Estado |
|---|---|---|---|---|---|
| L1 | manifesto de release (versão, hashes, URL de cada arquivo) | launcher ← `wyd-ops` | JSON versionado e canônico, com hash por arquivo | um manifesto publicado descreve exatamente o que o cliente deve ter | **decidido** `LLCH-01` (`Q-LCH-1` = A, 2026-11-23): JSON canônico com `schema`, `channel`, `version`, `client_build`, `min_version` e `files` |
| L2 | origem da lista de canais e do estado do servidor | launcher ← portal/publicação | rota/BFF lendo `game.server_channel` + presença, com cache local | canal fora do ar não aparece como disponível | **decidido** `LLCH-02` (`Q-LCH-2` = A, 2026-11-23): portal/publicação com cache local |
| L3 | notícias e links do portal | launcher ← `wyd-portal` | HTTP do portal | nenhum conteúdo embutido no binário | **proposto** |
| L4 | integridade do arquivo local | launcher decide | hash conferido contra o manifesto | arquivo divergente não inicia | **proposto** |
| L5 | assinatura do manifesto | launcher verifica | Ed25519 destacado sobre bytes canônicos; chave pública no launcher | manifesto adulterado não aplica patch | **decidido** `LLCH-03` (`Q-LCH-3` = A, 2026-11-23): verificação antes de aplicar, chave privada no `wyd-ops` |
| L6 | entrega do executável ao jogador | `wyd-ops` | instalador Tauri (NSIS) + updater Ed25519 | instalador reproduzível | **decidido** `LLCH-04` (`Q-LCH-4` = A, 2026-11-23): GitHub Releases, updater reusa L1/L5 |

**Organização (D-04 = A): fechada em 2026-11-25.** A auditoria (`wyd-ops/auditoria-de-organizacao.md`) listava para este sistema: árvore de `src/`/`tests/` ausente, `RF-LCH` não numerados, plano de teste próprio ausente, roadmap parcial. Fechado em 2026-11-25 com `src/.gitkeep` + `tests/.gitkeep`, `docs/arquitetura/componentes.md`, `docs/planos/plano-de-testes.md`, `docs/specs/requisitos.md` (8 `RF-LCH` + 5 `RNF-LCH`) e `docs/roadmap/` (index.md + roadmap.md com DoD por fatia). `LLCH-01`–`LLCH-04` fechadas; implementação pendente.

## 4. Estado medido (`V`, 2026-11-22; páginas recontadas em 2026-12-02)

| Medida | Valor | Comando |
|---|---:|---|
| Páginas de planejamento | 15 | `find planejamento-0.1.0/wyd-launcher -name '*.md'` (2026-12-07) |
| Arquivos de código | 43 | `find crates/wyd-launcher crates/wyd-launcher-ui -type f` sem `target/` nem `gen/` (2026-12-05): 34 no núcleo e 9 na janela (manifesto, build, config Tauri, permissões, `launcher.manifest`, `main.rs`, página e os dois ícones) |
| Manifesto publicado | 0 | o job `manifesto-assinado` assina e confere o par desde 2026-12-05; nenhuma tag de release foi publicada |

## 5. O que falta

`lacunas.md`: as quatro lacunas de abertura fecharam em 2026-11-23 pelas respostas do dono
(`Q-LCH-1` = A: JSON versionado e canônico; `Q-LCH-2` = A: portal/publicação com cache local;
`Q-LCH-3` = A: Ed25519 destacado; `Q-LCH-4` = A: instalador NSIS + updater pelo `wyd-ops`).
`LLCH-05` **fechou em 2026-12-05**: o assinador é o binário
`crates/wyd-launcher/src/bin/wyd-manifest-sign.rs`, do próprio crate que verifica (reusa a
canonização; o crate `crates/wyd-ops-signer` foi **removido em 2026-12-04**), chamado pelo job
`manifesto-assinado` do `.github/workflows/release.yml`. `LLCH-06` está **bloqueada** desde o mesmo dia: a engenharia reversa (§5.2)
encontrou três comportamentos do original (aceite de termos, bloqueio com o cliente aberto e atalho na
área de trabalho) que não têm contrato e dependem do dono decidir se entram.

## 5.1 Entrega de 2026-12-04

| Entregue | Onde | Como conferir |
|---|---|---|
| Workspace Cargo único (`ADR-OPS-0001`) | `Cargo.toml` da raiz, 11 membros, um lock | `cargo metadata --no-deps` |
| Configuração do jogo | `crates/wyd-launcher/src/config_jogo.rs` | testes de leitura do `Config.bin` real, ida e volta, faixa e backup |
| Abertura do cliente | `crates/wyd-launcher/src/jogo.rs` | `planejar` recusa nome fora da pasta e exe ausente; `abrir` testado no Windows |
| Janela e página inicial | `crates/wyd-launcher-ui` | `cargo build -p wyd-launcher-ui --release` no job `launcher /` |
| Executável no CI | job `launcher /` em `ci.yml` | artefato `wyd-launcher-windows` (`WYDLauncher.exe`) |
| Remoção do assinador | crate `wyd-ops-signer` **removido em 2026-12-04** (pasta apagada) | `find crates -name 'wyd-ops-signer'` vazio |
| Assinador do release | `crates/wyd-launcher/src/bin/wyd-manifest-sign.rs` e o job `manifesto-assinado` | `cargo test -p wyd-launcher --test integracao assinador`; `sign`/`verify` cobertos (o `pubkey` foi cortado em 2026-12-05: `sign` já imprime `public_key=`) |

### 5.1.1 Atualização (2026-12-05)

| Entregue | Onde | Como conferir |
|---|---|---|
| Botão **Atualizar**: baixa os arquivos declarados no manifesto por HTTPS e aplica o patch com progresso e rollback | `crates/wyd-launcher/src/http.rs` (`FonteHttp`) e o comando `atualizar` de `crates/wyd-launcher-ui` | `cargo test -p wyd-launcher --test integracao atualizacao` (testes com servidor HTTP local); a janela só chama `patch::aplicar` com manifesto aprovado por `ler_manifesto` |

## 5.2 Engenharia reversa do launcher original (2026-12-04)

O jogador recebe hoje um `WYDLauncher.exe` próprio do servidor; o binário de 2002 que veio junto no
cliente é o `WYDUpgrade.EXE` — **2.674.752 bytes**, SHA-256
`e10c82df050a090f0bc2c351e520e14a4e4ad8e5b5dbefaedbbea0099d67cb3b`, PE32 i386, MFC, versão 1.0.0.1,
PDB `F:\WYD_Tool\Tool\Launcher\Debug\WYDLauncher.pdb`, carimbo de compilação **2009-10-29** (`V`).
É o upgrader oficial, não o cliente: quem abre o jogo é o `%sWYD.EXE` que ele executa no fim.

**Método (`V`):** tabela de imports (`WININET` com `InternetOpenUrlA`, `HttpSendRequestA`, `FtpGetFileA`;
`ADVAPI32` com `RegCreateKeyExA`; `CreateProcessA` e `TerminateProcess`), os literais da faixa
`0x5e2000`–`0x5e4000`, os quatro diálogos do recurso `RT_DIALOG` (102 principal, 130 "Configuration",
133 "agreement", 30721 auxiliar) e o desmonte das funções em volta de cada literal.

| Fase | O que o binário faz | Evidência |
|---|---|---|
| Aceite | diálogo 133 com "I Agree"/"Cancel" e o texto de `agreement.txt` | recurso 133, literal `agreement.txt` |
| Janela | diálogo 102 com controle `WebBrowser` (CLSID `8856F961-340A-11D0-A96B-00C04FD705A2`), barra de progresso e botões Start/Config/Close; mostra `Launcher.hat` + `Launcher.bmp` e a página `update1.htm` | recurso 102, literais `%s/Launcher.hat`, `%supdate1.htm` |
| Versão | abre `Config.bin` (30 bytes), baixa `update.dat` por HTTP/FTP e compara; "Checking Latest version.", "incompatible version" | literais, `update.dat` |
| Atualização | baixa para `%TEMP%` (`Downloading file (%s)`), descompacta (inflate 1.1.3), substitui arquivos e regrava o `Config.bin` | literais `%s%s`, `TEMP`, `Can't save patch information.(Config.bin)` |
| Configuração | diálogo 130: **Mode** (resolução), **Effect** e **Volumn** (trackbars), **Music** e **Sound** com arquivo + Browse, **Cursor**, **Image**, **System**, Initialize/Save/Close | recurso 130 |
| Início | recusa com o cliente aberto ("WYD is running already. Will you quit WYD?"), encerra o processo e executa `%sWYD.EXE` | literais, `CreateProcessA`/`TerminateProcess` |
| Extras | atalho na área de trabalho e no menu Iniciar (`%s\launcher.exe`, `.lnk`), `guilds.txt`, `serverlist.bin`/`serverlist.%d` | literais, `RegQueryValueExA` em `Shell Folders` |

**Como ele grava a configuração (`V`, função em `0x403f80`):** monta **15 `short`** (30 bytes) num
buffer e chama `WriteFile` no `Config.bin` aberto para escrita; a primeira palavra é a versão do patch
e as 14 seguintes são as opções do jogo — exatamente o `SaveUpdatAndConfig` que o cliente lê
(`docs/specs/manifesto-e-patch.md`). Duas migrações aparecem no código: versão abaixo de 1000 é
multiplicada por 10 (`0x408d77`) e um valor em 50 vira 51 (`0x404004`). Nada é gravado em registro nem
em INI para as opções do jogo; `Config.txt` é lido (não escrito) para a configuração do servidor e
`serverlist.bin` traz a lista.

**O que o cliente faz com cada campo (`V`, `WYD.exe` 7.xx, leitura em `0x54a20b` e aplicação em
`0x54a2e7`; reauditado instrução por instrução em 2026-12-05):**

| `Config[i]` | Para que serve | O que o cliente faz | Editável? |
|---:|---|---|---|
| — (versão) | versão do patch | padrão 7000 quando o arquivo não abre (`0x54a22b`); não é opção | não |
| 0 | modo de vídeo | índice 1..11 na tabela local (`0x54a59e`–`0x54a616`); se o modo não existe no sistema, volta ao padrão (`0x54a61f`) | sim |
| 1 | suavização da malha | vai para `0x616d18`; 3 ou mais cai para 2 (`0x54a30b`) e depois é **sobrescrito para 1** (`0x54a513`–`0x54a522`) | **não** |
| 2 | volume dos efeitos | aplicado ao objeto de som (`+0x184`, `0x54a365`), **sem recorte** | sim |
| 3 | volume da música | aplicado ao objeto de som (`+0x188`, `0x54a378`), **sem recorte** | sim |
| 4 | reservado (-1) | copiado para local e não usado (`0x54a38b`) | não |
| 5 | brilho | recortado para 0..100 (`0x54a4e2`–`0x54a50e`) e usado na aritmética de cor do render (`0x6130dc`) | sim |
| 6 | cursor | 1 = cursor do sistema; qualquer outro = cursor do jogo (`0x54a52c`) | sim |
| 7 | demo | vai para o modo demo (`0x622c00`, `0x54a3b2`); não é escolha do jogador | não |
| 8 | janela | **`0` = tela cheia e `≠0` = janela**: `sete` sobre `== 0` (`0x54a3dd`) escolhe `WS_POPUP` (`0x54a7a9`) ou `0x00CA0000` com moldura (`0x54a7b5`) | sim |
| 9 | interface | **sobrescrito para 2** em `0x54a4af` | **não** |
| 10 | câmera giratória | maior que 0 vira 1 (`0x54a43d` → `0x6130f0`) | sim |
| 11 | DXT | 0 = ligado (`0x54a4b9`, `sete` sobre `== 0` → `0x6103fc`) | sim |
| 12 | teclado | aplicado em `0x277c068` (`0x54a473`) | sim |
| 13 | câmera | **sobrescrito para 1** em `0x54a4a5` | **não** |

**Consequência para o menu:** o formulário expõe modo, som, música, brilho, janela, DXT, cursor e
câmera giratória — só o que o cliente aplica com significado provado. Suavização, interface e câmera
(`Config[13]`) ficam fora porque o binário as força; o campo reservado nunca é oferecido; teclado e
demo não são escolha oferecida (o teclado é aplicado, mas os valores 0–2 não têm significado provado;
demo não é escolha do jogador), e ficam com o valor que já está no arquivo. `WYD.exe` **não escreve**
`Config.bin` (o único literal do arquivo é lido em `0x54a20b`, sem chamada de escrita): quem grava é o
launcher, como no original.

### 5.2.1 Auditoria da tela de configuração (2026-12-05)

Pergunta do dono: a tela oferece só o que o cliente lê e aplica? A resposta, campo por campo, com o
endereço que prova cada uma:

| Ajuste da tela | `Config[i]` | Prova de que o cliente aplica | Veredito |
|---|---:|---|---|
| Resolução | 0 | tabela local de 11 entradas `(largura, altura, bpp)` em `0x54a062`–`0x54a1a2`, copiada para o app em `0x54a59e`–`0x54a616`; o modo do sistema é procurado comparando os três campos com `DEVMODE` (`0x54d9cf`–`0x54d9e5`) | **fiel**, com a lista corrigida (§ tabela abaixo) |
| Som dos efeitos | 2 | `+0x184` do objeto de som (`0x54a365`) | **fiel** |
| Música | 3 | `+0x188` (`0x54a378`) | **fiel** |
| Brilho | 5 | recorte 0..100 e uso no render (`0x54a4e2`–`0x54a50e`) | **fiel** |
| Abrir em janela | 8 | `sete` sobre `== 0` (`0x54a3dd`) e seleção de estilo em `0x54a7a3`–`0x54a7bb` | **fiel** (0 = tela cheia) |
| Aceleração DXT | 11 | `sete` sobre `== 0` → `0x6103fc` (`0x54a4b9`–`0x54a4c5`) | **fiel** (0 = ligado) |
| Suavização / interface / câmera | 1, 9, 13 | forçadas em 1, 2 e 1 (`0x54a513`, `0x54a4af`, `0x54a4a5`) | **removidas da tela**, valor preservado no arquivo |
| Cursor | 6 | `1` sistema, qualquer outro jogo (`0x54a52c`) | **oferecido**: `select` com os dois valores que o cliente distingue (2026-12-05) |
| Câmera giratória | 10 | `>0` vira 1 (`0x54a43d` → `0x6130f0`) | **oferecida**: liga/desliga (2026-12-05) |
| Teclado / demo | 12, 7 | teclado aplicado (`0x54a473`) sem significado provado de 0–2; demo é `0x54a3b2` | **não oferecidos**, valor preservado |
| Qualquer outra opção | — | não há leitura correspondente no binário | **não existe na tela** |

**Tabela de modos do cliente (`V`, `0x54a062`–`0x54a1a2`, 12 bytes por entrada):**

| `Config[0]` | Largura × altura | Bits | Observação |
|---:|---|---:|---|
| 1 | 640×480 | 16 | |
| 2 | 1600×900 | 255 | 255 não existe em `DEVMODE`: a procura não casa e o cliente segue com o modo do desktop (`H` para o efeito exato) |
| 3 | 1024×768 | 16 | |
| 4 | 1280×1024 | 16 | |
| 5 | 1600×1200 | 16 | |
| 6 | 640×480 | 32 | |
| 7 | 800×600 | 32 | |
| 8 | 1024×768 | 32 | |
| 9 | 1280×1024 | 32 | |
| 10 | 1600×1200 | 32 | |
| 11 | 3200×2400 | 32 | |

A lista anterior do launcher (`800×600` no índice 2 e 32 bits em todos) **estava errada** e foi
substituída por esta; a janela agora mostra a profundidade de cor e chama o índice 2 de "padrão do
desktop".

**Formatos e faixas que a auditoria corrigiu:**

- **Leitura tolerante.** O cliente aplica o `i16` que veio (só o brilho é recortado). A leitura passou a
  conferir apenas o tamanho do arquivo: antes, um `Config[2]` acima de 100 vindo do cliente fazia o
  launcher **descartar a configuração inteira** e cair no padrão.
- **Gravação.** Continua 30 bytes (`short Version; short Config[14]`), `.tmp` + `.bak`, sem reescrever
  conteúdo idêntico; os setters continuam recusando valor fora da faixa que a tela oferece.
- **Defaults.** Quando o arquivo não existe, o launcher grava o bloco do cliente
  (`0x54a22b`–`0x54a2b2`): `[7,2,100,100,-1,57,2,1,1,1,0,0,0,1]`. Antes usava som e música em 0, o que
  não é o padrão do cliente. A versão gravada é 7649 (a do `Config.bin` medido), não 7000 (o fallback
  interno do cliente quando o arquivo falta).
- **Estado do arquivo de referência.** O `Config.bin` no disco de trabalho hoje tem `Config[2] =
  Config[3] = 0` e foi regravado depois da medição de 2026-12-04; o snapshot dessa medição é o que o
  teste `config_jogo::tests::le_o_arquivo_real_do_cliente_7662` usa.

**Validação em campo (`V`, 2026-12-05: arquivo e log medidos; efeito em jogo relatado pelo dono).**
Três ciclos pelo botão Jogar, com a janela real: resolução trocada, cliente aberto e som dos efeitos
reduzido. O dono relata que os três efeitos apareceram no cliente como esperado. O que os arquivos
provam: `WYDLauncher.log` registra três `jogar: cliente iniciado` (16:23:50, 16:24:49, 16:25:05) e o
`Config.bin` da pasta do jogo ficou `[7649, 11, 2, 0, 0, -1, 49, 2, 1, 1, 1, 1, 0, 0, 1]` (mtime
16:25) — modo 11 (3200×2400), som 0, música 0, brilho 49, cursor 2 (do jogo), janela 1, DXT 0 (ligado)
e câmera giratória 1. Resposta à pergunta do dono: a tela cobre **todos** os campos que o cliente
aplica com significado provado — os oito da tabela acima — e o que ela não oferece (suavização,
interface, câmera, teclado, demo, reservado) o cliente força, ignora ou não trata como escolha; a
restrição é do formato, não da tela.

**O que a entrega reproduz e o que falta (2026-12-04):**

| Original | Entrega | Estado |
|---|---|---|
| janela com página inicial | `crates/wyd-launcher-ui/web/index.html` (estática, sem bundler) | implementado |
| Mode, Volumn, Cursor, janela/cheia | `config_jogo.rs` + formulário: modo, som, música, brilho, janela, DXT, cursor e câmera giratória | implementado; brilho, DXT e câmera giratória vão além do diálogo original, mas o cliente os aplica. A paridade tela↔comando é provada por teste sobre `web/index.html` (`pagina_envia_exatamente_os_oito_campos_do_comando`, `pagina_nao_oferece_campo_que_o_cliente_forca_ou_ignora`, `faixa_dos_controles_bate_com_a_faixa_que_o_comando_aceita`), e campo a mais no formulário é recusado por `deny_unknown_fields` (`V`, 2026-12-05) |
| Music/Sound por arquivo, Image, System | são arte e mídia do cliente; `RF-LCH-009` cobre as opções do `Config.bin`, não arquivos de mídia | fora do escopo da 0.1.0 |
| Start → `WYD.exe` | `crates/wyd-launcher/src/jogo.rs` + botão Jogar (`jogar_em`) | implementado: a janela grava o `Config.bin` dela antes de abrir; pasta sem o executável, nome fora da pasta ou arquivo não executável viram erro legível, sem abrir processo (`V`, 2026-12-05; testes `jogar_*`) |
| cliente aberto, aceite, atalho | nenhum contrato | fora (`LLCH-06`) |
| versão, `update.dat`, download e descompactação | `RF-LCH-005`–`RF-LCH-007`, dependem do updater (`LLCH-04`) | pendente |

**Caminho do botão Jogar, ponta a ponta (`V`, 2026-12-05):** `jogar_em`
(`crates/wyd-launcher-ui/src/main.rs`) roda na ordem **integridade → plano → configuração →
processo**: a conferência recusa manifesto divergente; `jogo::planejar` confere que o executável
existe dentro da pasta e que o nome é simples; `salvar_em` grava o formulário no `Config.bin`; e
`jogo::abrir` cria o processo com `current_dir` na pasta do jogo, onde o cliente acha `Config.bin`,
`serverlist.bin` e `sn.bin`. Recusa é texto para o jogador, não panic: `cliente não encontrado:
<caminho>`, `executável <nome> recusado: …`, `não foi possível abrir o cliente: <erro do sistema>` e
o caso 740 traduzido para "abra o launcher como administrador"; toda falha vai para
`WYDLauncher.log`. Os testes `jogar_recusa_cliente_ausente_sem_criar_config`,
`jogar_recusa_nome_fora_da_pasta`, `jogar_aplica_a_configuracao_antes_de_abrir`,
`jogar_nao_abre_com_integridade_divergente` e `salvar_grava_cada_campo_na_posicao_que_o_cliente_le`
provam com binário stub; o `WYD.exe` real não é executado no runner, que compila a janela no job
`launcher / release` (até 2026-12-09, `launcher / windows-latest`).

### 5.2.2 Prova do artefato do CI (2026-12-05)

A prova pedida pelo dono não é "o job passou", e sim o executável publicado abrindo e funcionando.
O que foi medido, tudo `V` em 2026-12-05:

- **Run e commit.** Run `47565876116`, branch `develop`, commit `0c3554db`, job
  `launcher / windows-latest` (id `145817802168`) com conclusão `success`. O workflow publica o
  artefato `wyd-launcher-windows` (`.github/workflows/ci.yml`, passo `Publicar o executável`), com
  `if-no-files-found: error`.
- **Artefato.** `WYDLauncher.exe` de **13 982 208 bytes**, `sha256
  ca1401e37e1d179a53c5fe7ac3964a4d5acacd44e2763b06ab5774af17dd42d4`, baixado com
  `gh run download 47565876116 -n wyd-launcher-windows` a partir de um clone raso de `develop` no
  mesmo commit (`git rev-parse HEAD` = `0c3554dbe328f684dc40dc1b04bcb28fd1267c31`).
- **Binário executa.** `WYDLauncher.exe --check --dir …\wyd-client\files\client` saiu com código
  **0**. O release é subsistema GUI, então não imprime no console — o código de saída é a prova.
- **Tela e campos.** A janela abriu e as duas páginas foram capturadas com `PrintWindow` (página
  inicial e menu inteiro). A árvore de acessibilidade do WebView2, lida por UI Automation, expôs
  exatamente os oito ajustes e nenhum a mais: **ComboBox (2)** `Resolução 3200×2400`, `Cursor`;
  **Slider (3)** `Som dos efeitos 0`, `Música 0`, `Brilho 49`; **CheckBox (3)** `Abrir em janela`,
  `Aceleração DXT`, `Câmera giratória`. Os quatro botões são `Atualizar`, `JOGAR`, `Escolher pasta
  do jogo` e `Salvar configuração`.
- **JOGAR abre o cliente real.** O botão foi acionado pelo `InvokePattern` do UI Automation (não é
  clique sintético no desktop): o `WYD.exe` subiu com PID `8012` e caminho
  `…\wyd-client\files\client\WYD.exe`, e o `WYDLauncher.log` ganhou `jogar: cliente iniciado PID
  8012` (uma linha nova). Cliente e launcher foram encerrados ao fim do teste, sem processo restante.

Nenhuma mudança de código ou de workflow foi necessária para o artefato funcionar; o que faltava era
a prova, agora medidas acima. O que continua fora: Authenticode (decisão `LLCH-04`, fora do gate) e a
execução do `WYD.exe` real **no runner** — o teste acima é local, contra o cliente do dono.

### 5.2.3 Custo do job do CI e prova de reprodutibilidade (2026-12-09)

Medição do job único `launcher / windows-latest` no run `48319009659` (job `148357281401`), `V` em
2026-12-09: **11 min 16 s** de parede, em cinco passos — setup e cache de 1.141 MB (67 s), testes do
núcleo (29 s), build da janela em release (**4 min 42 s**), “Verificar build reproduzível” (**4 min 44 s**)
e publicação do artefato (1 s). Dois defeitos explicavam o custo:

1. **A janela era construída duas vezes.** O script exportava `RUSTFLAGS=--remap-path-prefix=/=/`, que
   sobrescreve o valor de `.cargo/config.toml` e muda a impressão digital do cargo: as 328 dependências
   do `wyd-launcher-ui` recompilavam. O primeiro build (sem a variável) era descartado.
2. **A prova não provava.** `cargo clean -p wyd-launcher-ui` sem `--release` limpa só `target/debug`; o
   `WYDLauncher.exe` de release continuava no lugar e a segunda build terminou em **0,41 s**, sem
   recompilar — os dois hashes batiam por construção.

Correção de 2026-12-09: o job virou `launcher / teste` e `launcher / release`, que rodam em paralelo com
cache próprio, e o release é construído uma vez com as flags de `.cargo/config.toml`. O perfil `release`
continua com `lto = true` e `codegen-units = 1`: o link lento é escolha de produto, não desperdício.

**A prova de reprodutibilidade foi removida no mesmo dia, e o motivo é uma reprovação.** Corrigido o
script (`cargo clean -p --release`, porque sem `--release` o clean limpa só `target/debug`), a segunda
build passou a recompilar de verdade — 4 min 50 s — e o resultado foi **dois executáveis diferentes**:
7 438 336 bytes cada, **24 bytes** de diferença, no `TimeDateStamp` do COFF (`0x108`, derivado do
conteúdo) e em ~22 bytes perto de `0x6CDB35`, com passo de 28 bytes entre os grupos, o padrão da tabela
de assets que o `tauri-build` embute. Não existe build reproduzível do launcher hoje. Por decisão do
dono em 2026-12-09, a prova saiu do CI: o job noturno `launcher / repro` foi removido e o script fica em
`wyd-ops/scripts/reproducible/` como medição, não como gate. A afirmação "build reproduzível" sai desta
página até haver build determinística.

Depois, medido no run `48328381326` (2026-12-09) — a entrega de tempo ficou de pé, só a prova saiu: `launcher / teste` **1 min 13 s** e
`launcher / release` **2 min 26 s**, com o cache do release restaurado (`Cache restored successfully`).
Os dois começam no mesmo instante, então a parede do launcher caiu de 11 min 16 s para 2 min 26 s
(**−78%**). O primeiro run depois da divisão ainda pagou a compilação fria (3 min 01 s + 5 min 09 s),
porque a chave de cache nova não tinha artefatos de release.

## 6. Gate para sair do papel

1. Formato do manifesto definido e versionado, com hash por arquivo — **cumprido em 2026-11-23**
   (`Q-LCH-1` = A: JSON versionado e canônico).
2. Política de assinatura decidida (ou recusada com motivo registrado) — **cumprido em 2026-11-23**
   (`Q-LCH-3` = A: Ed25519 destacado, verificado antes de aplicar).
3. `RF-LCH` numerados com critério verificável.
4. Árvore de `src/` planejada; teste E2E com Playwright **não** se aplica — o alvo é Rust e o
   aplicativo é nativo (`AGENTS.md` §8).
5. Nenhum segredo no binário: URL e chave pública, nunca chave privada.

## 7. Próximas páginas

`docs/arquitetura/fronteira.md`, `docs/specs/manifesto-e-patch.md`, `docs/planos/plano-de-testes.md`
e `docs/roadmap/` com DoD.
