# `wyd-launcher` — lacunas e decisões pendentes (registro único)

> **Estado: registro vivo (2026-12-21).** Único lugar onde uma lacuna do `wyd-launcher` tem dono,
> impacto e estado. As quatro lacunas de abertura fecharam em 2026-11-23 pelas respostas do dono
> (`Q-LCH-1`–`Q-LCH-4` = A). `LLCH-05` nasceu em 2026-12-04 com a remoção do `wyd-ops-signer` e
> fechou em 2026-12-05 com o assinador no CI; `LLCH-06` nasceu no mesmo dia, da engenharia reversa do
> `WYDLauncher-original.exe`. Em 2026-12-18 a revisão de endurecimento limitou o corpo baixado por
> `FonteHttp` ao tamanho declarado no manifesto (§5); em 2026-12-19 a revisão de supervisão de
> processo fez o cliente não herdar os descritores padrão e recolheu o filho sem zumbi (§6). Em 2026-12-21 a guarda de adaptadores foi corrigida e a suíte foi remedida em 171 testes verdes (§7).

## 0. Como ler

Estados: **fechada** (com evidência citada) e **bloqueada** (falta decisão, execução ou evidência; a
linha nomeia o desbloqueio — dono e documento). `arquitetura` propõe; o dono do
sistema aprova.

## 1. Situação em uma linha

| Grupo | Lacunas | Bloqueadas | Fechadas |
|---|---:|---:|---:|
| Patch e manifesto | 3 | 0 | 3 |
| Servidor e conteúdo | 1 | 0 | 1 |
| Distribuição | 1 | 0 | 1 |
| Comportamento do launcher | 1 | 0 | 1 |
| **Total** | **6** | **0** | **6** |

## 2. Lacunas

| ID | Pergunta | Por que importa | Dono | Estado |
|---|---|---|---|---|
| `LLCH-01` | Qual é o formato do manifesto: campos, hash por arquivo, versão e compatibilidade? | é o contrato do patch; sem ele, launcher e `wyd-client` divergem silenciosamente | arquitetura + `wyd-client` | fechada (2026-11-23: decisão do dono, `Q-LCH-1` opção **A** — **JSON versionado e canônico**, UTF-8, campos `schema`, `channel`, `version`, `client_build`, `min_version` e `files[{path, size, sha256, url}]`, canonização RFC 8785; casa com `portal.launcher_release` (`0030`); não é migration nem código; registro em `docs/proposta-decisoes-launcher.md` §4 e §6) |
| `LLCH-02` | De onde vem a lista de canais e o estado de cada um: portal, arquivo publicado ou o próprio servidor? | lista errada manda o jogador para canal morto; o portal já publica a página de canais no planejamento | arquitetura + `wyd-server` | fechada (2026-11-23: decisão do dono, `Q-LCH-2` opção **A** — **portal/publicação com cache local**, lendo `game.server_channel` (capacidade, manutenção, papel, `status_url`) e a presença de `v_live_session`; assinatura não entra na lista; 0 migration; registro em `docs/proposta-decisoes-launcher.md` §4 e §6) |
| `LLCH-03` | O manifesto é assinado, e o launcher verifica a assinatura? | patch adulterado é execução de código arbitrário na máquina do jogador | arquitetura + segurança | fechada (2026-11-23: decisão do dono, `Q-LCH-3` opção **A** — **Ed25519 destacado** sobre os bytes canônicos do manifesto, verificado antes de aplicar; chave pública + `key_id` no launcher, chave privada só no secret do `wyd-ops`, assinatura publicada como irmã `manifest.json.sig`; 0 migration, 0 coluna; registro em `docs/proposta-decisoes-launcher.md` §4 e §6) |
| `LLCH-04` | Como o aplicativo é empacotado e distribuído (instalador, atualização do próprio launcher)? | `wyd-ops` publica release; sem formato, a release não tem artefato | `wyd-ops` | fechada (2026-11-23: decisão do dono, `Q-LCH-4` opção **A** — **instalador Tauri (NSIS) + updater Ed25519**, publicado em GitHub Releases pelo `wyd-ops`; `portal.launcher_release` alimenta o `/download`; Authenticode fica fora da verificação; 0 migration; registro em `docs/proposta-decisoes-launcher.md` §4 e §6) |
| `LLCH-05` | Onde a assinatura do manifesto é produzida depois da remoção do assinador (crate `wyd-ops-signer`, **removido em 2026-12-04**)? | sem assinatura, `release.yml` não publica manifesto (publicar sem assinar violaria `LLCH-03`); o launcher verifica, mas ninguém assina no CI | `wyd-ops` + arquitetura | fechada (2026-12-05: a assinatura é produzida no CI pelo binário `crates/wyd-launcher/src/bin/wyd-manifest-sign.rs`, do crate que verifica — reusa `canonicalize`, sem segunda implementação de RFC 8785 —, chamado pelo job `manifesto-assinado` do `.github/workflows/release.yml`, que lê `WYD_LAUNCHER_SIGNING_KEY` e confere o par contra `WYD_MANIFEST_PUBLIC_KEY`; a rotação com sobreposição está em `planejamento-0.1.0/wyd-launcher/docs/specs/manifesto-e-patch.md` §3.2) |

| `LLCH-06` | Quais comportamentos do launcher original entram na 0.1.0 além dos que a entrega de 2026-12-04 cobriu: aceite de termos, bloqueio com o cliente já aberto e atalho na área de trabalho? | os três existem no binário de 2002 e nenhum tem contrato hoje; sem decisão, a janela fica com uma parte das funções do original e ninguém sabe se a falta é dívida ou escolha | produto + arquitetura | **fechada** (2026-12-06: decisão do dono — (1) aceite de termos entra na 0.1.0, texto do termo a ser fornecido pelo dono antes da implementação; (2) bloqueio com cliente já aberto NÃO entra (múltiplas instâncias permitidas); (3) atalho na área de trabalho entra. Evidência: `planejamento-0.1.0/checklist-aceite-donos.md`) |

**Spec aceita (`V`, 2026-12-07).** A página
`planejamento-0.1.0/wyd-launcher/docs/specs/g-19-aceite-de-termos-e-atalho.md` está `aceito`; faltam o
código com teste. Em 2026-12-14 o dono decidiu o termo e o atalho: o launcher reusa o texto e a versão
que o portal publica, com a versão aceita gravada localmente, e o atalho usa o nome do produto.

## 3. O que não é lacuna deste sistema

- Conteúdo do patch: dono é `wyd-client`.
- Hospedagem e imagem: dono é `wyd-ops`.

## 4. Decisões de aceite do plano (2026-12-14)

Respostas às perguntas de aceite. Nenhuma marca aceite: o plano continua `aceito com ressalva`. Os
planos do launcher e da UI registram as mesmas respostas no bloco **Início do planejamento
(2026-12-14)**.

| Pergunta | Resposta | Efeito |
|---|---|---|
| `Q1` leitura | **A** — por sistema | o aceite espera a leitura do plano do launcher |
| `Q2` camadas | **A** — confirmar | camadas e ausência de dependência valem |
| `Q3` fases | **A** — confirmar | `L0`–`L6` e o critério de saída valem |
| `Q4` matriz | **B** — matriz reduzida | a prova cita a revisão §2 por sistema |
| `Q8` D4, UI | **A** — entrada sem WebView | a UI do launcher ganha entrada com piso de 70% na fase `U0` |
| `Q9` ramo | **A** — piso pelo `lcov.info` | a meta de 85% de ramo passa a ter passo |
| `Q11` teto | **A** — 300, alvo 150, guarda | os arquivos de `src/` acima do teto viraram dívida em `L2`–`L6` e foram divididos na `L6` (`modelo/configuracao/` 696, `dominio/verificacao/` 421 e `dominio/assinatura/` 324 em 14 módulos, todos ≤300; maior `dominio/canonizacao.rs`, 262); a API foi dividida em arquivos de até 240 linhas (`api/estado.rs`); a guarda em `tests/qualidade/importacao.rs` reprova pelo nome |
| `Q13` GAP | **A** — seção e item | citação mantém seção, número e data |
| `Q14` registro | **A** — `lacunas.md` + §3.2 | esta tabela é o registro da decisão |
| `Q16` UI | **A** — UI segue no launcher | a UI não vira sistema próprio |
| `Q17` verificação | **A** — aceite documental | a verificação roda na fase `L0` e no primeiro PR |
| `Q18` alvo | **A** — meta de leitura | o alvo de 150 está no §3.1 dos dois planos do launcher |
| `Q19` guarda | **A** — teste na fase de guarda | a guarda por nome de módulo está em `L6` (executada em `tests/qualidade/importacao.rs`) e em `U6` para a UI, executada em `crates/wyd-launcher-ui/tests/qualidade/guardas.rs` (`ui_so_importa_api_do_launcher_e_a_borda_tauri_fica_no_adaptador`, `nenhum_modulo_de_src_passa_de_300_linhas` e `apenas_a_borda_de_adaptador_registra_comandos_tauri`), com árvore sintética 300/301 reprovando pelo nome; 58 testes UI verdes no Linux em 2026-12-16 |

**Fila da UI em 2026-12-16:** `U6` fechou a guarda/documentação final (58 testes UI, 3 arquivos de teste, 1556 linhas; `src/` com 13 `.rs` e 873 linhas). `U5` (smoke Windows/WebView) foi pulado por bloqueio de Windows/MSVC/WebView2; a limitação de CI Linux sem WebView está registrada no plano de testes e no plano da UI §6. **Fila em 2026-12-17 (`V`):** não há item desbloqueado no launcher; `U5` e `LLCH-04` dependem de Windows/MSVC/WebView2/NSIS e do fluxo de release do `wyd-ops`; `Q-LC-1`/`Q-LC-2` esperam captura datada do cliente 7662; `Q-LC-4`/`RF-LCH-005` depende do aceite de `E1`–`E9`, do fluxo §5 de consulta/cache (ausente) e de rota pública de canais no portal; `G-19` depende do texto/versão do termo no portal e de atalho Windows. A `N3`, a `N4` e a `N5` do `wyd-net` foram fechadas em 2026-12-17 (perfil medido de `LNET-01` no listener CPSock, recusa tipada, adaptador Tokio consumido pelo CPSock e guarda de importação/300 linhas em `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs`; 68 testes verdes, cobertura 89,03% linhas/89,77% regiões e verificação na §4.6.3/§4.6.4); o plano `N0`–`N5` está concluído e não há próximo item executável desbloqueado na fila. Em 2026-12-18 o endurecimento do download não mudou lacuna nem bloqueio; a suíte do launcher passou a 159 testes verdes (§5) e a 161 após a revisão de supervisão de processo em 2026-12-19 (§6); em 2026-12-19 a UI passou a 66 testes verdes com 8 novos em `tests/comando.rs` (50 no arquivo; 3 arquivos de teste com 1832 linhas). **Atualização 2026-12-29 (`V`):** o fluxo §5 de consulta ao portal existe em `crates/wyd-launcher/src/aplicacao/sincronizar_canais.rs` e grava somente `serverlist.bin` e `sn.bin`, sem `serverlist.cache.json` nem TTL; `Q-LC-4` foi atualizada em `docs/specs/lista-de-canais.md` §6; `E1`–`E9` e `Q-LC-1`/`Q-LC-2` seguem pendentes de aceite/captura.

## 5. Revisão de endurecimento — download do patch (2026-12-18)

**Problema (`V`, antes da correção):** `FonteHttp::ler` lia o corpo HTTP em blocos até o EOF sem
limite de tamanho; o tempo limite de 30 s cobria a duração, mas um servidor fora do contrato podia
entregar um corpo muito maior que o declarado no manifesto e consumir memória do launcher antes de
`aplicar_atualizacao` recusar o tamanho.

**Decisão (`V`, 2026-12-18):** a leitura para no `size` declarado no manifesto (`Read::take(size + 1)`):
um byte a mais vira erro de I/O `InvalidData` da fonte (`PatchError::Fonte`), sem acumular o restante
do corpo; o arquivo exatamente do tamanho declarado continua aceito e a conferência de
`size`/`sha256` em `aplicacao/aplicar_atualizacao.rs` permanece a fronteira final. Os testes
`corpo_acima_do_tamanho_declarado_e_recusado_como_erro_da_fonte` e o timeout sem `sleep` cobrem o
caso e a regressão. Naquele marco a suíte ficou com 159 testes verdes (67 lib, 11 unidade, 52 contrato, 29
integração) e 58 da UI.

**Limite:** o tamanho declarado no manifesto confiável continua sendo o teto por arquivo; não há
limite de política novo para arquivos legítimos de patch. Captura A1, `Q-LC-1/2/4`, `G-19`, `U5` e
`LLCH-04` não mudam.

## 6. Revisão de supervisão de processo (2026-12-19)

**Problema (`V`, antes da correção):** `ProcessoLocal::iniciar` chamava `Command::spawn` e devolvia
só o PID, descartando o `Child`. No Unix, o filho encerrado ficava zumbi até o launcher sair; além
disso, o cliente herdava `stdin`/`stdout`/`stderr` do launcher, então um launcher executado com a
saída capturada em pipe (automação/CI) mantinha o pipe aberto enquanto o cliente rodasse,
bloqueando quem esperasse o fim do launcher.

**Decisão (`V`, 2026-12-19):** `ProcessoLocal` abre o cliente com `Stdio::null` nos três descritores e
mantém o `Child` em `Arc<Mutex<Option<Child>>>`; uma thread de fundo com nome `wyd-cliente-<pid>` faz
`wait` e recolhe o filho, sem bloquear a janela. Se a thread não puder ser criada, o adaptador faz
`kill` e `wait` do filho antes de devolver o erro. O cliente continua independente do launcher (não
é encerrado quando a janela fecha; `LLCH-06` mantém múltiplas instâncias permitidas).

**Provas:** dois testes novos em `tests/integracao/processo.rs` (Linux, `/proc`) demonstraram falhar
antes: `processo_filho_encerrado_e_recolhido_sem_zumbi` observou o filho no estado `Z` e
`processo_filho_nao_herda_entrada_saida_do_launcher` observou o fd herdado (`pipe:[...]`) em vez de
`/dev/null`; ambos passam depois. Contagens no estado atual: 161 testes verdes no launcher (67 lib, 11
unidade, 52 contrato, 31 integração) e 66 da UI (13 estado + 50 comando + 3 guardas, somando os 8
testes novos de 2026-12-19); 68 `.rs` em `src/` (4959 linhas; maior
`dominio/canonizacao.rs`, 262), 23 `.rs` de teste (3757 linhas), 0 `#[ignore]`.

**Limite:** o launcher não supervisiona o tempo de vida do jogo (não há timeout/kill do cliente em
execução: a janela retorna após o spawn e o jogo segue independente); os testes de `/proc` são
Linux e ficam fora do build Windows. `cargo fmt -p wyd-launcher -- --check`, `cargo clippy -p
wyd-launcher --all-targets -- -D warnings`, `cargo test -p wyd-launcher --all-targets` (161 testes) e
`git diff --check` verdes; naquela passada a UI (`wyd-launcher-ui`) não foi recompilada porque a
compilação das dependências GTK/Tauri excedeu o tempo da sessão, e o código alterado era só do
launcher; em 2026-12-19 a UI foi compilada e testada no Linux com 66 testes verdes; sem gate, CI,
scripts em `wyd-ops`, commit ou push.

## 7. Revisão da guarda de adaptadores e contagem (2026-12-21)

**Decisão (`V`, 2026-12-21):** a guarda `adaptadores_nao_decidem_confianca_nem_leem_ambiente` foi
mantida sem alteração; a classificação de variante/hash da build 7662 saiu do adaptador para
`dominio/build_wyd.rs`, e o caminho do executável do launcher entrou por composição em
`ProcessoLocal::com_executavel` (`api`/`jogo`). O adaptador de processo não usa `sha256_hex` nem
`std::env`. `adaptador/processo/` ficou dividido em `mod.rs` (228 linhas), `apoio.rs` (216) e
`testes.rs` (183), todos ≤300.

**Contagens no estado atual (`V`, 2026-12-21):** 171 testes verdes no launcher (77 lib/`src/`, 11
unidade, 52 contrato, 31 integração; 0 `#[ignore]`) e 66 da UI; 71 `.rs` em `src/` (5636 linhas;
maior `dominio/canonizacao.rs`, 262), 23 `.rs` de teste (3760 linhas), `api/` com 7 arquivos e 771
linhas. `cargo fmt -p wyd-launcher -- --check`, `git diff --check` e `cargo test -p wyd-launcher`
verdes.
