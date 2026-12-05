# wyd-launcher 1.0.0 — abertura do planejamento

> Pergunta: "o que o launcher entrega, de quem ele recebe manifesto e patch, e o que falta para começar o código?"
> Público: Produto, arquitetura e equipe do `wyd-launcher`
> Dono: equipe do `wyd-launcher`
> Base: `wyd-portal/docs/arquitetura/fronteira.md` §2; `wyd-protocol-1.0.0.md` §1.2; `AGENTS.md` §6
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
artefato. Os **8 `RF-LCH` + 5 `RNF-LCH`** estão em `docs/specs/requisitos.md`, com `RF-LCH-009` e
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
| Páginas de planejamento | 14 | `find planejamento-1.0.0/wyd-launcher -name '*.md'` (2026-12-04) |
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
| Assinador do release | `crates/wyd-launcher/src/bin/wyd-manifest-sign.rs` e o job `manifesto-assinado` | `cargo test -p wyd-launcher --test assinador`; `sign`/`pubkey`/`verify` cobertos |

### 5.1.1 Atualização (2026-12-05)

| Entregue | Onde | Como conferir |
|---|---|---|
| Botão **Atualizar**: baixa os arquivos declarados no manifesto por HTTPS e aplica o patch com progresso e rollback | `crates/wyd-launcher/src/http.rs` (`FonteHttp`) e o comando `atualizar` de `crates/wyd-launcher-ui` | `cargo test -p wyd-launcher --test atualizacao` (6 testes com servidor HTTP local); a janela só chama `patch::aplicar` com manifesto aprovado por `ler_manifesto` |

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
`0x54a2e7`):**

| `Config[i]` | Para que serve | O que o cliente faz | Editável? |
|---:|---|---|---|
| — (versão) | versão do patch | padrão 7000 quando o arquivo não abre; não é opção | não |
| 0 | modo de vídeo | índice 1..11 na tabela fixa; se a resolução falhar, volta ao padrão | sim |
| 1 | qualidade dos efeitos | **sobrescrito para 1** em `0x54a513` | **não** |
| 2 | volume dos efeitos | aplicado ao objeto de som (`+0x184`) | sim |
| 3 | volume da música | aplicado ao objeto de som (`+0x188`) | sim |
| 4 | reservado (-1) | copiado para local e não usado | não |
| 5 | brilho | clampado em 0..100 e usado na aritmética de cor do render (`0x6130dc`) | sim |
| 6 | cursor | 1 = cursor do sistema; qualquer outro = cursor do jogo | sim |
| 7 | demo | vai para o modo demo (`0x622c00`); não é escolha do jogador | não |
| 8 | janela | 0 = abre em janela | sim |
| 9 | interface | **sobrescrito para 2** em `0x54a4af` | **não** |
| 10 | câmera giratória | maior que 0 vira 1 (`0x6130f0`) | sim |
| 11 | DXT | 0 = ligado (`0x6103fc`) | sim |
| 12 | teclado | aplicado (`0x277c068`) | sim |
| 13 | câmera | **sobrescrito para 1** em `0x54a4a5` | **não** |

**Consequência para o menu:** o formulário expõe modo, som, música, brilho, janela e DXT — só o que o
cliente aplica. Qualidade dos efeitos, interface e câmera ficam fora porque o binário as força, e o
campo reservado nunca é oferecido. `WYD.exe` **não escreve** `Config.bin` (o único literal do arquivo é
lido em `0x54a20b`, sem chamada de escrita): quem grava é o launcher, como no original.

**O que a entrega reproduz e o que falta (2026-12-04):**

| Original | Entrega | Estado |
|---|---|---|
| janela com página inicial | `crates/wyd-launcher-ui/web/index.html` (estática, sem bundler) | implementado |
| Mode, Volumn, Cursor, janela/cheia | `config_jogo.rs` + formulário: modo, som, música, brilho, janela e DXT | implementado; brilho e DXT vão além do diálogo original, mas o cliente os aplica |
| Music/Sound por arquivo, Image, System | são arte e mídia do cliente; `RF-LCH-009` cobre as opções do `Config.bin`, não arquivos de mídia | fora do escopo da 1.0.0 |
| Start → `WYD.exe` | `crates/wyd-launcher/src/jogo.rs` | implementado |
| cliente aberto, aceite, atalho | nenhum contrato | fora (`LLCH-06`) |
| versão, `update.dat`, download e descompactação | `RF-LCH-005`–`RF-LCH-007`, dependem do updater (`LLCH-04`) | pendente |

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
