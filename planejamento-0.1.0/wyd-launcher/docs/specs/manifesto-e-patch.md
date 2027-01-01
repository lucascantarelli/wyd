# Manifesto e patch — formato, canonização, assinatura e verificação

> Pergunta: "como o manifesto do patch é escrito, canonizado, assinado e verificado antes de o launcher tocar no cliente?"
> Público: desenvolvimento do launcher, `wyd-client` (produz o patch), `wyd-ops` (assina e publica), segurança
> Dono: equipe do `wyd-launcher`
> Base: `docs/arquitetura/adr/adr-lch-0001-manifesto-canonico-assinado.md`; `lacunas.md` `LLCH-01`/`LLCH-03`; `docs/specs/patch-1.0.0.json`; `crates/wyd-launcher/src/modelo/manifesto.rs`; `crates/wyd-launcher/src/dominio/verificacao/`; `crates/wyd-launcher/src/verify.rs`; `wyd-client/registro-do-cliente.md` §5.1
> Revisado em: 2026-12-15

**Estado:** vigente (2026-12-15; decisão de 2026-11-25). O formato e a ordem de verificação estão fixados pelo `ADR-LCH-0001`. **Têm código** a leitura de forma, a conferência de hash, a canonização RFC 8785 e, desde 2026-12-02, a aplicação com rollback
(`crates/wyd-launcher/src/dominio/canonizacao.rs`, fachada `canon.rs`, vetor do RFC em `tests/unidade/rfc8785.rs`); desde a `L1` (2026-12-15) os vetores, recusas e o rollback também têm testes de contrato/integração com dublê da porta `Fonte` (`tests/contrato/config_jogo.rs`, `tests/integracao/patch_duble.rs`, `tests/unidade/hash.rs`); a `L2` (2026-12-15) separou `modelo/` e `dominio/` puros com fachadas de topo e guarda `tests/contrato/modelo_dominio.rs`; a `L3` (2026-12-15) extraiu as portas (`Fonte`, `Arquivo`, `Processo`, `Relogio`), os casos de uso em `aplicacao/` e o adaptador `ArquivoLocal`, preservando a API pública, com a guarda `tests/contrato/aplicacao.rs`; a `L4` (2026-12-15) moveu HTTP, fonte de diretório, processo, relógio e formatos para `adaptador/`, manteve fachadas/API e adicionou `tests/contrato/adaptadores.rs`; a `L5` (2026-12-15) criou a API fina em `src/api/` (`Api::com_portas`, `ErroApi`, `Progresso` e `PlanoAtualizacao` tipados) e migrou a UI para importar só `wyd_launcher::api`, com `tests/contrato/interface.rs`; a `L6` (2026-12-15) dividiu `modelo/configuracao.rs`, `dominio/verificacao.rs` e `dominio/assinatura.rs` em 14 módulos ≤300 com fachadas preservadas e criou `tests/qualidade/importacao.rs` (prova da guarda de importação pelo nome, UI só `api` e teto de 300 reprovando por nome); a assinatura Ed25519 tem
verificação (`crates/wyd-launcher/src/dominio/assinatura/`, fachada `signature.rs`), assinador de release
(`crates/wyd-launcher/src/bin/wyd-manifest-sign.rs`) e passo no `.github/workflows/release.yml` — a
chave e a rotação estão em §3.1 e §3.2.

Este é o descritor que o `ADR-LCH-0001` nomeia. Ele descreve o **envelope**: como o manifesto é escrito, o que é assinado, em que ordem o launcher verifica e onde cada regra mora no código. **O conteúdo do patch não é deste dono:** quais arquivos a `0.1.0` entrega está fechado por `LCLI-02` (opção A, 2026-11-25) em `wyd-client/registro-do-cliente.md` §5.1, e o manifesto medido apenas o transcreve.

## 1. Formato

O manifesto é um arquivo JSON UTF-8 com seis campos de topo e uma lista de arquivos.

| Campo | Tipo | Regra | Origem |
|---|---|---|---|
| `schema` | inteiro | exatamente `1`; valor novo exige código novo, não fallback | `SCHEMA` em `modelo/manifesto.rs` |
| `channel` | string | `stable` ou `beta`, os mesmos de `portal.launcher_release.channel` | `CHANNELS` em `modelo/manifesto.rs` |
| `version` | string | não vazio; é o semver da release | `Manifest::validate` em `dominio/verificacao/` |
| `client_build` | string | SHA-256 do build do cliente: 64 dígitos hex minúsculos | `Manifest::validate` |
| `min_version` | string | não vazio; versão mínima que aceita o patch | `Manifest::validate` |
| `files[]` | lista | não vazia; cada item tem `path`, `size`, `sha256` e, opcionalmente, `url` | `FileEntry` em `modelo/manifesto.rs` |
| `files[].path` | string | relativo à raiz do cliente, separador `/`, sem `..`, sem raiz absoluta, sem letra de unidade, sem `\` | `is_relative_path` em `dominio/verificacao/manifesto.rs` |
| `files[].size` | inteiro | tamanho em bytes | `FileEntry` |
| `files[].sha256` | string | 64 dígitos hex minúsculos | `is_sha256` |
| `files[].url` | string | ausente ou `https://…`; ausente enquanto não há host de release publicado | `Manifest::validate` |

A ordem de `files` não é validada pelo código; o manifesto medido lista em ordem de caminho. Um caminho repetido reprova antes de qualquer leitura de disco, porque dois registros do mesmo arquivo tornam a aplicação ambígua.

### Recusas de forma

Toda recusa acontece **antes** de o launcher abrir um arquivo do cliente, e cada uma tem variante própria em `ManifestError`:

| Recusa | Variante | Gatilho |
|---|---|---|
| JSON inválido | `Json` | texto que não desserializa |
| schema desconhecido | `Schema` | `schema` diferente de `1` |
| canal desconhecido | `Channel` | valor fora de `stable`/`beta` |
| campo vazio | `Empty` | `version` ou `min_version` em branco |
| build inválido | `ClientBuild` | `client_build` que não é SHA-256 |
| manifesto sem arquivos | `NoFiles` | `files` vazio |
| caminho inválido | `Path` | absoluto, com `..`, com `\` ou com `:` |
| caminho repetido | `DuplicatePath` | dois itens com o mesmo `path` |
| hash inválido | `Sha256` | hash com tamanho errado ou maiúsculas |
| URL inválida | `Url` | `url` que não começa por `https://` |

## 2. Canonização

A assinatura cobre **bytes canônicos**, não o arquivo como ele foi editado. O `ADR-LCH-0001` fixa **RFC 8785 (JCS)**: UTF-8 sem BOM, sem espaço insignificante, chaves ordenadas por unidade de código UTF-16, números na forma do `Number::toString` do ECMAScript e sem quebra de linha final.

Consequência que o produtor precisa respeitar: o mesmo manifesto reindentado tem a mesma forma
canônica — a assinatura continua válida —, mas trocar um `0.1.0` por `1.0.1`, reordenar a lista ou
trocar um hash muda os bytes canônicos e invalida a assinatura.

**Implementada em 2026-11-25** em `crates/wyd-launcher/src/dominio/canonizacao.rs` (fachada `canon.rs` desde a `L2`): `canonicalize` e
`canonicalize_str` ordenam chave por unidade de código UTF-16, escapam só o que a RFC manda e
formatam número pela regra do ECMAScript; inteiro acima de 2^53 e valor não finito são recusados em
vez de arredondados. O vetor normativo da RFC está em `tests/unidade/rfc8785.rs`. Detalhe que a implementação
obrigou: sem a feature `float_roundtrip`, o `serde_json` lê `333333333.33333329` como o `f64` vizinho
errado (1 ulp, `…54` em vez de `…55`) e o vetor do RFC falha — a feature está ligada no `Cargo.toml`
do crate.

**Ponto ainda não fixado pelo ADR:** se o launcher **recusa** bytes não canônicos ou **normaliza** o documento recebido antes de verificar. As duas leituras preservam a garantia (a assinatura é sobre a forma canônica), e a escolha muda a mensagem de erro e o teste de borda; ela precisa ser tomada antes da primeira assinatura real.

## 3. Assinatura

- **Algoritmo:** Ed25519, assinatura **destacada** — arquivo irmão `manifest.json.sig` do `manifest.json`.
- **Cobertura:** os bytes canônicos do §2, nada mais; nome do arquivo, data e canal fora do JSON não são assinados.
- **Chave pública e `key_id`:** embutidos no launcher, em `config` (`docs/arquitetura/componentes.md`).
- **Chave privada:** só no secret do `wyd-ops`; nunca no binário, no repositório nem no manifesto.
- **Rotação:** exige executável novo que confie na chave nova — a pública aceita **lista**, e é a sobreposição que evita bloquear quem ainda não atualizou; não exige migration, e `portal.launcher_release.manifest_sha256` continua sendo o registro de publicação. Procedimento em §3.2.

**Verificação implementada em 2026-11-25** em `crates/wyd-launcher/src/dominio/assinatura/` (fachada `signature.rs` desde a `L2`; dividido em módulos na `L6`)
(`TrustStore::verify` e `verificar`): canonicaliza o manifesto, decodifica o `.sig` com
`hex_fixo::<64>`, confere com a chave pública Ed25519 do `key_id` e falha em `SignatureError`
(`UnknownKey`, `SignatureEncoding`, `KeyEncoding`, `PublicKey`, `Invalid`, `Canon`). O mesmo
`hex_fixo`, `hexadecimal` e `ler_chave` servem ao assinador (§3.1), então o formato tem um dono
só. Fixture real em `tests/fixtures/assinatura/`
(manifesto, `.sig`, chave pública e chave errada). O **encoding** dos 64 bytes, que o ADR deixou para
a primeira implementação, ficou fixado: **hexadecimal minúsculo** com 128 caracteres, espaço ou
quebra de linha nas pontas tolerados; a chave pública usa a mesma forma, 64 caracteres.

### 3.1 Onde a assinatura é produzida

**Fechada em 2026-12-05 (`LLCH-05`).** O assinador é o binário
`crates/wyd-launcher/src/bin/wyd-manifest-sign.rs`, do próprio crate que verifica: ele canoniza com
`canonicalize`, o mesmo código que o `TrustStore` usa, então não existe segunda implementação de
RFC 8785 para divergir — foi por duplicar isso que o crate `crates/wyd-ops-signer` foi **removido em
2026-12-04** (decisão D-05, workspace único). A chave privada continua sendo da operação e chega por
`WYD_LAUNCHER_SIGNING_KEY`; ela nunca entra no repositório nem no binário.

| Comando | Lê | Escreve ou imprime |
|---|---|---|
| `cargo run -p wyd-launcher --bin wyd-manifest-sign -- sign --manifest <json> --out <dir>` | `WYD_LAUNCHER_SIGNING_KEY` | `<dir>/manifest.json` (forma canônica, com `key_id`) e `<dir>/manifest.json.sig`; imprime `key_id=` e `public_key=<key_id>=<hex>` para preencher a variable |
| `cargo run -p wyd-launcher --bin wyd-manifest-sign -- verify --dir <dir>` | `WYD_MANIFEST_PUBLIC_KEY` | confere o par com a chave que o executável embute |

`sign` valida a forma com `Manifest::from_json` **antes** de assinar: manifesto que o launcher
recusaria não vira release. O job `manifesto-assinado` do `.github/workflows/release.yml` roda em
`windows-latest` e faz tudo num job só: constrói o assinador e o `WYDLauncher.exe`, assina, confere o
par contra a variable, procura **no executável** os bytes da chave que assinou e publica um artefato
único, `manifesto-e-launcher`, com `manifest.json`, `manifest.json.sig` e `WYDLauncher.exe` — em tag
os três vão também para o GitHub Release. Job único de propósito: separar permitiria publicar par e
executável que não se conhecem, e o passo da chave dentro do `.exe` é o que prova que o manifesto
publicado é conferido pelo executável publicado.

**Formatos.** `WYD_LAUNCHER_SIGNING_KEY` (secret) e `WYD_MANIFEST_PUBLIC_KEY` (variable, material
público) usam `key_id=hex`; sem `key_id` a chave vale como `default`. A pública aceita **lista**
separada por `,`/`;` — `key_id=hex,key_id=hex` —, e é essa lista que torna a rotação segura. O
executável lê a variable em compile-time (`option_env!("WYD_MANIFEST_PUBLIC_KEY")`), no job
`launcher /` do `.github/workflows/ci.yml`. Esse job procura os bytes de cada chave dentro do
`WYDLauncher.exe` e reprova quando a variable está definida e a chave não está no binário: ecoar a
variable não prova que o `rustc` a recebeu, e um executável sem chave sai com o selo "não assinado"
sem ninguém notar.

### 3.2 Rotação de chave

Um executável já instalado **recusa** manifesto assinado por chave que ele não conhece
(`SignatureError::UnknownKey` → estado `invalido` na janela). Por isso a troca é com sobreposição,
nunca em um passo:

1. **Gerar o par novo** fora do repositório: `openssl rand -hex 32` para os 32 bytes da semente, e um
   `key_id` novo e estável (`wyd-launcher-2`). A pública sai do próprio `sign`, que imprime
   `public_key=`, com a semente em `WYD_LAUNCHER_SIGNING_KEY`.
2. **Publicar executável que confia nas duas chaves.** A variable `WYD_MANIFEST_PUBLIC_KEY` passa a
   `wyd-launcher-1=<hex antiga>,wyd-launcher-2=<hex nova>` e o job `launcher /` reconstrói o
   `WYDLauncher.exe`. Enquanto os jogadores não atualizam, os dois `key_id` são aceitos.
3. **Trocar o secret** `WYD_LAUNCHER_SIGNING_KEY` para `wyd-launcher-2=<semente nova>`. O próximo
   manifesto publicado sai com o `key_id` novo, e o executável do passo 2 o aceita.
4. **Confirmar** que o par publicado verifica: o job `manifesto-assinado` roda `verify` com a
   variable; num cliente já instalado, o selo do manifesto deve dizer "assinado".
5. **Retirar a chave antiga** da variable na release seguinte do launcher, quando a base instalada já
   tiver o executável do passo 2. Daí em diante o `key_id` antigo reprova — que é o efeito desejado
   quando a chave foi trocada por suspeita.

**Se a chave privada vazar**, os passos 1–3 sem esperar o passo 5: publicar o executável com as duas
chaves, trocar o secret e tratar todo manifesto assinado com a chave antiga como suspeito. Nada disso
exige migration: `portal.launcher_release.manifest_sha256` continua sendo o registro de publicação.

**O que a rotação não resolve:** executável que confia só na chave antiga recusa o manifesto novo. É
por isso que o executável do passo 2 sai **antes** da troca do secret.

## 4. Ordem de verificação

O launcher não aplica nada antes de a origem estar provada. A ordem é parte do contrato, porque verificar depois de escrever não protege nada:

| # | Passo | Mora em | Estado (2026-11-25) |
|---|---|---|---|
| 1 | baixar `manifest.json` e `manifest.json.sig` por HTTPS, com timeout; os arquivos do patch têm timeout e limite de corpo pelo `size` declarado | `porta/fonte_http.rs`, `adaptador/http/fonte.rs` e `api/atualizacao.rs` | **implementado** para arquivos do patch; a fonte HTTP fica no adaptador e a API fina a encapsula em `Api::aplicar_atualizacao` desde a `L5` |
| 2 | canonizar o manifesto (RFC 8785) | `canon` | **implementado** (falta ligar ao passo 3) |
| 3 | verificar a assinatura contra a pública do `key_id` | `signature` | **implementado** |
| 4 | desserializar e validar a forma (§1) | `Manifest::from_json` | **implementado** |
| 5 | conferir `size` e `sha256` de cada arquivo sob a raiz do cliente | `verify` | **implementado** (caso de uso em `aplicacao/verificar_manifesto.rs` pela porta `Arquivo` desde a `L3`) |
| 6 | aplicar o patch só com relatório sem divergência | `patch` | **implementado** (2026-12-02; caso de uso em `aplicacao/aplicar_atualizacao.rs` desde a `L3`, fachada `patch.rs` com `ArquivoLocal`) |

A validação de forma vem **depois** da assinatura no desenho: um manifesto não autenticado não chega ao passo 4, e nenhuma regra de forma é aplicada antes de a origem estar provada. Hoje o crate expõe os passos 4 e 5 isolados — é o que `LCLI-02` exigia e o que os testes cobrem.

**Download dos arquivos do patch (2026-12-05).** O passo 6 recebe os bytes pela porta
`porta::fonte_http::Fonte` (`crates/wyd-launcher/src/porta/fonte_http.rs`, desde a `L3`); o
launcher usa `http::FonteHttp` (adaptador em `crates/wyd-launcher/src/adaptador/http/fonte.rs`, fachada `http.rs`), que implementa essa porta e baixa a `url` declarada em
cada arquivo do manifesto por HTTPS — tempo limite de 30 s cobrindo conexão, cabeçalho e corpo,
corpo lido em blocos de 64 KiB com progresso por arquivo e por bytes. A leitura para no `size`
declarado no manifesto (lê no máximo um byte além): corpo maior vira erro `InvalidData` da fonte
(`PatchError::Fonte`), sem acumular o restante; o arquivo exatamente declarado continua aceito e a
conferência de `size`/`sha256` em `aplicar_atualizacao` permanece a fronteira final (`V`, 2026-12-18).
`http://` é aceito apenas em
loopback (`127.0.0.1`, `localhost`, `::1`), para teste e espelho local; o manifesto publicado passa
por `Manifest::validate`, que exige `https`. O botão **Atualizar** da janela chama
`Api::preparar_atualizacao` e `Api::aplicar_atualizacao` (`crates/wyd-launcher/src/api/atualizacao.rs`)
com o manifesto aprovado pela forma e pela assinatura — o mesmo julgamento do selo de integridade
(`Api::manifesto` em `api/estado.rs`) —, e o progresso tipado (`Progresso`) chega à página pelo
evento `patch-progresso`. A UI não chama `TrustStore`, `verify` nem `patch::aplicar`
(`tests/contrato/interface.rs` varre todos os fontes da UI). `crates/wyd-launcher/tests/integracao/atualizacao.rs`
cobre sucesso, hash divergente, arquivo sem `url`, `http` fora de loopback, `404`, tempo limite e
corpo acima do tamanho declarado (7 testes).

### Relatório de integridade

`verify(manifest, root)` devolve `Report { checked, divergences }` e nunca escreve. Cada arquivo declarado cai em um de quatro resultados:

- **ok:** tamanho e `sha256` batem; não entra no relatório.
- **`Missing`:** o caminho não existe sob a raiz.
- **`Size`:** o tamanho medido difere do declarado; o hash não chega a ser comparado.
- **`Hash`:** tamanho igual, `sha256` diferente.

Divergência é **resultado**, não erro de execução: o launcher recusa o patch inteiro e diz qual arquivo divergiu. Falha de I/O que não seja "arquivo ausente" sobe como `io::Error`.

## 5. O que prova que este descritor está atendido

| Critério | Comando ou artefato | Estado |
|---|---|---|
| forma do manifesto aceita e recusada nos dez casos | `cargo test -p wyd-launcher --all-targets` | verde (testes de unidade) |
| patch real sem divergência contra `wyd-client/files` | alvo `patch` — sai com o `patch_1_0_0.rs` (2026-12-11) | **não roda mais** |
| download por URL (servidor local), limite de corpo e aplicação com rollback | `crates/wyd-launcher/tests/integracao/atualizacao.rs` | verde (7 testes) |
| porta de arquivo/fonte/processo e casos de uso sem I/O direto | `crates/wyd-launcher/tests/contrato/aplicacao.rs` | verde (9 testes; dublês em memória) |
| API fina da UI com dublês, erro e progresso tipados | `crates/wyd-launcher/tests/contrato/interface.rs` | verde (6 testes: assinatura válida/inválida/ausente e UTF-8 inválido, estado/configuração, jogar com observador único, atualização, erros tipados e varredura dos fontes da UI) |
| UI importa só `wyd_launcher::api` e não verifica assinatura nem aplica patch | `tests/contrato/interface.rs` + 66 testes de `wyd-launcher-ui` (13 estado + 50 comando + 3 guardas, sem inline, `U1`–`U4`/`U6` 2026-12-16 e 8 novos em 2026-12-19) | verde |
| guarda de importação provada em árvore sintética, UI só `api` e teto de 300 por nome | `crates/wyd-launcher/tests/qualidade/importacao.rs` + `crates/wyd-launcher-ui/tests/qualidade/guardas.rs` | verde (3 testes no launcher; 3 na UI, `U6`, com árvore sintética 300/301) |
| adaptadores implementam as portas e drivers ficam em `src/adaptador/` | `crates/wyd-launcher/tests/contrato/adaptadores.rs` | verde (3 testes; relógio com dublê; arquivo e fonte de diretório em diretório temporário) |
| canonização estável e igual ao vetor RFC 8785 | `crates/wyd-launcher/tests/unidade/rfc8785.rs` | verde  |
| assinatura válida, inválida e chave errada | `crates/wyd-launcher/tests/contrato/assinatura.rs` | verde  |
| ciclo completo: assinatura de teste → `TrustStore` do launcher | `crates/wyd-launcher/tests/unidade/ciclo-assinatura.rs` | verde  |
| schema publicado, validado contra a fixture e contra o manifesto medido | `docs/specs/manifest.schema.json` + `crates/wyd-launcher/tests/contrato/schema.rs` | verde  |
| release assina e publica manifesto + `.sig` | job `manifesto-assinado` em `.github/workflows/release.yml` | **executado em 2026-12-05 sem secret nem variable de teste, run [`47546618055`](https://github.com/lucascantarelli/wyd/actions/runs/47546618055) (`workflow_dispatch` no branch `ci/wyd-launcher-prova-sem-secret` com `-f chave_de_prova=true`): success, os 10 passos do job.** O par nasceu **dentro do run** (`openssl rand -hex 32`, `key_id=launcher-prova`), a pública impressa pelo `sign` entrou no ambiente antes do build, e o `WYDLauncher.exe` (13 957 632 B) embute os bytes dela. Artefato `manifesto-e-launcher` com `manifest.json` (556 B, `"key_id":"launcher-prova"`), `manifest.json.sig` (128 hex minúsculos), `WYDLauncher.exe` e `chave-de-prova.txt` (426 B). O caminho de **produção** (secret + variable) foi provado antes, no run `47534976855` |
| assinatura reprovada antes de qualquer escrita | `tests/contrato/interface.rs` | verde (assinatura inválida vira `ManifestoInvalido` em `preparar_atualizacao` e não gera plano; `aplicar_atualizacao` só recebe `PlanoAtualizacao` aprovado) |

**Como o modo de prova funciona hoje** (`V`, 2026-12-05). O input `chave_de_prova` do
`workflow_dispatch` troca os dois insumos de produção por um par **gerado no próprio job**:

1. o assinador é construído primeiro, porque é o `sign` que imprime a pública;
2. o passo `Resolver a chave que assina` roda `openssl rand -hex 32`, confere que saíram 64 hex e
   exporta `WYD_LAUNCHER_SIGNING_KEY=launcher-prova=<semente>` para o ambiente (a semente é mascarada
   nos logs). O secret `WYD_LAUNCHER_SIGNING_KEY` **não é lido** nesse ramo — marcar o input nunca
   publica chave de produção;
3. o `sign` grava o manifesto canônico e o `.sig` e imprime `public_key=launcher-prova=<hex>`; essa
   pública vai para o ambiente do job, e é o passo seguinte que constrói o `WYDLauncher.exe`, então
   o `option_env!` embute exatamente a chave que assinou;
4. a trava de `key_id` continua no passo de anexo: qualquer outra chave que chegue ali é recusada,
   mesmo com o input marcado.

Sem o input, o caminho é o de produção: secret para assinar, variable para o `verify` e para o
executável, e `::error::` nomeando o que faltar. Em nenhum dos dois modos existe chave de teste
criada à mão no repositório.

**O que o run de prova provou** (`V`, 2026-12-05, run `47546618055`):

1. **o par é gerado no job, sem insumo de teste** — `gh secret list` e `gh variable list` não têm
   chave do launcher (só os webhooks de Slack e `WYD_ENV_FILE`), então o run não podia ler secret
   nenhum: a privada existiu apenas no ambiente do job e no `chave-de-prova.txt` do artefato;
2. **o assinador grava o formato que o verificador lê** — `.sig` de 128 hex minúsculos sobre o
   manifesto canônico, com `key_id` no documento;
3. **o executável publicado confere o manifesto publicado** — o job procura no `WYDLauncher.exe` os
   bytes da chave que assinou e reprova se faltarem; no run a chave `launcher-prova` estava no
   binário, então assinante, verificador e executável falam da mesma chave;
4. **o par e o executável saem do mesmo run, no mesmo artefato** — `manifesto-e-launcher` com os
   quatro arquivos.

Revalidado a partir do artefato baixado, sem tocar em secret (2026-12-05):

```text
$ WYD_MANIFEST_PUBLIC_KEY=<pública do chave-de-prova.txt> wyd-manifest-sign verify --dir <artefato>
assinatura confere: key_id=launcher-prova, 1 chave(s) confiada(s), 556 byte(s) de manifesto
$ WYD_LAUNCHER_SIGNING_KEY=<privada do chave-de-prova.txt> wyd-manifest-sign sign --manifest manifest.json --out re
$ cmp <artefato>/manifest.json.sig re/manifest.json.sig   # idênticas (Ed25519 é determinístico)
$ cmp <artefato>/manifest.json re/manifest.json           # idênticos
$ grep -a <hex da pública> WYDLauncher.exe                # 1 ocorrência
```

O caminho inteiro é reproduzível por qualquer pessoa, sem secret, com
`bash wyd-ops/scripts/ci/revalidar-manifesto.sh --run 47546618055` (sem `--run`, ele usa o último
release bem-sucedido): o script baixa o artefato `manifesto-e-launcher`, pega a pública de
`WYD_MANIFEST_PUBLIC_KEY` — ou do `chave-de-prova.txt` do modo prova —, chama `verify` e procura a
chave dentro do `WYDLauncher.exe`, que são as mesmas duas conferências do job. Saída do run de prova
(`V`, 2026-12-05):

```text
$ bash wyd-ops/scripts/ci/revalidar-manifesto.sh --run 47546618055
baixando o artefato manifesto-e-launcher do run 47546618055
construindo o verificador (cargo build -p wyd-launcher --bin wyd-manifest-sign)
chave pública: chave-de-prova.txt do artefato
assinatura confere: key_id=launcher-prova, 1 chave(s) confiada(s), 556 byte(s) de manifesto
chave embutida em WYDLauncher.exe (13957632 bytes)
revalidação concluída sem secret (chave de chave-de-prova.txt do artefato)
```

**O run que provou a tag** (`V`, 2026-12-05, run [`47538642251`](https://github.com/lucascantarelli/wyd/actions/runs/47538642251), disparado
com `gh workflow run release.yml --ref v0.0.0-rc.1 -f chave_de_prova=true`; na época o par de prova
ainda vinha do secret, rota substituída pela geração no job no run `47546618055`): **todos os passos do job
executaram, nenhum `skipped`** — inclusive `Anexar ao release` (success) e o novo `Anexar o par
descartável à evidência` (success). O release `v0.0.0-rc.1` recebeu `manifest.json` (556 B),
`manifest.json.sig` (128 hex) e `WYDLauncher.exe` (13 957 632 B), **byte a byte iguais** aos do artefato
`manifesto-e-launcher` (4 889 079 B), que levou também `chave-de-prova.txt` (408 B) com o par
**descartável e marcado como não-produção** (`key_id=launcher-prova`). A assinatura foi revalidada a
partir dos arquivos baixados, sem tocar no secret:

```text
$ wyd-manifest-sign verify --dir <artefato>
assinatura confere: key_id=launcher-prova, 1 chave(s) confiada(s), 556 byte(s) de manifesto
$ WYD_LAUNCHER_SIGNING_KEY=<privada do arquivo> wyd-manifest-sign sign --manifest manifest.json --out re
public_key=launcher-prova=18afc0463ea96e56c9825e38e300f5f37e311369e626e57c468fe473a1141fa9
$ cmp <artefato>/manifest.json.sig re/manifest.json.sig   # idênticas (Ed25519 é determinístico)
$ grep -a 18afc046…fa9 WYDLauncher.exe                   # 1 ocorrência
```

Depois da prova, a tag e o release descartáveis foram apagados (`gh release delete --cleanup-tag`), e o
secret e a variable removidos: tags e releases voltaram a `client-7662-r1` e `v0.1.0` (Latest), e
`gh secret list`/`gh variable list` ao estado anterior. A chave usada era descartável: **nenhum manifesto
assinado foi publicado**, como §6 diz. Para provisionar a chave de produção:

```bash
gh secret set WYD_LAUNCHER_SIGNING_KEY < arquivo-com-key_id=hex   # semente de 32 bytes
gh variable set WYD_MANIFEST_PUBLIC_KEY --body "key_id=hex"       # a pública, que o exe embute
```

`LLCH-01` e `LLCH-03` seguem fechadas **como decisão** e implementadas nos dois lados — schema,
canonização, verificação, assinador e passo de release. O teste de ordem "assinatura reprovada antes
de qualquer escrita" foi coberto pela `L5` (`tests/contrato/interface.rs`): assinatura inválida vira
`ManifestoInvalido` em `preparar_atualizacao` e não gera `PlanoAtualizacao`, e `aplicar_atualizacao`
só recebe o plano já aprovado; `tests/integracao/atualizacao.rs` continua cobrindo o download.

## 6. Limites deste descritor

- Não afirma manifesto publicado, host de release nem tamanho de patch: nenhum artefato foi publicado.
- O encoding de `manifest.json.sig` foi fixado pela implementação (§3): hex minúsculo; fica sem
  decisão a política de bytes não canônicos (recusar ou normalizar).
- Não cobre o conteúdo do patch (`LCLI-02`, dono `wyd-client`), a hospedagem (`wyd-ops`) nem o instalador e o updater (`LLCH-04`).

## Referências

- Decisão: `ADR-LCH-0001` (`Q-LCH-1` = A e `Q-LCH-3` = A, 2026-11-23).
- Lacunas: `LLCH-01`, `LLCH-03` em `lacunas.md`.
- Manifesto medido: `docs/specs/patch-1.0.0.json`.
- Lista do patch: `wyd-client/registro-do-cliente.md` §5.1.
- Código: `crates/wyd-launcher/src/modelo/manifesto.rs`, `dominio/{verificacao,integridade,canonizacao,assinatura}.rs`, `porta/{fonte_http,arquivo,processo,relogio}.rs`, `aplicacao/{verificar_manifesto,aplicar_atualizacao,preparar_configuracao,abrir_jogo}.rs`, `adaptador/{http/fonte,arquivo/mod,arquivo/fonte_diretorio,processo/mod,relogio/mod,formato/wyt,formato/serverlist,formato/configuracao}`, fachadas `verify.rs`, `patch.rs`, `http.rs`, `jogo.rs`, `manifest.rs`, `canon.rs`, `signature.rs` e API fina `api/{mod,erro,estado,tela,configuracao,jogo,atualizacao}.rs`;
  testes `tests/contrato/{manifesto,assinatura,schema,config_jogo,modelo_dominio,aplicacao,adaptadores,interface,importacao,serverlist_golden}.rs`, `tests/unidade/{rfc8785,ciclo-assinatura,hash,wyt}.rs` e `tests/integracao/{patch,patch_duble,atualizacao,assinador,processo,serverlist_integracao}.rs`.
- Contrato: `X11` em `wyd-0.1.0.md` §7.3; unidade `signature` em `docs/arquitetura/componentes.md`.
