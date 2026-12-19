> Pergunta: "quais unidades de código o `wyd-launcher` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-launcher`
> Dono: equipe do wyd-launcher

**Estado:** vigente (2026-12-19); `L0`, `L1`, `L2`, `L3`, `L4`, `L5`, `L6` e `U1`–`U4`/`U6` executados. O núcleo existe em `crates/wyd-launcher/` (68 `.rs` em `src/`, incluindo o assinador e os 7 de `api/`; 23 `.rs` de teste; 161 testes `#[test]`, sendo 67 em `src/` e 94 em `tests/`, mais 66 da UI: 13 estado + 50 comando + 3 guardas, sem inline). Em 2026-12-18 a revisão de endurecimento limitou `FonteHttp` ao `size` declarado no manifesto, com erro de fonte no excesso (`lacunas.md` §5). Em 2026-12-19 a revisão de supervisão de processo (`lacunas.md` §6) fez `ProcessoLocal` usar `Stdio::null` e recolher o filho em thread de fundo, com 2 testes Linux em `tests/integracao/processo.rs`. A `L2` extraiu `modelo/` e `dominio/` puros; a `L3` extraiu `porta/` (`Fonte`, `Arquivo`, `Processo`, `Relogio`), `aplicacao/` (quatro casos de uso) e `adaptador/arquivo/` (`ArquivoLocal`); a `L4` moveu HTTP, fonte de diretório, processo, relógio e formatos (`serverlist`/`sn.bin`, `Config.bin`, `WYT`) para `adaptador/`, com as fachadas de topo preservando a API pública; a `L5` criou `api/` (`Api::com_portas` para dublês, `ErroApi` e `Progresso`/`PlanoAtualizacao` tipados) e fez a UI importar só `wyd_launcher::api`, sem `TrustStore`/`verify`/`patch::aplicar`. A `L6` (2026-12-15) dividiu os três arquivos acima do teto em 14 módulos ≤300 (maior `dominio/canonizacao.rs`, 262), criou `tests/contrato/importacao.rs` (3: prova da guarda de importação pelo nome em árvore sintética, fronteira da UI e teto de 300 reprovando por nome) e fechou a fila do launcher; as fases `U1`–`U4` da UI foram executadas em 2026-12-16 (página em `web/{index.html,estilo.css,tela.js}`, 3 arquivos e 478 linhas) e a `U6` fechou `tests/guardas.rs` (3 testes: importação/borda Tauri, borda única de `#[tauri::command]` e teto 300 por nome em árvore sintética 300/301); a UI soma 3 `.rs` de teste (1832 linhas) e 66 testes verdes no Linux. `U5` (smoke Windows/WebView) está bloqueado por Windows/MSVC/WebView2 e foi pulado (limitação de CI Linux registrada no plano de testes); não há item não bloqueado no launcher; seguem bloqueados `Q-LC-1/2/4`, `G-19`, `U5` e `LLCH-04`. O empacotamento NSIS e a distribuição do cliente não existem (`LLCH-04` bloqueado por Windows/NSIS e pelo fluxo de release do `wyd-ops`).

## `canon`

- **Responsabilidade:** canonização RFC 8785 (JCS) do manifesto antes da assinatura; código puro em `dominio/canonizacao.rs`, com `canon.rs` como fachada.
- **API:** `canonicalize(&Value)`, `canonicalize_str(&str)`, `CanonError`.
- **Invariantes:** sem BOM, chaves ordenadas por unidade UTF-16, números na forma ECMAScript; inteiro > 2^53 e valor não finito são recusados; determinístico.
- **Depende de:** `serde_json`; sem IO.
- **Testes:** inline `dominio::canonizacao` (7); `tests/unidade/rfc8785.rs` (3: vetor RFC, ordem de campos, JSON inválido).

## `manifest`

- **Responsabilidade:** modelo e validação de forma do manifesto JSON (`schema`, `channel`, `version`, `client_build`, `min_version`, `files[]`, `key_id`, `published_at`); tipos em `modelo/manifesto.rs`, regra em `dominio/verificacao/` e `manifest.rs` como fachada.
- **API:** `Manifest::from_json`, `Manifest::validate`, `FileEntry`, `ManifestError`, `SCHEMA`.
- **Invariantes:** `schema` = 1; canal `stable`/`beta`; semver; `client_build` e `sha256` hex de 64 minúsculos; caminho relativo sem `..`/absoluto/`\`/`:`; sem caminho duplicado; `files` não vazia; `url` só `https://`; campo desconhecido reprova (`deny_unknown_fields`).
- **Depende de:** `serde`, `serde_json`; sem rede ou disco.
- **Testes:** inline `dominio::verificacao` (11); `tests/contrato/manifesto.rs` (5); `tests/contrato/schema.rs` (9).
- **Fixtures:** `tests/fixtures/manifesto-valido.json`, `tests/fixtures/assinatura/manifest.json`, `planejamento-0.1.0/wyd-launcher/docs/specs/manifest.schema.json`, `docs/specs/patch-1.0.0.json`.

## `signature`

- **Responsabilidade:** verificação Ed25519 destacada e leitura das chaves públicas; código puro em `dominio/assinatura/`, com `signature.rs` como fachada.
- **API:** `TrustStore::{new, keys, verify}`, `verificar`, `PublicKey`, `SignatureError`, `ler_chave`, `ler_chaves`, `hexadecimal`, `hex_fixo`.
- **Invariantes:** assinatura cobre os bytes canônicos (não o arquivo); `.sig` é hex minúsculo de 64 bytes; chave pública sem privada no repositório; `key_id` desconhecido é `UnknownKey`.
- **Depende de:** `dominio/canonizacao`, `ed25519-dalek`.
- **Testes:** inline `dominio::assinatura` (10); `tests/contrato/assinatura.rs` (7); `tests/unidade/ciclo-assinatura.rs` (4); `tests/integracao/assinador.rs` (6).
- **Fixtures:** `tests/fixtures/assinatura/{manifest.json,manifest.json.sig,chave-publica.hex,chave-errada.hex}`.

## `verify`

- **Responsabilidade:** ler o arquivo pela porta `Arquivo` e montar o relatório no caso de uso `aplicacao/verificar_manifesto.rs`; a classificação de divergência e o hash moram em `dominio/verificacao/` e `dominio/integridade.rs`.
- **API:** `verify(&Manifest, &Path) -> io::Result<Report>`, `Report::{is_ok, checked, divergences}`, `Divergence`, `sha256_hex`, `conferir_medicao` (reexportados); `aplicacao::verificar_manifesto::verificar(&Manifest, &dyn Arquivo, &Path)`.
- **Invariantes:** nunca escreve; divergência é resultado (`Missing`, `Size`, `Hash`); só erro de I/O não ausente sobe; tamanho é conferido antes do hash.
- **Depende de:** `modelo::manifesto`, `dominio::integridade`, `dominio::verificacao`, `porta::arquivo::Arquivo`; a fachada injeta `ArquivoLocal` (disco só leitura).
- **Testes:** inline `dominio::integridade` (1); `tests/unidade/hash.rs` (1: SHA-256 de vazio e `abc`); `tests/contrato/manifesto.rs` (5); `tests/contrato/modelo_dominio.rs` (3: pureza + verificação/integridade/canais em memória); `tests/contrato/aplicacao.rs` (9: pureza e portas); `tests/integracao/atualizacao.rs` (7, incluindo corpo acima do declarado).

## `patch`

- **Responsabilidade:** aplicar patch com verificação de tamanho/hash antes de escrever e rollback; `Aplicado` em `modelo/patch.rs`, integridade em `dominio/integridade.rs`, caso de uso e commit/rollback em `aplicacao/aplicar_atualizacao.rs` e `patch.rs` como fachada.
- **API:** `Fonte` (reexportada de `porta::fonte_http`), `FonteDeDiretorio`, `PatchError` (reexportado de `aplicacao::aplicar_atualizacao`), `aplicar(&Manifest, &mut dyn Fonte, &Path) -> Result<Aplicado, PatchError>`; caso de uso `aplicacao::aplicar_atualizacao::aplicar(&Manifest, &mut dyn Fonte, &dyn Arquivo, &Path)`.
- **Invariantes:** duas fases (conferência e commit); nada escrito se algum arquivo divergir; temporário + `.wyd-bak` + rename; falha de I/O restaura o anterior; caminho fora da raiz recusado.
- **Depende de:** `modelo::manifesto`, `modelo::patch`, `dominio::integridade`, `porta::fonte_http::Fonte` e `porta::arquivo::Arquivo`; a fachada injeta `ArquivoLocal` e reexporta `FonteDeDiretorio` de `adaptador/arquivo/`; sem rede própria.
- **Testes:** inline `patch` (1); `tests/contrato/aplicacao.rs` (dublês de `Arquivo`/`Fonte`: sucesso, recusa e rollback); `tests/integracao/patch.rs` (4: válido, corrompido, rollback, caminho fora); `tests/integracao/patch_duble.rs` (3 com dublê de `Fonte`: falha da fonte, tamanho divergente e rollback de arquivo novo + anterior); `tests/integracao/atualizacao.rs` (7, incluindo corpo acima do declarado).

## `http`

- **Responsabilidade:** fonte HTTP bloqueante para os arquivos do patch, com progresso, timeout e limite pelo `size` declarado.
- **API:** `FonteHttp::{new, com_tempo_limite, com_progresso}`, `TEMPO_LIMITE`, `Progresso`, `HttpError`; implementa `porta::fonte_http::Fonte` (reexportada como `patch::Fonte`); `http.rs` é fachada.
- **Adaptador:** driver `reqwest` em `adaptador/http/fonte.rs`, sobre a porta `porta/fonte_http.rs`.
- **Invariantes:** `https://`; `http://` só em loopback (`127.0.0.1`, `localhost`, `::1`); timeout de 30 s; lê em blocos de 64 KiB; lê no máximo `size` bytes declarados (um byte além vira erro de fonte `InvalidData`, sem acumular o restante); progresso por arquivo/bytes.
- **Depende de:** `reqwest` blocking.
- **Testes:** inline `adaptador::http::fonte` (2); `tests/contrato/adaptadores.rs` (portas); `tests/integracao/atualizacao.rs` (servidor local, 404, URL fora de loopback, timeout).

## `api`

- **Responsabilidade:** fronteira fina da janela (`L5`, 2026-12-15): compõe os casos de uso de `aplicacao/` com as portas e os adaptadores locais; `src/api/{mod,erro,estado,tela,configuracao,jogo,atualizacao}.rs` (7 arquivos, 736 linhas). O parsing das chaves e o `TrustStore` continuam encapsulados; a UI recebe estado, integridade e atualização já julgados.
- **API:** `Api::{local, local_com_chaves_publicas, com_portas, estado, manifesto, integridade, salvar, jogar, jogar_com_observador, preparar_atualizacao, aplicar_atualizacao}`; `ErroApi`, `ManifestoLocal`, `SituacaoIntegridade`, `Integridade`, `Estado`, `ConfigEstado`, `ModoEstado`, `EntradaConfig`, `PlanoAtualizacao`, `JogoAberto`, `FabricaFonte`, `Progresso`, `EXE_PADRAO`; reexporta `PublicKey`, `Manifest`, `Aplicado`, `JogoError` e `Gravacao`.
- **Invariantes:** `Api::com_portas(Arquivo, Processo, FabricaFonte, chaves)` substitui as portas por dublês; `Api::local_com_chaves_publicas(option_env!("WYD_MANIFEST_PUBLIC_KEY"))` mantém a chave embutida; `PlanoAtualizacao` só nasce de `preparar_atualizacao`; `jogar_com_observador` confere a integridade uma única vez e entrega o resultado ao observador antes de decidir; erro e progresso são tipados; a UI não chama `TrustStore`, `verify`, `patch::aplicar` nem `FonteHttp`.
- **Depende de:** `aplicacao/`, `porta/`, `dominio/`, `modelo/` e dos adaptadores locais (`ArquivoLocal`, `ProcessoLocal`, `FonteHttp`); as fachadas de topo continuam preservadas.
- **Testes:** `tests/contrato/interface.rs` (6: assinatura do fixture válida/inválida/ausente e UTF-8 inválido, estado e configuração com dublês, `jogar`/`jogar_com_observador` na ordem integridade→plano→configuração→processo com erros tipados e observador único, atualização com `Progresso` tipado, `PlanoAtualizacao::assinatura_ausente` e recusa de patch, erros de manifesto e varredura dos fontes da UI); UI com 66 testes (`tests/estado.rs` 13 + `tests/comando.rs` 50 + `tests/guardas.rs` 3, sem inline).

## `jogo`

- **Responsabilidade:** planejar e abrir o cliente `WYD.exe` dentro da pasta do jogo; regra no caso de uso `aplicacao/abrir_jogo.rs`, fachada em `jogo.rs` e porta `porta/processo.rs`.
- **API:** `planejar(&Path, &str, &[String]) -> Result<Plano, JogoError>`, `abrir(&Plano) -> Result<Aberto, JogoError>`, `iniciar`, `EXE_PADRAO`; caso de uso `aplicacao::abrir_jogo::{planejar, abrir, iniciar}` recebendo `&dyn Arquivo`/`&dyn Processo`.
- **Invariantes:** fail-closed se ausente/nome inválido; nada de shell; diretório de trabalho é a pasta do jogo; processo independente do launcher, com `stdin`/`stdout`/`stderr` em `/dev/null` e filho recolhido em thread de fundo (kill+wait se a thread falhar; `lacunas.md` §6); sem trava de instância.
- **Depende de:** `porta::arquivo::Arquivo` e `porta::processo::Processo`; `ProcessoLocal` (sobre `std::process`) em `adaptador/processo/mod.rs`; sem rede.
- **Testes:** inline `jogo` (6); `tests/contrato/aplicacao.rs` (dublês de `Arquivo`/`Processo`); `tests/contrato/adaptadores.rs` (portas); `tests/integracao/processo.rs` (2, Linux: zumbi e descritores); UI `jogar_*`.

## `serverlist`

- **Responsabilidade:** codec do formato `serverlist.bin` (10×11×64 = 7040 B) e `sn.bin` (143 B) do cliente 7662; tipos em `modelo/canal.rs`, regras em `dominio/lista_servidores.rs` e codec em `adaptador/formato/serverlist/{mod,bin,erro,sn}.rs`, com `serverlist.rs` como fachada.
- **API:** `build(&[Entrada])`, `decode(&[u8])`, `filled`, `validar_canal`, `canais_do_grid`, `parse_sn`, `build_sn`, `channel_row_count`, `Entrada`, `CanalJogo`, `SnInfo`, erros.
- **Invariantes:** cada célula 64 B ASCII com NUL e ofuscação `OBFUSCATION_KEY[63 - i]`; endereço ≤ 63 B (recusa 64 B); grupo 0..10 e canal 0..11 (`build` recusa fora da grade); `sn.bin` com slots de 9 B e contadores em +99 (`build_sn` recusa slot fora de 1..10, nome > 8 B e servidor ausente).
- **Depende de:** bytes puros; `modelo::canal` e `dominio::lista_servidores` sem IO.
- **Testes:** inline `adaptador::formato::serverlist` (5); `tests/contrato/serverlist_golden.rs` (3: golden tamanho, decode e encoder byte a byte); `tests/contrato/modelo_dominio.rs` (3: guarda de pureza e regras de canal em memória); `tests/integracao/serverlist_integracao.rs` (9: roundtrip, `sn`, recusas de tamanho/endereço/grupo/canal/slot/nome/limite).
- **Fixtures:** `tests/fixtures/serverlist/golden-7662.bin`, `tests/fixtures/serverlist/servers.txt`.

## `config_jogo`

- **Responsabilidade:** modelo e faixa de `Config.bin` (30 B: `Version` + `Config[14]`) em `modelo/configuracao/`; codec por seção em `adaptador/formato/configuracao/{mod,cabecalho,posicoes,trailer}.rs`; leitura, troca atômica e backup no caso de uso `aplicacao/preparar_configuracao.rs` sobre a porta `Arquivo`; fachada em `config_jogo.rs`.
- **API:** `ConfigJogo::{parse, to_bytes, padrao, com_valores, getters, definir_*}`; `ler`, `ler_ou_padrao`, `salvar`, `Gravacao`, `FILE_NAME`, `ConfigError`, `ModoVideo`, `MODOS` (11); caso de uso `aplicacao::preparar_configuracao::{ler, ler_ou_padrao, salvar}` recebendo `&dyn Arquivo`.
- **Invariantes:** arquivo com tamanho diferente de 30 (ou 32 com trailer) é recusado na leitura; setter valida faixa antes de mudar; escrita em `.tmp`, `.bak` e rename; cliente força/ignora posições 1, 7, 9 e 13 (não oferecidas na UI).
- **Depende de:** `modelo::configuracao` puro e `porta::arquivo::Arquivo`; `std::fs` só no adaptador `ArquivoLocal`; `tauri` não usado aqui.
- **Testes:** inline `modelo::configuracao` (12 puros) + `config_jogo` (5 de arquivo) = 17; o codec é coberto por ambos; `tests/contrato/config_jogo.rs` (4: vetor de 30 B, trailer de 2 B, tamanhos recusados e setters fora da faixa); `tests/contrato/aplicacao.rs` (dublês de `Arquivo`: padrão, gravação, backup e não reescrita); UI `salvar_*`, `modos_do_dto_*`, `pagina_*`.
- **Fixture:** **sem** `.bin` versionado em `tests/fixtures`; o valor medido do `Config.bin` real do cliente 7662 (`Version = 7649`, `Config = [7, 2, 20, 20, -1, 49, 2, 1, 1, 1, 0, 0, 0, 1]`) está fixado inline em `modelo/configuracao/tests.rs` e em `tests/contrato/config_jogo.rs` (30 B; trailer de 2 B no teste). Fixture binária versionada é `H`.

## `wyt`

- **Responsabilidade:** decodificar imagens `WYT` do cliente (magic `WT10`, pixels em +22, trailer 8 B, 24/32 bpp); código em `adaptador/formato/wyt.rs` e `wyt.rs` como fachada.
- **API:** `decode(&[u8]) -> Result<Wyt, WytError>`, `Wyt::bytes_por_pixel`, `MAGIC`, `PIXEL_OFFSET`, `TRAILER_LEN`, `BPP_ACEITOS`.
- **Depende de:** nenhum.
- **Testes:** inline `adaptador::formato::wyt` (7); `tests/unidade/wyt.rs` (3).

## `modelo/`, `dominio/`, `porta/`, `aplicacao/` e `adaptador/` (`L2`–`L4`, 2026-12-15)

- **Modelo:** `modelo/{manifesto,canal,patch}.rs` e `modelo/configuracao/{mod,erro,jogo,modos,tests}.rs` guardam os tipos puros (`Manifest`, `FileEntry`, `SCHEMA`; `Entrada`, `CanalJogo`, `SnInfo`, `GROUP_COUNT`/`CHANNEL_COUNT`; `Aplicado`; `ConfigJogo`, `ModoVideo`, `MODOS`, `ConfigError`).
- **Domínio:** `dominio/canonizacao.rs`, `dominio/assinatura/{mod,chaves,verificacao,tests}.rs`, `dominio/verificacao/{mod,erro,manifesto,medicao,tests}.rs`, `dominio/integridade.rs` e `dominio/lista_servidores.rs` guardam as regras puras (`canonicalize*`, `TrustStore`/`verificar`, `Manifest::validate`/`ManifestError`, `Divergence`/`Report`/`conferir_bytes`/`conferir_medicao`, `sha256_hex`/`conferir`/`caminho_dentro_da_raiz`, `ListaError`/`validar_canal`/`canais_do_grid`/`filled`/`channel_row_count`). O hash continua aqui, sem porta de hash.
- **Portas (`L3`):** `porta/fonte_http.rs` (`Fonte`), `porta/arquivo.rs` (`Arquivo`), `porta/processo.rs` (`Processo`) e `porta/relogio.rs` (`Relogio`), contratos de saída sem driver.
- **Aplicação (`L3`):** `aplicacao/{verificar_manifesto,aplicar_atualizacao,preparar_configuracao,abrir_jogo}.rs` orquestram domínio e portas; não abrem socket, arquivo ou processo nem leem ambiente.
- **Adaptadores (`L3`/`L4`):** `adaptador/arquivo/` (`ArquivoLocal` e `FonteDeDiretorio`) sobre `std::fs`; `adaptador/http/` (`FonteHttp`) sobre `reqwest`; `adaptador/processo/` (`ProcessoLocal`) sobre `std::process`; `adaptador/relogio/` (`RelogioLocal`) sobre `std::time`; `adaptador/formato/{serverlist,configuracao,wyt}` (`formato` privado ao crate e exposto pelas fachadas) para os codecs binários. Não há adaptador de ambiente: o plano §7 proíbe `std::env` no crate, e só o bin do assinador lê suas variáveis.
- **Invariante:** nenhum código em `src/modelo`, `src/dominio` ou `src/aplicacao` chama `std::fs`, `std::net`, `std::process`, `std::env`, `reqwest`, `File::`, `OpenOptions`, `Command::` ou socket, nem importa `crate::adaptador`/`adaptador::` ou `crate::api`/`api::`; adaptador não decide confiança.
- **Guarda:** `tests/contrato/modelo_dominio.rs` (3) varre `modelo/` e `dominio/` e prova regras puras com bytes/grade em memória; `tests/contrato/aplicacao.rs` (9) varre as três camadas e prova verificação, patch (sucesso, recusa e rollback), configuração e abertura com dublês em memória de `Arquivo`, `Fonte` e `Processo`; `tests/contrato/adaptadores.rs` (3) prova que os adaptadores concretos implementam as portas, que os drivers ficam em `src/adaptador/` e que o relógio aceita dublê; `ArquivoLocal` e `FonteDeDiretorio` são exercitados em diretório temporário. As fachadas `canon`, `signature`, `manifest`, `verify`, `serverlist`, `config_jogo`, `wyt`, `patch`, `http` e `jogo` preservam os caminhos públicos. A `L5` acrescentou `tests/contrato/interface.rs` (6) para a fronteira da API fina da UI, com dublês de `Arquivo`, `Processo` e `FabricaFonte`/`Fonte`, erro e progresso tipados, e varredura dos fontes da UI proibindo confiança e patch nela; as guardas de pureza passaram a proibir `adaptador`/`api`. A `L6` acrescentou `tests/contrato/importacao.rs` (3) para provar em árvore sintética que a guarda de importação reprova pelo nome, restringir toda a UI a `wyd_launcher::api` (também provado em árvore sintética) e reprovar pelo nome qualquer arquivo de `src/` acima de 300 linhas (com prova sintética); a varredura atual de `modelo`/`dominio`/`aplicacao` segue em `modelo_dominio.rs`/`aplicacao.rs`.

## `bin/wyd-manifest-sign`

- **Responsabilidade:** CLI fina do assinador de release (mesma canonização e verificação do crate).
- **API:** `sign --manifest <json> --out <dir>` e `verify --dir <dir>`; chave privada em `WYD_LAUNCHER_SIGNING_KEY` (secret), pública em `WYD_MANIFEST_PUBLIC_KEY`.
- **Invariantes:** valida a forma antes de assinar; nunca grava chave privada; `sign` imprime `key_id=` e `public_key=`.
- **Testes:** `tests/integracao/assinador.rs` (6).

## Matriz `L0` — campo → arquivo → teste → fixture (2026-12-15)

### Manifesto e schema

| Campo | Arquivo | Teste | Fixture / spec |
|---|---|---|---|
| `schema` | `modelo/manifesto.rs` (`SCHEMA`), `dominio/verificacao/` (`validate`) | `dominio::verificacao::tests`; `contrato/schema.rs` | `manifest.schema.json`; `manifesto-valido.json` |
| `channel` | `modelo/manifesto.rs` (`CHANNELS`), `dominio/verificacao/` | `dominio::verificacao::tests`; `contrato/manifesto.rs` | `manifesto-valido.json` |
| `version`, `min_version` | `dominio/verificacao/` (`is_semver`) | `dominio::verificacao::tests` | `manifesto-valido.json`; `patch-1.0.0.json` |
| `client_build` | `dominio/verificacao/` (`is_sha256`) | `dominio::verificacao::tests`; `contrato/schema.rs` | `manifesto-valido.json` |
| `files[].path` (relativo, sem duplicata) | `dominio/verificacao/` (`is_relative_path`) | `contrato/manifesto.rs`; `dominio::verificacao::tests` | `manifesto-valido.json` |
| `files[].size` | `dominio/verificacao/`, `dominio/integridade.rs`, `aplicacao/verificar_manifesto.rs`, `aplicacao/aplicar_atualizacao.rs`, `verify.rs`, `patch.rs` | `contrato/manifesto.rs`; `contrato/modelo_dominio.rs`; `contrato/aplicacao.rs`; `integracao/patch.rs` | `dados/tabela.bin`; `manifesto-valido.json` |
| `files[].sha256` | `dominio/verificacao/`, `dominio/integridade.rs`, `aplicacao/verificar_manifesto.rs`, `aplicacao/aplicar_atualizacao.rs`, `verify.rs`, `patch.rs` | `contrato/manifesto.rs`; `contrato/modelo_dominio.rs`; `contrato/aplicacao.rs`; `integracao/patch.rs` | `manifesto-valido.json`; `patch-1.0.0.json` |
| `files[].url` | `modelo/manifesto.rs`, `dominio/verificacao/`; `porta/fonte_http.rs`; `adaptador/http/fonte.rs` (`http.rs` fachada) | `dominio::verificacao::tests`; `integracao/atualizacao.rs` | `patch-1.0.0.json`; servidor local de teste |
| `key_id`, `published_at` | `modelo/manifesto.rs`, `dominio/assinatura/` | `integracao/assinador.rs`; `contrato/assinatura.rs` | `assinatura/manifest.json` |
| bytes canônicos / `.sig` | `dominio/canonizacao.rs`, `dominio/assinatura/` | `unidade/rfc8785.rs`; `unidade/ciclo-assinatura.rs` | `assinatura/manifest.json.sig`; `chave-publica.hex` |

### `Config.bin` — posições 0..13 (`modelo/configuracao/`; codec em `adaptador/formato/configuracao/`; caso de uso em `aplicacao/preparar_configuracao.rs`; fachada `config_jogo.rs`)

| Posição | Campo | Setter / leitura | Teste | Fixture / origem |
|---:|---|---|---|---|
| 0 | modo de vídeo (1..=11) | `MODOS`, `definir_modo_video`, `modo_video` | inline `modelo::configuracao`; UI `salvar_grava_cada...`, `modos_do_dto_...` | tabela do cliente (`0x54a062`–`0x54a616`); sem `.bin` versionado |
| 1 | suavização (0..=2) | `definir_suavizacao`, `suavizacao` | inline `modelo::configuracao` | cliente força 1; UI não oferece |
| 2 | som dos efeitos (0..=100) | `definir_som`, `som` | inline `modelo::configuracao`; UI `salvar_*` | `0x54a365`; vetor sintético 30 B |
| 3 | música (0..=100) | `definir_musica`, `musica` | inline `modelo::configuracao`; UI `salvar_*` | `0x54a378`; vetor sintético 30 B |
| 4 | reservado | `ConfigJogo` preserva | inline `modelo::configuracao` | `-1` no cliente real; não exposto |
| 5 | brilho (0..=100) | `definir_brilho`, `brilho` | inline `modelo::configuracao`; UI `salvar_*` | `0x54a4e2`–`0x54a50e` |
| 6 | cursor (1..=2) | `definir_cursor`, `cursor` | inline `modelo::configuracao`; UI `salvar_*` | `0x54a52c` |
| 7 | demo (0..=1) | `ConfigJogo` preserva | inline `modelo::configuracao` | `0x54a3b2`; não exposto |
| 8 | janela (0 = tela cheia, ≠0 = janela) | `definir_janela`, `janela` | inline `modelo::configuracao`; UI `salvar_*` | `0x54a3dd`; `0x54a7a9`/`0x54a7b5` |
| 9 | interface (0..=2) | `ConfigJogo` preserva | inline `modelo::configuracao` | cliente força 2; não exposto |
| 10 | câmera giratória (0/1) | `definir_camera_giratoria`, `camera_giratoria` | inline `modelo::configuracao`; UI `salvar_*` | `0x54a43d` |
| 11 | DXT (0 liga, 1 desliga) | `definir_dxt`, `dxt` | inline `modelo::configuracao`; UI `salvar_*` | `0x54a4b9` |
| 12 | teclado (0..=2) | `ConfigJogo` preserva | inline `modelo::configuracao` | faixa provada sem significado; não oferecido |
| 13 | câmera (0..=2) | `ConfigJogo` preserva | inline `modelo::configuracao` | cliente força 1; não exposto |

**Sem fixture binária:** o arquivo real `Config.bin` do cliente 7662 é a origem da tabela, mas não está versionado em `tests/fixtures`; `H` para fixture versionada.

### `serverlist.bin` e `sn.bin`

| Campo | Arquivo | Teste | Fixture |
|---|---|---|---|
| `grupo`, `canal`, `endereco` (10×11×64) | `modelo/canal.rs` (`Entrada`), `dominio/lista_servidores.rs`, `adaptador/formato/serverlist/{mod,bin}.rs` (`build`, `decode`; fachada `serverlist.rs`) | inline `adaptador::formato::serverlist`; `contrato/modelo_dominio.rs`; `integracao/serverlist_integracao.rs` | `serverlist/golden-7662.bin`, `serverlist/servers.txt` |
| célula 0 de status / host 64 B ofuscado | `adaptador/formato/serverlist/{mod,bin}.rs` (`OBFUSCATION_KEY`); regra em `dominio/lista_servidores.rs` | `contrato/serverlist_golden.rs`; `integracao/serverlist_integracao.rs` | `golden-7662.bin` |
| `sn.bin` (slots 9 B, 143 B, contadores +99) | `modelo/canal.rs` (`SnInfo`), `dominio/lista_servidores.rs` (`channel_row_count`), `adaptador/formato/serverlist/sn.rs` (`parse_sn`, `build_sn`; fachada `serverlist.rs`) | inline `adaptador::formato::serverlist`; `contrato/modelo_dominio.rs`; `integracao/serverlist_integracao.rs` | — (teste sintético) |

### Patch, integridade e abertura

| Campo / regra | Arquivo | Teste | Fixture |
|---|---|---|---|
| fonte dos bytes, progresso, timeout e limite pelo `size` declarado | `porta/fonte_http.rs`; `adaptador/http/fonte.rs` (`FonteHttp`; fachada `http.rs`) | `integracao/atualizacao.rs`; inline `adaptador::http::fonte`; `contrato/aplicacao.rs`; `contrato/adaptadores.rs` | servidor local de teste; `manifesto-valido.json` |
| tamanho e `sha256` de cada arquivo | `dominio/integridade.rs`, `dominio/verificacao/`, `aplicacao/verificar_manifesto.rs`, `aplicacao/aplicar_atualizacao.rs`, `verify.rs`, `patch.rs` | `unidade/hash.rs`; `contrato/modelo_dominio.rs`; `contrato/aplicacao.rs`; `integracao/patch.rs`; `integracao/patch_duble.rs`; `integracao/atualizacao.rs` | `dados/tabela.bin` |
| escrita atômica e rollback `.wyd-bak` | `aplicacao/aplicar_atualizacao.rs` (`aplicar`, sobre `porta/arquivo.rs`); `adaptador/arquivo/mod.rs` (`ArquivoLocal`); fachada `patch.rs` | `contrato/aplicacao.rs`; `integracao/patch.rs`; `integracao/patch_duble.rs` (falha no meio restaura e não deixa sobras) | diretório temporário |
| executável, diretório e processo | `porta/processo.rs`; `aplicacao/abrir_jogo.rs` (`planejar`, `abrir`); `adaptador/processo/mod.rs` (`ProcessoLocal`); fachada `jogo.rs` | inline `jogo`; `contrato/aplicacao.rs`; `contrato/adaptadores.rs`; UI `jogar_*` | executável falso em teste; `WYD.exe` não versionado |
| assinatura e rotação de chave | `dominio/assinatura/`, `bin/wyd-manifest-sign.rs` | `integracao/assinador.rs`; `contrato/assinatura.rs` | `assinatura/*` |

## Vetores, recusas e rollback (`L1`, 2026-12-15)

| Área | Vetor fixo | Recusa | Rollback | Teste |
|---|---|---|---|---|
| canonização | RFC 8785 §3.2.2.4 e ordem de campos | JSON inválido, inteiro > 2^53 | — | `tests/unidade/rfc8785.rs`, inline `dominio::canonizacao` |
| assinatura | `manifest.json` + `.sig` + chave pública de teste | manifesto alterado, `.sig` corrompido/maiúsculo, chave errada/desconhecida, encoding | — | `tests/contrato/assinatura.rs`, `tests/unidade/ciclo-assinatura.rs`, `tests/integracao/assinador.rs`, inline `dominio::assinatura` |
| hash | SHA-256 de vazio e `abc`; hashes das fixtures | hash divergente, arquivo ausente, tamanho divergente | — | `tests/unidade/hash.rs`, `tests/contrato/manifesto.rs`, `tests/contrato/modelo_dominio.rs` |
| patch | manifesto + `FonteDeDiretorio`/`FonteDuble` | corrompido, tamanho, fonte, caminho fora da raiz | falha no commit restaura anterior e remove novo; `.wyd-bak`/`.wyd-tmp` não sobram | `tests/integracao/patch.rs`, `tests/integracao/patch_duble.rs`, `tests/integracao/atualizacao.rs` |
| serverlist | `golden-7662.bin` (encoder e decoder) e `sn.bin` roundtrip | tamanho, endereço 64 B, grupo 10, canal 11, slot 0, nome 9 B, servidor ausente, canal inválido | — | `tests/contrato/serverlist_golden.rs`, `tests/integracao/serverlist_integracao.rs`, inline `serverlist` |
| config | vetor de 30 B do cliente 7662 e trailer de 2 B | tamanhos 0/29/31/33, setters fora da faixa, modo 12 | — | `tests/contrato/config_jogo.rs`, inline `modelo::configuracao` |

A `L1` é testes primeiro: não cria as camadas `modelo`/`dominio`/`aplicacao`/`porta`/`adaptador` nem muda a API pública de segurança; os testes usam o dublê `FonteDuble` sobre a porta `Fonte` existente, sem socket. A `L2` (2026-12-15) cria `modelo/` e `dominio/` puros, mantém a API pública por fachadas, adiciona a guarda `tests/contrato/modelo_dominio.rs` (3 testes) e não muda o comportamento coberto pela `L1`. A `L3` (2026-12-15) cria `porta/` e `aplicacao/`, move o commit/rollback e os casos de uso para a aplicação, mantém as fachadas e o adaptador `ArquivoLocal`, e adiciona `tests/contrato/aplicacao.rs` (9 testes) sem mudar o comportamento coberto pela `L1`/`L2`. A `L4` (2026-12-15) move HTTP, fonte de diretório, processo, relógio e os codecs `serverlist`/`sn.bin`, `Config.bin` e `WYT` para `adaptador/`, mantém as fachadas e a API pública, e adiciona `tests/contrato/adaptadores.rs` (3 testes) sem mudar o comportamento observável. A `L5` (2026-12-15) criou a API fina em `src/api/` (7 arquivos, 736 linhas), migrou a UI para importar só `wyd_launcher::api` e adicionou `tests/contrato/interface.rs` (6 testes) sem mudar o comportamento observável; a UI ficou com 1053 linhas. A `L6` (2026-12-15) dividiu `modelo/configuracao/`, `dominio/verificacao/` e `dominio/assinatura/` em 14 módulos ≤300 com reexports e fachadas preservados, adicionou `tests/contrato/importacao.rs` (3 testes) e não mudou o comportamento observável. A `U1` da UI (2026-12-16) criou `lib.rs`, `estado.rs`, `erro.rs`, `comandos/{mod,configurar}.rs` e `tests/{estado,comando}.rs`; a `U2` (2026-12-16) extraiu o `EstadoDaTela` explícito (`Carregando`/`Pronta` com `concluir`, `recarregar`, `trocar_pasta` e `TransicaoInvalida`), integrou-o ao estado gerenciado do `main.rs` e centralizou em `erro.rs` todos os códigos, textos e registros de `ErroApi`; 43 testes verdes na UI naquele marco. A `U3` (2026-12-16) dividiu os cinco comandos em `comandos/{verificar,atualizar,configurar,escolher_pasta,abrir_jogo}.rs`, a borda Tauri em `adaptador/tauri.rs` e os caminhos/log em `adaptador/caminho.rs`; `main.rs` ficou com 65 linhas e a UI fechou com 13 `.rs` em `src/` (873 linhas), 51 testes verdes no Linux (13 estado + 38 comando, sem inline) e nenhum arquivo acima de 300 (maior `estado.rs`, 253); guarda de importação aceitando o crate irmão `wyd_launcher_ui`. A `U4` (2026-12-16) separou a página em `web/{index.html,estilo.css,tela.js}` (111 + 136 + 231 = 478 linhas) e tratou acessibilidade (rótulos `for`, foco visível, link para pular, regiões `status`/`aria-live`, `aria-busy`, `aria-valuetext` e `prefers-reduced-motion`), com 55 testes verdes na UI (13 estado + 42 comando): 4 testes novos de página leem os três arquivos e verificam o vínculo HTML/CSS/JS, os ids/rótulos, a acessibilidade e os cinco comandos IPC; a revisão visual foi feita em Chromium local (servidor estático) com árvore de acessibilidade, sem substituir o smoke Windows (`U5`).

## Janela `wyd-launcher-ui` (matriz `U0`, 2026-12-15)

`crates/wyd-launcher-ui/src/main.rs` tem 65 linhas (era 1.137 na aceitação, 1053 antes da `U1`, 931 antes da `U2` e 938 antes da `U3`; só composição e `--check`), `<h2>` de configuração e página estática em `web/{index.html,estilo.css,tela.js}` (111 + 136 + 231 = 478 linhas); a UI tem 13 `.rs` em `src/` (883 linhas): `lib.rs` (22), `estado.rs` (253), `erro.rs` (81), `comandos/` (298 em 6 arquivos: `mod` 10, `verificar` 95, `atualizar` 64, `configurar` 38, `escolher_pasta` 29, `abrir_jogo` 62) e `adaptador/` (164 em 3 arquivos: `mod` 4, `caminho` 59, `tauri` 101), todos ≤300. O import do launcher na UI é `wyd_launcher::api`, e a API fina encapsula confiança, integridade, configuração, download/aplicação e abertura. A UI pertence ao sistema `wyd-launcher` (plano `planejamento-0.1.0/wyd-launcher/docs/planos/reorganizacao-da-ui-em-camadas.md`). Há **66 testes**: 13 em `tests/estado.rs`, 50 em `tests/comando.rs` e 3 em `tests/guardas.rs` (`U1`–`U4`/`U6`, 2026-12-16; 8 novos em 2026-12-19), sem testes inline nos fontes; `EstadoDaTela` explícito em `estado.rs`, corpos em `comandos/*.rs`, borda Tauri e caminhos/log em `adaptador/`; `tests/guardas.rs` prova importação (`wyd_launcher::api` e Tauri só em `adaptador/tauri.rs`), borda única de `#[tauri::command]` e teto 300 por nome em árvore sintética 300/301. Não há smoke Windows (`U5`), bloqueado por Windows/MSVC/WebView2 e pulado em 2026-12-16; o CI Linux não compila WebView/Windows.

| Comando / entrada | Núcleo chamado | Estado / saída | Teste | Lacuna |
|---|---|---|---|---|
| `estado` | `estado_em`/`estado_do_dir` em `comandos/verificar.rs` → `Api::estado` / `Api::manifesto` / `Api::integridade` (confiança, assinatura e hash no núcleo; UI só registra em log) | `EstadoDto` (pasta, executável, `ConfigDto`, modos, `IntegridadeDto`, avisos), tipado na API como `Estado`/`Integridade` | `estado_de_pasta_nova_usa_padrao_e_avisa`, `estado_mostra_config_real_e_executavel_presente`, `modos_do_dto_seguem_a_tabela_do_cliente`, `integridade_legada_nao_duplica_o_aviso_na_pagina`, `manifesto_em_formato_legado_nao_reprova_o_jogador`, `manifesto_json_com_arquivo_ausente_retorna_divergente`, `manifesto_json_invalido_retorna_invalido`, `manifesto_json_sem_chave_retorna_nao_assinado`, `comando_estado_transiciona_e_recarrega_config_real`; `tests/estado.rs` (13) e `tests/guardas.rs` (3, `U6`); contrato em `tests/contrato/interface.rs` | sem teste de janela Tauri/WebView |
| `salvar` | `salvar_em`/`salvar_da_tela` em `comandos/configurar.rs` → `Api::salvar` (setters e gravação atômica no núcleo) | `EntradaConfig` da API (8 campos, `deny_unknown_fields`) → `Result<String, String>` na borda Tauri; `ErroApi` tipado no núcleo | `entrada_config_aceita_os_oito_campos`, `campo_obrigatorio_ausente_e_recusado`, `campo_extra_no_formulario_e_recusado`, `campo_a_mais_no_formulario_e_recusado`, `erro_de_entrada_em_campo_conhecido_e_recusado`, `comando_salvar_chama_o_nucleo_e_grava_no_disk`, `comando_salvar_recusa_campo_invalido_sem_gravar`, `salvar_grava_cada_campo_na_posicao_que_o_cliente_le`, `salvar_e_reler_devolve_exatamente_o_que_a_tela_escolheu`, `comando_salvar_usa_pasta_do_estado`, `mensagem_de_erro_de_configuracao_usa_codigo_estavel`; contrato em `tests/contrato/interface.rs` | erro vira texto na borda Tauri |
| `atualizar` | `atualizar_em` em `adaptador/tauri.rs` (spawn_blocking) → `atualizar_em_com` em `comandos/atualizar.rs` → `Api::preparar_atualizacao` → `Api::aplicar_atualizacao` (fonte e patch no núcleo); evento `patch-progresso` | `Progresso` tipado da API convertido em `ProgressoDto`; `Result<String, String>` | `manifesto_valido_vira_confiavel_para_atualizar` cobre também os logs de manifesto inválido e `.sig` ausente via `atualizar_em_com`; `atualizar_aplica_patch_registra_progresso_e_log` usa `FabricaFalsa`/`FonteFalsa` em memória e cobre patch aplicado, progresso e log; `atualizar_sem_manifesto_nao_registra_integridade` cobre o erro sem manifesto; `mensagem_de_manifesto_centraliza_registros_e_codigo` cobre os registros de manifesto; contrato com `FabricaFonte`/`Fonte` falsas e assinatura em `tests/contrato/interface.rs`; núcleo em `tests/integracao/atualizacao.rs` | o wrapper `atualizar_em` (emissão de `patch-progresso` precisa de `AppHandle`) não tem teste sem WebView; o corpo e os logs são cobertos por `atualizar_em_com` |
| `jogar` | `jogar_da_tela`/`jogar_em`/`jogar_em_com` em `comandos/abrir_jogo.rs` → `Api::jogar_com_observador` (integridade → plano → configuração → processo; observador registra a integridade uma vez; erro 740 vira `ErroApi::ElevacaoNecessaria`; `jogar_em_com` injeta a `Api` para teste com `ProcessoFalso`) | `Option<EntradaConfig>` → `Result<String, String>`; `ErroApi` tipado no núcleo | `jogar_recusa_cliente_ausente_sem_criar_config`, `jogar_recusa_nome_fora_da_pasta`, `jogar_aplica_a_configuracao_antes_de_abrir`, `jogar_nao_abre_com_integridade_divergente`, `jogar_com_sucesso_registra_pid_e_configuracao_aplicada`, `jogar_com_sucesso_sem_entrada_nao_aplica_configuracao`, `comando_jogar_usa_pasta_e_exe_do_estado`, `mensagem_de_erro_e_curta_e_tem_codigo_estavel`; contrato em `tests/contrato/interface.rs` | abertura real é smoke Windows (`U5`) |
| `escolher_pasta` | diálogo Tauri em `adaptador/tauri.rs` + `escolher_pasta_em` em `comandos/escolher_pasta.rs` | atualiza `EstadoDaTela` e devolve `EstadoDto`; troca recusada durante carga | `comando_escolher_pasta_troca_pasta_e_preserva_exe`, `comando_escolher_pasta_cancelado_recarrega_pasta_atual`, `comando_escolher_pasta_recusa_troca_durante_carga` | diálogo/WebView em si depende de smoke Windows (`U5`) |
| `--check` (CLI) | `resolver_pasta`/`resolver_exe` em `adaptador/caminho.rs`, `resultado_check`/`estado_do_dir` em `comandos/verificar.rs` | imprime resumo; exit 0/1 | `argumento_vem_depois_da_flag`, `flag_sem_valor_nao_engole_a_proxima_flag`, `resolver_pasta_e_exe_leem_os_argumentos`, `resolver_pasta_e_exe_caem_no_padrao_com_valor_vazio_ou_ausente`, `pasta_padrao_e_a_pasta_do_executavel_atual`, `registrar_log_ignora_pasta_inexistente`, `comando_check_resume_estado_e_reprova_executavel_ausente` | caminho `--check` de `main` sem teste de processo |
| página `web/{index.html,estilo.css,tela.js}` | `IPC("estado"/"salvar"/"atualizar"/"jogar"/"escolher_pasta")`; listener `patch-progresso` | formulário de 8 campos; selo, integridade, progresso; HTML/CSS/JS separados | `pagina_envia_exatamente_os_oito_campos_do_comando`, `pagina_nao_oferece_campo_que_o_cliente_forca_ou_ignora`, `faixa_dos_controles_bate_com_a_faixa_que_o_comando_aceita`, `pagina_separa_estrutura_estilo_e_comportamento`, `pagina_usa_ids_existentes_e_rotulos_nos_controles`, `acessibilidade_de_foco_status_e_movimento`, `pagina_chama_os_cinco_comandos_e_nao_expoe_credencial` | revisão visual/árvore de acessibilidade em Chromium local (`U4`); smoke de janela/WebView em `U5` |

Guarda transversal dos comandos: `modulos_de_comando_nao_fazem_io_direto` verifica que `src/comandos/*.rs` não usa IO direto nem Tauri; os 50 testes de `tests/comando.rs` estão distribuídos nas linhas acima.

**Estados e erros mapeados:** `EstadoDaTela` (`Carregando { dir, exe }` / `Pronta { dir, exe, estado }`, com `concluir`, `recarregar`, `trocar_pasta` e `TransicaoInvalida`) em `src/estado.rs`, usado como estado gerenciado do `main.rs` e consumido pelos corpos em `src/comandos/`; `EstadoDto`/`ConfigDto`/`ModoDto`/`IntegridadeDto` (DTOs e serialização continuam na UI); `ManifestoLocal::{Ausente, Invalido, Confiavel}`, `SituacaoIntegridade` e `EntradaConfig` vêm de `wyd_launcher::api`; `IntegridadeDto.estado` em `ok`/`divergente`/`ausente`/`invalido`; `ErroApi` tipado no núcleo vira `MensagemDeErro` (código estável + texto curto + registros de Jogar/Atualizar/integridade) em `src/erro.rs`, texto em `Result<_, String>` na borda Tauri e registro em `WYDLauncher.log`. As telas da primeira versão são **jogar** (selo, integridade, atualizar, jogar, escolher pasta) e **configuração** (8 campos + salvar), na mesma página estática.

*Página de arquitetura. O núcleo existe em `crates/wyd-launcher/` (68 `.rs` em `src/`, 23 `.rs` de teste, 4959 linhas em `src/`, maior `dominio/canonizacao.rs` com 262 linhas; `api/` tem 7 arquivos e 736 linhas, maior `api/estado.rs` com 240); a matriz `L0` cobre manifesto, `Config.bin`, `serverlist`/`sn.bin`, patch e abertura, a seção `L1` cobre vetores/recusas/rollback, a `L2` cobre modelo/domínio puros com guarda de pureza, a `L3` cobre portas e aplicação com dublês em memória, a `L4` cobre adaptadores e formatos com guarda de portas, a `L5` cobre a API fina da UI com erro/progresso tipados (varredura hoje em todos os fontes da UI), a `L6` cobre a prova da guarda de importação, a fronteira da UI e o teto de 300 por nome, a matriz `U0` cobre os cinco comandos da janela e o CLI `--check`, a `U1` cobre estado, parsing, erro e Salvar sem WebView, a `U2` cobre as transições de `EstadoDaTela` e a centralização de `MensagemDeErro`, a `U3` cobre a divisão dos cinco comandos, a borda Tauri/caminhos e a guarda de IO direto nos comandos, e a `U4` cobre a página em HTML/CSS/JS separados, a acessibilidade e o vínculo com os comandos IPC, e a `U6` cobre importação, borda Tauri única e teto 300 por nome (`tests/estado.rs`, `tests/comando.rs` e `tests/guardas.rs`, 66 testes). O empacotamento NSIS e a distribuição do cliente não existem.*
