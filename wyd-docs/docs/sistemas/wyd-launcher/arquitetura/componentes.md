> Pergunta: "quais unidades de código o `wyd-launcher` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-launcher`
> Dono: equipe do wyd-launcher

**Estado:** vigente (2026-12-15); `L0` executado. O núcleo existe em `crates/wyd-launcher/` (12 `.rs` em `src/`, incluindo o assinador; 14 `.rs` de teste; 123 testes `#[test]`, sendo 67 em `src/` e 56 em `tests/`). O empacotamento NSIS e a distribuição do cliente não existem.

## `canon`

- **Responsabilidade:** canonização RFC 8785 (JCS) do manifesto antes da assinatura.
- **API:** `canonicalize(&Value)`, `canonicalize_str(&str)`, `CanonError`.
- **Invariantes:** sem BOM, chaves ordenadas por unidade UTF-16, números na forma ECMAScript; inteiro > 2^53 e valor não finito são recusados; determinístico.
- **Depende de:** `serde_json`; sem IO.
- **Testes:** inline `canon`; `tests/unidade/rfc8785.rs` (vetor RFC, ordem de campos, JSON inválido).

## `manifest`

- **Responsabilidade:** ler e validar a forma do manifesto JSON (`schema`, `channel`, `version`, `client_build`, `min_version`, `files[]`, `key_id`, `published_at`).
- **API:** `Manifest::from_json`, `Manifest::validate`, `FileEntry`, `ManifestError`, `SCHEMA`.
- **Invariantes:** `schema` = 1; canal `stable`/`beta`; semver; `client_build` e `sha256` hex de 64 minúsculos; caminho relativo sem `..`/absoluto/`\`/`:`; sem caminho duplicado; `files` não vazia; `url` só `https://`; campo desconhecido reprova (`deny_unknown_fields`).
- **Depende de:** `serde`, `serde_json`; sem rede ou disco.
- **Testes:** inline `manifest` (11); `tests/contrato/manifesto.rs` (5); `tests/contrato/schema.rs` (9).
- **Fixtures:** `tests/fixtures/manifesto-valido.json`, `tests/fixtures/assinatura/manifest.json`, `planejamento-0.1.0/wyd-launcher/docs/specs/manifest.schema.json`, `docs/specs/patch-1.0.0.json`.

## `signature`

- **Responsabilidade:** verificação Ed25519 destacada e leitura das chaves públicas.
- **API:** `TrustStore::{new, keys, verify}`, `verificar`, `PublicKey`, `SignatureError`, `ler_chave`, `ler_chaves`, `hexadecimal`, `hex_fixo`.
- **Invariantes:** assinatura cobre os bytes canônicos (não o arquivo); `.sig` é hex minúsculo de 64 bytes; chave pública sem privada no repositório; `key_id` desconhecido é `UnknownKey`.
- **Depende de:** `canon`, `ed25519-dalek`.
- **Testes:** inline `signature` (10); `tests/contrato/assinatura.rs` (7); `tests/unidade/ciclo-assinatura.rs` (4); `tests/integracao/assinador.rs` (6).
- **Fixtures:** `tests/fixtures/assinatura/{manifest.json,manifest.json.sig,chave-publica.hex,chave-errada.hex}`.

## `verify`

- **Responsabilidade:** conferir tamanho e `sha256` dos arquivos locais contra o manifesto.
- **API:** `verify(&Manifest, &Path) -> io::Result<Report>`, `Report::{is_ok, checked, divergences}`, `Divergence`, `sha256_hex`.
- **Invariantes:** nunca escreve; divergência é resultado (`Missing`, `Size`, `Hash`); só erro de I/O não ausente sobe.
- **Depende de:** `manifest`, `sha2`; disco só leitura.
- **Testes:** inline `verify`; `tests/contrato/manifesto.rs`; `tests/integracao/atualizacao.rs`.

## `patch`

- **Responsabilidade:** aplicar patch com verificação de tamanho/hash antes de escrever e rollback.
- **API:** `Fonte` (porta), `FonteDeDiretorio`, `aplicar(&Manifest, &mut impl Fonte, &Path) -> Result<Aplicado, PatchError>`.
- **Invariantes:** duas fases (conferência e commit); nada escrito se algum arquivo divergir; temporário + `.wyd-bak` + rename; falha de I/O restaura o anterior; caminho fora da raiz recusado.
- **Depende de:** `manifest`, `verify`; sem rede própria.
- **Testes:** inline `patch`; `tests/integracao/patch.rs` (4: válido, corrompido, rollback, caminho fora); `tests/integracao/atualizacao.rs` (6).

## `http`

- **Responsabilidade:** fonte HTTP bloqueante para os arquivos do patch, com progresso e timeout.
- **API:** `FonteHttp::{new, com_progresso}`; implementa `patch::Fonte`; `http.rs`.
- **Invariantes:** `https://`; `http://` só em loopback (`127.0.0.1`, `localhost`, `::1`); timeout de 30 s; lê em blocos de 64 KiB; progresso por arquivo/bytes.
- **Depende de:** `reqwest` blocking.
- **Testes:** inline `http` (2); `tests/integracao/atualizacao.rs` (servidor local, 404, URL fora de loopback, timeout).

## `jogo`

- **Responsabilidade:** planejar e abrir o cliente `WYD.exe` dentro da pasta do jogo.
- **API:** `planejar(&Path, &str, &[String]) -> Result<Plano, JogoError>`, `abrir(&Plano) -> Result<Aberto, JogoError>`, `EXE_PADRAO`.
- **Invariantes:** fail-closed se ausente/nome inválido; nada de shell; diretório de trabalho é a pasta do jogo; sem trava de instância.
- **Depende de:** `std::process`; sem rede.
- **Testes:** inline `jogo` (6); UI `jogar_*`.

## `serverlist`

- **Responsabilidade:** formato `serverlist.bin` (10×11×64 = 7040 B) e `sn.bin` (143 B) do cliente 7662.
- **API:** `build(&[Entrada])`, `decode(&[u8])`, `filled`, `validar_canal`, `canais_do_grid`, `parse_sn`, `build_sn`, `channel_row_count`, `Entrada`, `CanalJogo`, `SnInfo`, erros.
- **Invariantes:** cada célula 64 B ASCII com NUL e ofuscação `OBFUSCATION_KEY[63 - i]`; endereço < 64 B; grupo 0..10 e canal 0..11; `sn.bin` com slots de 9 B e contadores em +99.
- **Depende de:** nenhum; bytes puros.
- **Testes:** inline `serverlist` (5); `tests/contrato/serverlist_golden.rs` (2); `tests/integracao/serverlist_integracao.rs` (7).
- **Fixtures:** `tests/fixtures/serverlist/golden-7662.bin`, `tests/fixtures/serverlist/servers.txt`.

## `config_jogo`

- **Responsabilidade:** ler, validar, alterar e gravar `Config.bin` (30 B: `Version` + `Config[14]`) com troca atômica e backup.
- **API:** `ConfigJogo::{parse, to_bytes, padrao, com_valores, getters, definir_*}`; `ler_ou_padrao`, `salvar`, `Gravacao`, `ConfigError`, `ModoVideo`, `MODOS` (11).
- **Invariantes:** arquivo com tamanho diferente de 30 (ou 32 com trailer) é recusado na leitura; setter valida faixa antes de mudar; escrita em `.tmp`, `.bak` e rename; cliente força/ignora posições 1, 7, 9 e 13 (não oferecidas na UI).
- **Depende de:** `std::fs`; percentual de IO.
- **Testes:** inline `config_jogo` (17); UI `salvar_*`, `modos_do_dto_*`, `pagina_*`.
- **Fixture:** **sem** `.bin` versionado em `tests/fixtures`; o módulo cita o valor medido do `Config.bin` real do cliente 7662 (`Version = 7649`, `Config = [7, 2, 20, 20, -1, 49, 2, 1, 1, 1, 0, 0, 0, 1]`) e os testes montam vetores sintéticos de 30 B. Fixture binária versionada é `H`.

## `wyt`

- **Responsabilidade:** decodificar imagens `WYT` do cliente (magic `WT10`, pixels em +22, trailer 8 B, 24/32 bpp).
- **API:** `decode(&[u8]) -> Result<Wyt, WytError>`, `Wyt::bytes_por_pixel`, `MAGIC`, `PIXEL_OFFSET`, `TRAILER_LEN`, `BPP_ACEITOS`.
- **Depende de:** nenhum.
- **Testes:** inline `wyt` (7); `tests/unidade/wyt.rs` (3).

## `bin/wyd-manifest-sign`

- **Responsabilidade:** CLI fina do assinador de release (mesma canonização e verificação do crate).
- **API:** `sign --manifest <json> --out <dir>` e `verify --dir <dir>`; chave privada em `WYD_LAUNCHER_SIGNING_KEY` (secret), pública em `WYD_MANIFEST_PUBLIC_KEY`.
- **Invariantes:** valida a forma antes de assinar; nunca grava chave privada; `sign` imprime `key_id=` e `public_key=`.
- **Testes:** `tests/integracao/assinador.rs` (6).

## Matriz `L0` — campo → arquivo → teste → fixture (2026-12-15)

### Manifesto e schema

| Campo | Arquivo | Teste | Fixture / spec |
|---|---|---|---|
| `schema` | `manifest.rs` (`SCHEMA`, `validate`) | `manifest::tests`; `contrato/schema.rs` | `manifest.schema.json`; `manifesto-valido.json` |
| `channel` | `manifest.rs` (`CHANNELS`) | `manifest::tests`; `contrato/manifesto.rs` | `manifesto-valido.json` |
| `version`, `min_version` | `manifest.rs` (`is_semver`) | `manifest::tests` | `manifesto-valido.json`; `patch-1.0.0.json` |
| `client_build` | `manifest.rs` (`is_sha256`) | `manifest::tests`; `contrato/schema.rs` | `manifesto-valido.json` |
| `files[].path` (relativo, sem duplicata) | `manifest.rs` (`is_relative_path`) | `contrato/manifesto.rs`; inline | `manifesto-valido.json` |
| `files[].size` | `manifest.rs`, `verify.rs`, `patch.rs` | `contrato/manifesto.rs`; `integracao/patch.rs` | `dados/tabela.bin`; `manifesto-valido.json` |
| `files[].sha256` | `manifest.rs`, `verify.rs`, `patch.rs` | `contrato/manifesto.rs`; `integracao/patch.rs` | `manifesto-valido.json`; `patch-1.0.0.json` |
| `files[].url` | `manifest.rs`; `http.rs` | inline `manifest`; `integracao/atualizacao.rs` | `patch-1.0.0.json`; servidor local de teste |
| `key_id`, `published_at` | `manifest.rs`, `signature.rs` | `integr/assinador.rs`; `contrato/assinatura.rs` | `assinatura/manifest.json` |
| bytes canônicos / `.sig` | `canon.rs`, `signature.rs` | `unidade/rfc8785.rs`; `unidade/ciclo-assinatura.rs` | `assinatura/manifest.json.sig`; `chave-publica.hex` |

### `Config.bin` — posições 0..13 (`config_jogo.rs`)

| Posição | Campo | Setter / leitura | Teste | Fixture / origem |
|---:|---|---|---|---|
| 0 | modo de vídeo (1..=11) | `MODOS`, `definir_modo_video`, `modo_video` | inline `config_jogo`; UI `salvar_grava_cada...`, `modos_do_dto_...` | tabela do cliente (`0x54a062`–`0x54a616`); sem `.bin` versionado |
| 1 | suavização (0..=2) | `definir_suavizacao`, `suavizacao` | inline `config_jogo` | cliente força 1; UI não oferece |
| 2 | som dos efeitos (0..=100) | `definir_som`, `som` | inline `config_jogo`; UI `salvar_*` | `0x54a365`; vetor sintético 30 B |
| 3 | música (0..=100) | `definir_musica`, `musica` | inline `config_jogo`; UI `salvar_*` | `0x54a378`; vetor sintético 30 B |
| 4 | reservado | `ConfigJogo` preserva | inline `config_jogo` | `-1` no cliente real; não exposto |
| 5 | brilho (0..=100) | `definir_brilho`, `brilho` | inline `config_jogo`; UI `salvar_*` | `0x54a4e2`–`0x54a50e` |
| 6 | cursor (1..=2) | `definir_cursor`, `cursor` | inline `config_jogo`; UI `salvar_*` | `0x54a52c` |
| 7 | demo (0..=1) | `ConfigJogo` preserva | inline `config_jogo` | `0x54a3b2`; não exposto |
| 8 | janela (0 = tela cheia, ≠0 = janela) | `definir_janela`, `janela` | inline `config_jogo`; UI `salvar_*` | `0x54a3dd`; `0x54a7a9`/`0x54a7b5` |
| 9 | interface (0..=2) | `ConfigJogo` preserva | inline `config_jogo` | cliente força 2; não exposto |
| 10 | câmera giratória (0/1) | `definir_camera_giratoria`, `camera_giratoria` | inline `config_jogo`; UI `salvar_*` | `0x54a43d` |
| 11 | DXT (0 liga, 1 desliga) | `definir_dxt`, `dxt` | inline `config_jogo`; UI `salvar_*` | `0x54a4b9` |
| 12 | teclado (0..=2) | `ConfigJogo` preserva | inline `config_jogo` | faixa provada sem significado; não oferecido |
| 13 | câmera (0..=2) | `ConfigJogo` preserva | inline `config_jogo` | cliente força 1; não exposto |

**Sem fixture binária:** o arquivo real `Config.bin` do cliente 7662 é a origem da tabela, mas não está versionado em `tests/fixtures`; `H` para fixture versionada.

### `serverlist.bin` e `sn.bin`

| Campo | Arquivo | Teste | Fixture |
|---|---|---|---|
| `grupo`, `canal`, `endereco` (10×11×64) | `serverlist.rs` (`Entrada`, `build`, `decode`) | inline `serverlist`; `integracao/serverlist_integracao.rs` | `serverlist/golden-7662.bin`, `serverlist/servers.txt` |
| célula 0 de status / host 64 B ofuscado | `serverlist.rs` (`OBFUSCATION_KEY`) | `contrato/serverlist_golden.rs`; `integracao/serverlist_integracao.rs` | `golden-7662.bin` |
| `sn.bin` (slots 9 B, 143 B, contadores +99) | `serverlist.rs` (`parse_sn`, `build_sn`, `SnInfo`) | inline `serverlist`; `integracao/serverlist_integracao.rs` | — (teste sintético) |

### Patch, integridade e abertura

| Campo / regra | Arquivo | Teste | Fixture |
|---|---|---|---|
| fonte dos bytes, progresso e timeout | `http.rs` (`FonteHttp`) | `integracao/atualizacao.rs`; inline `http` | servidor local de teste; `manifesto-valido.json` |
| tamanho e `sha256` de cada arquivo | `verify.rs`, `patch.rs` | `integracao/patch.rs`; `integracao/atualizacao.rs` | `dados/tabela.bin` |
| escrita atômica e rollback `.wyd-bak` | `patch.rs` (`aplicar`) | `integracao/patch.rs` (falha no meio restaura) | diretório temporário |
| executável, diretório e processo | `jogo.rs` (`planejar`, `abrir`) | inline `jogo`; UI `jogar_*` | executável falso em teste; `WYD.exe` não versionado |
| assinatura e rotação de chave | `signature.rs`, `bin/wyd-manifest-sign.rs` | `integracao/assinador.rs`; `contrato/assinatura.rs` | `assinatura/*` |

## Janela `wyd-launcher-ui` (matriz `U0`, 2026-12-15)

`crates/wyd-launcher-ui/src/main.rs` tem 1.137 linhas, `<h2>` de configuração e `web/index.html` estático de 433 linhas; a UI pertence ao sistema `wyd-launcher` (plano `planejamento-0.1.0/wyd-launcher/docs/planos/reorganizacao-da-ui-em-camadas.md`). Há **21 testes inline** em `main.rs` e **nenhum** em `tests/`; não há `EstadoDaTela` nem `tests/estado.rs` ainda.

| Comando / entrada | Núcleo chamado | Estado / saída | Teste | Lacuna |
|---|---|---|---|---|
| `estado` | `estado_do_dir` → `config_jogo::ler_ou_padrao`, `MODOS`, `integridade` → `manifest::Manifest::from_json`, `signature::TrustStore`, `verify::verify` | `EstadoDto` (pasta, executável, `ConfigDto`, modos, `IntegridadeDto`, avisos) | `estado_de_pasta_nova_usa_padrao_e_avisa`, `estado_mostra_config_real_e_executavel_presente`, `modos_do_dto_seguem_a_tabela_do_cliente`, `integridade_legada_nao_duplica_o_aviso_na_pagina` | sem teste de janela Tauri/WebView |
| `salvar` | `salvar_em` → `ConfigJogo::definir_*` → `config_jogo::salvar` | `EntradaConfig` (8 campos, `deny_unknown_fields`) → `Result<String, String>` | `salvar_grava_cada_campo_na_posicao_que_o_cliente_le`, `salvar_e_reler_devolve_exatamente_o_que_a_tela_escolheu`, `campo_a_mais_no_formulario_e_recusado` | erro ainda é `String` |
| `atualizar` | `atualizar_em` (spawn_blocking) → `ler_manifesto` → `http::FonteHttp` → `patch::aplicar`; evento `patch-progresso` | `ProgressoDto`; `Result<String, String>` | `manifesto_valido_vira_confiavel_para_atualizar`; núcleo em `tests/integracao/atualizacao.rs` | `atualizar_em` sem teste inline (precisa de `AppHandle`) |
| `jogar` | `jogar_em` → `integridade` → `jogo::planejar` → `salvar_em` → `jogo::abrir`; erro 740 vira mensagem de elevação | `Option<EntradaConfig>` → `Result<String, String>` | `jogar_recusa_cliente_ausente_sem_criar_config`, `jogar_recusa_nome_fora_da_pasta`, `jogar_aplica_a_configuracao_antes_de_abrir`, `jogar_nao_abre_com_integridade_divergente` | abertura real é smoke Windows (`U5`) |
| `escolher_pasta` | diálogo Tauri + `estado_do_dir` | atualiza `Estado.dir` e devolve `EstadoDto` | nenhum | depende de WebView; sem teste no Linux |
| `--check` (CLI) | `arg_valor`, `estado_do_dir` | imprime resumo; exit 0/1 | `argumento_vem_depois_da_flag`, `flag_sem_valor_nao_engole_a_proxima_flag` | caminho `--check` de `main` sem teste de processo |
| página `web/index.html` | `invoke("estado"/"salvar"/"atualizar"/"jogar"/"escolher-pasta")`; listener `patch-progresso` | formulário de 8 campos; selo, integridade, progresso | `pagina_envia_exatamente_os_oito_campos_do_comando`, `pagina_nao_oferece_campo_que_o_cliente_forca_ou_ignora`, `faixa_dos_controles_bate_com_a_faixa_que_o_comando_aceita` | acessibilidade e foco só por checklist manual (`U4`) |

**Estados e erros mapeados:** `Estado { dir, exe }`; `EstadoDto`/`ConfigDto`/`ModoDto`/`IntegridadeDto`; `ManifestoLocal::{Ausente, Invalido, Confiavel}`; `IntegridadeDto.estado` em `ok`/`divergente`/`ausente`/`invalido`; `Erro` do núcleo vira texto em `Result<_, String>` e `WYDLauncher.log`. As telas da primeira versão são **jogar** (selo, integridade, atualizar, jogar, escolher pasta) e **configuração** (8 campos + salvar), na mesma página estática.

*Página de arquitetura. O núcleo existe em `crates/wyd-launcher/`; a matriz `L0` cobre manifesto, `Config.bin`, `serverlist`/`sn.bin`, patch e abertura, e a matriz `U0` cobre os cinco comandos da janela e o CLI `--check`. O empacotamento NSIS e a distribuição do cliente não existem.*
