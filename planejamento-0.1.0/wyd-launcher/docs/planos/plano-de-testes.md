> Pergunta: "como o `wyd-launcher` prova manifesto, assinatura e patch sem inventar byte?"
> Público: QA e desenvolvedor do `wyd-launcher`
> Dono: equipe do wyd-launcher
> Base: `AGENTS.md` §8; `wyd-launcher-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-21

**Estado:** vigente (2026-12-21) — `L1`, `L2`, `L3`, `L4`, `L5` e `L6` executados e `U1`/`U2`/`U3`/`U4`/`U6` da UI executadas em 2026-12-16 (171 testes verdes no launcher em 2026-12-21, 77 em `src/`; 66 na UI no Linux; em 2026-12-19 a supervisão de processo do `ProcessoLocal` ganhou `Stdio::null` e recolhimento do filho, `lacunas.md` §6; `tests/qualidade/guardas.rs` fechou importação/borda/teto); a suíte está implementada, sem `#[ignore]`; a cobertura foi remedida localmente em 2026-12-19 (`V`): 92,19% de linha no launcher (2574 linhas, 201 perdidas; 93,70% funções; 92,65% regiões; última medição do CI em 2026-12-03: 89,70% de linha, 981 linhas, 101 perdidas) e 93,96% de linha na UI no recorte sem WebView (estado, comandos e erro; 280/298 linhas; 94,59% funções; 90,88% regiões; `src/` inteiro 75,47%, 320/424 linhas); `U5` (smoke Windows/WebView) está bloqueado por Windows e foi pulado; não há item não bloqueado no launcher; a `N3`, a `N4` e a `N5` do `wyd-net` foram fechadas em 2026-12-17 (perfil medido de `LNET-01` no listener CPSock, recusa tipada, adaptador Tokio consumido pelo CPSock e guarda de importação/300 linhas em `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs`; 68 testes verdes, cobertura 89,03% linhas/89,77% regiões e verificação na §4.6.3/§4.6.4 de `medicoes-lnet-01-lbot-03.md`); o plano `N0`–`N5` está concluído e não há próximo item executável desbloqueado na fila, e `Q-LC-1/2`/`E1`–`E9` seguem bloqueados por captura e aceite de byte, e `G-19` por texto do portal/Windows (`Q-LC-4` atualizada em 2026-12-29: sync sem sidecar).

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `tests/unidade.rs` | canonização RFC 8785, ciclo de assinatura em memória, vetor SHA-256 e decodificação `.wyt` | funções puras |
| Guarda (UI) | `tests/qualidade/guardas.rs` | fronteira de importação da UI (`wyd_launcher::api`; Tauri só em `adaptador/tauri.rs` e borda importada por `main.rs`), borda única de `#[tauri::command]` e teto de 300 linhas reprovando pelo nome (árvore sintética 300/301) | fontes versionadas e árvore sintética |
| Contrato | `tests/contrato.rs` | manifesto, assinatura, `Config.bin`, `serverlist.bin` dourado (encoder/decoder), schema publicado, guarda de pureza `modelo`/`domínio`/`aplicação` (sem `adaptador`/`api`), guarda de importação entre camadas e teto de 300 linhas reprovando por nome, casos de uso com dublês de porta, adaptadores implementando as portas e fronteira da API fina da UI com dublês, erro/progresso tipados e varredura dos fontes da UI | JSON, `.sig`, `.bin`, schema e fontes versionadas |
| Integração | `tests/integracao.rs` | patch em disco e com dublê de `Fonte`, download por HTTP local (inclui corpo acima do `size` declarado e timeout), assinador como processo, roundtrip do `serverlist` e processo do cliente (`ProcessoLocal`, Linux: recolhimento sem zumbi e descritores padrão em `/dev/null`, `lacunas.md` §6) | arquivos temporários, socket local, processo |
| Sistema | (n/a) | — | — |
| E2E | (n/a) | app nativo | — |
| Propriedade | (planejado) | fuzz de manifesto | corpus gerado |

**Medido em 2026-12-20 (`cargo test -p wyd-launcher -- --list`):** **3 alvos**, descobertos pelo Cargo
em `tests/<alvo>.rs` e sem `[[test]]` no manifesto; o assunto de cada um entra por `#[path] mod`.

| Alvo | Assuntos | Testes |
|---|---|---:|
| `unidade` | `rfc8785`, `ciclo-assinatura`, `hash`, `wyt` | 11 |
| `contrato` | `schema`, `serverlist_golden`, `assinatura`, `manifesto`, `config_jogo`, `modelo_dominio`, `aplicacao`, `adaptadores`, `interface`, `importacao` | 52 |
| `integracao` | `atualizacao`, `assinador`, `patch`, `patch_duble`, `processo`, `serverlist_integracao` | 31 |

Os testes dos alvos mais os 77 de `src/` dão **171 testes** e **0** `#[ignore]` no launcher.

**Medido em 2026-12-20 (`V`):** `cargo test -p wyd-launcher` passou 77/77 na lib, 11/11 em
`unidade`, 31/31 em `integracao` e 51/52 em `contrato`; a única falha é a guarda pré-existente
`adaptadores::adaptadores_nao_decidem_confianca_nem_leem_ambiente` (`sha256_hex` no adaptador,
já presente no HEAD antes da divisão), e `importacao::nenhum_arquivo_de_src_passa_de_300_linhas`
passou. A divisão de `src/adaptador/processo/` ficou em `mod.rs` (215 linhas), `apoio.rs` (259) e
`testes.rs` (175), todos ≤300.

**Testes do auxiliar (`V`, 2026-12-20):** em `src/adaptador/processo/testes.rs`,
`auxiliar_sem_stdout_falha` e `auxiliar_encerrado_antes_de_iniciar_cliente_falha` exercitam os
ramos de erro de `iniciar_pelo_auxiliar` via `ler_pid_do_auxiliar`: auxiliar sem `stdout` e
auxiliar que encerra antes de devolver o PID. O recorte focado
`cargo test -p wyd-launcher --lib adaptador::processo` passou 10/10.

**Medido em 2026-12-21 (`V`):** `cargo test -p wyd-launcher` passou 171/171 (77/77 lib, 11/11 unidade, 52/52 contrato, 31/31 integração), incluindo a guarda `adaptadores::adaptadores_nao_decidem_confianca_nem_leem_ambiente`; `cargo fmt -p wyd-launcher -- --check` e `git diff --check` verdes. A divisão atual de `src/adaptador/processo/` é `mod.rs` (228 linhas), `apoio.rs` (216) e `testes.rs` (183), todos ≤300; a classificação de build/hash está em `src/dominio/build_wyd.rs` (68 linhas), e `src/` tem 71 `.rs` com 5636 linhas.

Em 2026-12-19 a revisão de supervisão de processo (`lacunas.md` §6) acrescentou dois testes Linux em
`tests/integracao/processo.rs`: `processo_filho_encerrado_e_recolhido_sem_zumbi` e
`processo_filho_nao_herda_entrada_saida_do_launcher` observam `/proc/<pid>/stat` e os descritores do
filho; os dois falhavam antes da correção do `ProcessoLocal` (estado `Z` e fd herdado em pipe).

**UI (`wyd-launcher-ui`, `U1`–`U4` e `U6`, 2026-12-16; 8 novos em 2026-12-19):** **3 alvos** descobertos automaticamente e
**66 testes** verdes no Linux com `cargo test -p wyd-launcher-ui`: 13 em `tests/estado.rs`, 50
em `tests/comando.rs` e 3 em `tests/qualidade/guardas.rs`, sem testes inline em `src/`. Os 8 testes novos de 2026-12-19 cobrem `adaptador/caminho.rs`, `comandos/atualizar.rs` e `comandos/abrir_jogo.rs` com processo falso e dublês em memória, sem rede nem socket. `tests/estado.rs` prova as transições de
`EstadoDaTela` (`Carregando`/`Pronta`, `concluir`, `recarregar`, `trocar_pasta`), cada transição
válida e recusada, as mensagens de `TransicaoInvalida`, o estado padrão/config salva/fallback,
integridade, serialização dos DTOs e um fluxo real que recarrega após salvar e troca pasta.
`tests/comando.rs` reúne os 21 casos que estavam inline em `main.rs` (Salvar posição/ida-volta,
Jogar, página estática, argumentos, DTOs de modos/estado, integridade e manifesto/Atualizar), os 9
casos de parsing, erro e Salvar da `U1`/`U2` e os novos casos da `U3`: `estado_em` recarrega
config real, `escolher_pasta_em` troca/cancela/recusa durante carga, `salvar_da_tela` e
`jogar_da_tela` usam o estado, `resultado_check` resume o `--check` e os módulos de `src/comandos/`
não usam IO direto nem Tauri. A `U4` acrescentou 4 testes de página que leem `web/index.html`,
`web/estilo.css` e `web/tela.js`: HTML liga CSS/JS externos sem estilo, script ou evento inline;
ids usados pelo JS existem no HTML e os controles têm rótulo `for`; foco visível, link para pular,
regiões de status, `aria-live`/`aria-busy`/`aria-valuetext` e `prefers-reduced-motion` estão presentes;
os cinco comandos IPC são chamados e não há credencial nos três arquivos. A página tem 478 linhas
(111 HTML + 136 CSS + 231 JS) e foi revisada visualmente em Chromium local (servidor estático) com
árvore de acessibilidade, sem substituir o smoke Windows (`U5`). A guarda de importação do núcleo (`tests/qualidade/importacao.rs`)
distingue o crate irmão `wyd_launcher_ui` de `wyd_launcher::*` fora de `api` e continua provando a
fronteira em árvore sintética; a guarda de interface (`tests/contrato/interface.rs`) varre todos os
fontes da UI. `main.rs` ficou com 65 linhas e nenhum arquivo de `src/` passa de 300. A `U6` acrescentou
`tests/qualidade/guardas.rs` (3 testes) provando em árvore sintética que a fronteira de importação e a borda
Tauri reprovam pelo nome do módulo e que `nenhum_modulo_de_src_passa_de_300_linhas` reprova
`src/comandos/grande.rs (301 linhas)` enquanto aceita 300; a guarda de `#[tauri::command]` confirma
que só `src/adaptador/tauri.rs` registra os cinco comandos. WebView/Windows segue para o smoke da
`U5`, bloqueado por Windows/MSVC/WebView2 e pulado nesta fila; a cobertura de 70% da UI foi remedida localmente em 2026-12-19 (`V`) em 93,96% de linha no recorte sem
WebView (estado, comandos e erro; 280/298), acima da meta de 70% (`src/` inteiro em 75,47%, 320/424); não há item não bloqueado no launcher; os itens abertos seguem com os bloqueios de 2026-12-17 (`Q-LC-1/2/4`, `G-19`, `U5`, `LLCH-04`). A `L1` acrescentou
os vetores e recusas de `Config.bin` (`contrato/config_jogo.rs`), o vetor SHA-256
(`unidade/hash.rs`), o encoder do `serverlist` igual ao golden, recusas de grupo/canal/slot/nome e
o patch com dublê da porta `Fonte` (`integracao/patch_duble.rs`, sem socket). A `L2` acrescentou
`contrato/modelo_dominio.rs` (3): varre `src/modelo` e `src/dominio` contra `std::fs`, `std::net`,
`std::process`, `std::env`, `reqwest` e chamadas de arquivo/processo, e prova verificação,
integridade e canais com bytes/grade em memória. A `L3` acrescentou `contrato/aplicacao.rs` (9):
varre `modelo`, `dominio` e `aplicacao` contra as mesmas chamadas proibidas e prova verificação,
patch (sucesso, recusa e rollback), configuração e abertura com dublês em memória das portas
`Arquivo`, `Fonte` e `Processo`. A `L4` acrescentou `contrato/adaptadores.rs` (3): confere que os adaptadores concretos implementam as portas, que os drivers ficam em `src/adaptador/` e que não leem confiança nem ambiente; o relógio é substituído por dublê, e `ArquivoLocal` e `FonteDeDiretorio` são exercitados em diretório temporário. A `L5` acrescentou `contrato/interface.rs` (6): prova a API fina com `ArquivoMemoria`, `ProcessoFalso` e `FabricaFonte`/`Fonte` falsas — assinatura válida/inválida pelo fixture, assinatura ausente e UTF-8 inválido, estado e configuração pelas portas, abertura na ordem integridade → plano → configuração → processo com erros tipados (plano, divergência, elevação 740 e abertura), observador da integridade chamado uma única vez, atualização com `Progresso` tipado, `PlanoAtualizacao::assinatura_ausente` e recusa de patch —, e varre `crates/wyd-launcher-ui/src/main.rs` proibindo `TrustStore`, `verify`, `patch::aplicar`, `FonteHttp` e módulos antigos; a fronteira de importação de toda a UI fica em `importacao.rs`. As guardas de pureza ficam em `tests/qualidade/apoio.rs` e proíbem `adaptador`/`api`, relógio, macros de ambiente e, em `modelo`/`domínio`, também `porta`/`aplicacao`. A `L6` acrescentou `tests/qualidade/importacao.rs` (3): prova em árvore sintética que a guarda de pureza/importação reprova pelo nome o arquivo que importa `adaptador`/`api` (a varredura atual das camadas fica em `tests/qualidade/apoio.rs`), varre todos os `.rs` de `crates/wyd-launcher-ui/src` garantindo que só `wyd_launcher::api` é importado (com prova sintética) e reprova nomeando qualquer arquivo de `crates/wyd-launcher/src` acima de 300 linhas (com prova sintética do teto); os três arquivos acima do teto (`modelo/configuracao.rs` 679, `dominio/verificacao.rs` 391 e `dominio/assinatura.rs` 304) foram divididos em 14 módulos, todos ≤300 (maior `dominio/canonizacao.rs`, 262), preservando os 67 testes de `src/` e as fachadas. Antes eram 12
arquivos soltos, 14 binários e testes: o `patch_1_0_0.rs` saiu em 2026-12-11, com a decisão do
§5.4 de `ajustes-devops.md`, e levou os seus testes. Nenhum comportamento planejado ficou sem
alvo; a pasta `tests/propriedade/` continua só planejada, e o domínio `antiskip` da verificação reprova
`#[ignore]`.

`tests/fixtures/serverlist/golden-7662.bin` (7040 B) é a **fixture dourada** do `serverlist.bin`: gerada pelo gerador de referência do legado (`serverlist.mjs`, fora desta árvore) a partir de `tests/fixtures/serverlist/servers.txt`, com endereços de teste próprios e nenhum conteúdo do cliente, e verificada por `tests/contrato/serverlist_golden.rs` no CI. Ela dá um oráculo independente do encoder Rust sem versionar a árvore ignorada `wyd-client/files/`, que a `LCLI-05` mantém fora da distribuição; o gerador não está versionado nesta árvore, então a fixture versionada é a regressão.

A paridade com os arquivos reais do cliente 7662 — inclusive os `.wyt` de `wyd-client/files/client/`, arte do cliente em megabytes — é a ferramenta `cargo run --example paridade_cliente`, não um teste `#[ignore]`: ela falha nomeando o caminho quando o cliente está ausente. Copiar arquivos do cliente para `tests/` não é opção: a `LCLI-05` congela a distribuição e só dados e peças próprias entram no repositório. O domínio `antiskip` da verificação reprova `#[ignore]` em qualquer crate.

## O que cada teste precisa provar

1. **Manifesto:** JSON canônico; hash por arquivo; divergência reprova.
2. **Assinatura:** Ed25519 verificada antes de aplicar; chave errada reprova.
3. **Patch:** arquivo divergente não inicia; patch aplicado só com assinatura válida; corpo acima do `size` declarado é erro de fonte sem acumular o restante (`tests/integracao/atualizacao.rs`).
4. **Integridade:** arquivo ok/divergente/ausente classificado.
5. **Canais:** canal inválido recusado, lista vazia com estado vazio e sync do portal gravando somente `serverlist.bin`/`sn.bin` (sem `serverlist.cache.json`, `Q-LC-4` 2026-12-29) têm cobertura em `crates/wyd-launcher/tests/integracao/canais.rs` (`V`, 2026-12-29); canal fora do ar oculto (`E5`) segue pendente de aceite/captura.
6. **Sem segredo no binário:** varredura de binário.
7. **Updater:** update disponível/indisponível.
8. **Fronteira da UI:** a UI importa só `wyd_launcher::api` do launcher, recebe erro e progresso tipados e não verifica assinatura nem aplica patch; `tests/estado.rs` e `tests/comando.rs` exercitam `EstadoDaTela`, transições válidas/recusadas, parsing, erro, logs e os cinco corpos de comando sem WebView, `tests/qualidade/guardas.rs` prova a importação e a borda Tauri em árvore sintética, e a guarda de importação aceita o crate irmão `wyd_launcher_ui`.
9. **Camadas e teto:** `modelo`, `dominio` e `aplicacao` não importam `adaptador` nem `api`; nenhum arquivo de `src/` do launcher nem da UI passa de 300 linhas e as guardas reprovam pelo nome do módulo (`tests/qualidade/guardas.rs` na UI).
10. **Processo do cliente:** o filho encerrado é recolhido sem ficar zumbi e não herda `stdin`/`stdout`/`stderr` do launcher (`tests/integracao/processo.rs`, Linux; `lacunas.md` §6); os ramos de erro de `iniciar_pelo_auxiliar` (auxiliar sem `stdout` e encerramento antes de devolver o PID) têm testes em `src/adaptador/processo/testes.rs`.

## Isolamento

- Testes Rust com `cargo test`; arquivos temporários por teste.
- Fixtures por arquivo JSON versionado.
- Proibido `sleep` como sincronização.
- Cobertura mínima de 85% por capacidade.

## Fixtures byte-exatas

As fixtures vivem em `crates/wyd-launcher/tests/fixtures/` e são **byte-exatas**: o teste compara
bytes, não texto. `assinatura/manifest.json.sig` é a assinatura Ed25519 em hexadecimal sobre a forma
canônica RFC 8785 de `assinatura/manifest.json`, `chave-publica.hex` e `chave-errada.hex` são chaves
em hexadecimal, e `dados/tabela.bin` é a tabela cujo hash e tamanho o manifesto declara. Um `\n` a
mais no fim de qualquer uma delas muda o valor lido e reprova o teste sem que nenhuma linha de código
mude.

`dados/tabela.bin` não tem byte NUL, então o git não a reconhece como binária e `text=auto` a
trataria como texto. Por isso a exclusão é explícita, em dois lugares, e as duas precisam continuar
existindo:

- `.gitattributes`: `crates/wyd-launcher/tests/fixtures/** -text` impede a conversão de fim de linha
  no checkout.
- `.pre-commit-config.yaml`: `trailing-whitespace` e `end-of-file-fixer` excluem o mesmo caminho.

Não remova a exclusão nem “formate” a fixture: o valor esperado vem dos bytes. Fixture nova nasce da
geração com a chave de teste e é conferida pelo hash, não de edição manual.

## Comandos

```bash
cargo test --manifest-path crates/wyd-launcher/Cargo.toml --locked --all-targets
# Mesmo comando do job `coverage` do CI, que falha abaixo de 85% de linha.
cargo llvm-cov --manifest-path crates/wyd-launcher/Cargo.toml --fail-under-lines 85
```

## CI, cobertura e monitoramento

- **CI:** o job `clippy+unit` de `.github/workflows/ci.yml` roda `cargo fmt --manifest-path crates/wyd-launcher/Cargo.toml -- --check`, `cargo clippy --manifest-path crates/wyd-launcher/Cargo.toml --all-targets -- -D warnings` e `cargo test --manifest-path crates/wyd-launcher/Cargo.toml --locked --all-targets` em `ubuntu-latest`; `cargo deny` cobre o crate no job `audit e deny` do mesmo workflow. O núcleo é Rust puro (sem Tauri nem `cfg(windows)`), então fmt, clippy e teste rodam em Linux; só o empacotamento NSIS do instalador, quando existir, exige Windows.
- **Cobertura:** `cargo llvm-cov --fail-under-lines 85` é o piso, aplicado pelo job `cobertura` do `ci.yml` em `ubuntu-latest` desde 2026-11-27; a última medição do CI foi 89,70% de linha em 2026-12-03 (981 linhas, 101 não cobertas) e a remedição local de 2026-12-19 (`V`, mesmo recorte, sem `src/bin/`) deu 92,19% de linha (2574 linhas, 201 perdidas), 93,70% de funções (254, 16 perdidas) e 92,65% de regiões (2109, 155 perdidas), acima do piso de 85% em 7,19 pontos. A cobertura de linha não substitui os comportamentos listados acima e `#[ignore]` exige issue dona e prazo. `wyd-db` passou a ter piso bloqueante no job `coverage-db` desde 2026-12-07 (`D-02 = B` executada).
- **Limitação de CI da UI (`U6`, 2026-12-16):** o CI Linux não compila a janela Tauri/WebView2 com MSVC; `cargo test -p wyd-launcher-ui` e `cargo check -p wyd-launcher-ui` rodaram no Linux, mas não provam janela, diálogo, WebView nem empacotamento Windows. O smoke Windows/WebView (`U5`) foi pulado por bloqueio de Windows/MSVC/WebView2 e precisa de registro em máquina Windows antes da release.
- **Monitoramento:** Resultado da verificação de manifesto, hash divergente, falha de assinatura e update aplicado. Log local sem token nem conteúdo do jogador; não há telemetria remota por desenho.
- **Critério verificável:** o comando de teste e a verificação de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de manifesto, assinatura, patch e integridade verdes; `LLCH-01`–`LLCH-03` implementados; `LLCH-04` (instalador/updater) pendente; nenhuma lacuna de prova aberta.
