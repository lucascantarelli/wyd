> Pergunta: "quais requisitos o `wyd-launcher` precisa cumprir na `0.1.0` e como saber que cada um está atendido?"
> Público: Desenvolvedor novo, produto e QA
> Dono: produto
> Base: `wyd-launcher-0.1.0.md` §1, §3, §6; `wyd-portal/docs/specs/requisitos.md` (molde, não conteúdo)
> Revisado em: 2026-12-21

**Estado:** vigente (2026-12-21; decisão de 2026-11-25); `RF-LCH-009` e `RF-LCH-010` acrescentados em 2026-12-04 e `RF-LCH-009` auditado campo a campo no binário em 2026-12-05. `LLCH-01`–`LLCH-04` fechadas; núcleo e janela implementados e cobertos pela L1/L2/L3/L4/L5/L6 e pelas U1–U4/U6 da UI (171 testes verdes no launcher, 77 em `src/`, + 66 na UI; `adaptador/processo/{mod,apoio,testes}.rs`; `dominio/build_wyd.rs`; em 2026-12-21 a guarda de adaptadores foi corrigida; em 2026-12-18 a fonte HTTP limita o corpo ao `size` declarado no manifesto; em 2026-12-19 a supervisão de processo passou a recolher o filho e desanexar os descritores padrão, `lacunas.md` §6; `modelo/`, `dominio/`, `aplicacao/`, portas, adaptadores e API fina em camadas; `EstadoDaTela` explícito e transições cobertas em `tests/estado.rs`; `tests/comando.rs` cobre parsing, recusa, códigos/registros de erro, página em HTML/CSS/JS separados com acessibilidade e os cinco corpos de comando sem WebView; `main.rs` com 65 linhas, página em `web/` com 3 arquivos e 478 linhas, e guarda de importação/teto em `tests/qualidade/importacao.rs`), instalador/updater e smoke Windows (`U5`) pendentes.

Requisito sem critério de aceitação é intenção. Numeração `RF-LCH-nnn` (funcional) e `RNF-LCH-nnn` (não funcional).

## Requisitos funcionais

### RF-LCH-001 — Ler e validar manifesto
- **Entrada:** URL do manifesto.
- **Saída:** manifesto validado.
- **Aceitação:** JSON canônico; hash por arquivo; divergência reprova.
- **Contrato:** `LLCH-01`, L1.

### RF-LCH-002 — Verificar assinatura Ed25519
- **Entrada:** manifesto + assinatura.
- **Saída:** válido/inválido.
- **Aceitação:** verificação antes de aplicar; chave errada reprova.
- **Contrato:** `LLCH-03`, L5.

### RF-LCH-003 — Aplicar patch
- **Entrada:** manifesto confiável (forma e assinatura) e `url` por arquivo.
- **Saída:** arquivos atualizados.
- **Aceitação:** hash conferido; falha de hash aborta antes de qualquer escrita; falha de escrita no meio desfaz o que já foi aplicado; corpo acima do `size` declarado é erro da fonte sem acumular o restante (`V`, 2026-12-18).
- **Contrato:** `LLCH-01`, L4.
- **Código:** `crates/wyd-launcher/src/aplicacao/aplicar_atualizacao.rs` sobre as portas `Fonte` e `Arquivo`, com adaptadores em `adaptador/http/fonte.rs` (limite pelo `size` declarado, `V`, 2026-12-18) e `adaptador/arquivo/mod.rs`; fachada `patch.rs`.

### RF-LCH-004 — Conferir integridade local
- **Entrada:** arquivos locais.
- **Saída:** lista de divergências.
- **Aceitação:** arquivo divergente não inicia.
- **Contrato:** L4.
- **Código:** `crates/wyd-launcher/src/aplicacao/verificar_manifesto.rs` sobre a porta `Arquivo`; fachada `verify.rs` (`V`, 2026-12-15).

### RF-LCH-005 — Obter lista de canais
- **Entrada:** portal/publicação.
- **Saída:** lista de canais.
- **Aceitação:** canal fora do ar oculto; cache local.
- **Contrato:** `LLCH-02`, L2.

### RF-LCH-006 — Buscar notícias
- **Entrada:** portal.
- **Saída:** notícias.
- **Aceitação:** nenhum conteúdo embutido no binário.
- **Contrato:** L3.

### RF-LCH-007 — Atualizar o próprio launcher
- **Entrada:** GitHub Releases.
- **Saída:** update aplicado.
- **Aceitação:** NSIS + updater Ed25519.
- **Contrato:** `LLCH-04`, L6.

### RF-LCH-008 — Iniciar o cliente
- **Entrada:** integridade ok e o formulário da janela.
- **Saída:** cliente iniciado, com a configuração daquele formulário no `Config.bin`.
- **Aceitação:** só após integridade ok; grava a configuração da janela antes de abrir (o cliente
  lê o `Config.bin` no boot, então Jogar sem salvar não pode perder o que está na tela); pasta sem
  o executável, nome fora da pasta ou binário não executável é erro legível, sem abrir processo e
  sem deixar `Config.bin` na pasta errada. Passar o canal como argumento segue `P`: a janela abre
  o cliente sem argumentos (`jogo::iniciar(dir, exe, &[])`) e o formato que o `WYD.exe` esperaria
  não foi medido. O processo iniciado é independente do launcher (continua após a janela fechar),
  não herda `stdin`/`stdout`/`stderr` e é recolhido ao terminar sem zumbi (`V`, 2026-12-19;
  `lacunas.md` §6).
- **Contrato:** L4/L5; ordem integridade → plano → configuração → processo em `api/jogo.rs`
  (`Api::jogar_com_observador`, chamado por `jogar_em` na UI; `Api::jogar` delega); contrato em `tests/contrato/interface.rs`.
- **Código:** `crates/wyd-launcher/src/aplicacao/abrir_jogo.rs` sobre `Arquivo`/`Processo`, adaptadores `adaptador/arquivo/` e `adaptador/processo/`, fachada `jogo.rs`, API `api/jogo.rs` e `crates/wyd-launcher-ui` consumindo só `wyd_launcher::api` (`V`, 2026-12-15).

### RF-LCH-009 — Editar a configuração do jogo
- **Entrada:** `Config.bin` da pasta do jogo (ou ausência dele).
- **Saída:** `Config.bin` de 30 bytes gravado, com `.bak` do anterior.
- **Aceitação:** resolução, som, música, brilho, janela e DXT dentro da faixa que o cliente aplica;
  arquivo de tamanho errado é recusado; todo byte lido é preservado e regravado igual; conteúdo
  idêntico não é reescrito. **Leitura tolerante:** `WYD.exe` aplica o `i16` do arquivo sem validar
  (só recorta o brilho em 0..100, `0x54a4e2`–`0x54a50e`), então valor fora da faixa da janela é lido
  e regravado igual — a faixa só é exigida de quem chama um `definir_*`. **Resolução** é o índice
  (1..11) da tabela local do cliente (`0x54a062`–`0x54a1a2`, entradas `(largura, altura, bpp)`), não
  largura × altura: a lista da janela é essa tabela. **`Config[8]`:** `0` = tela cheia (`WS_POPUP`,
  `0x54a3dd` → `0x54a7a9`), `≠0` = janela (`0x54a7b5`). **A janela não oferece o que o cliente
  ignora:** `Config[1]` (suavização da malha) é sobrescrito para 1 (`0x54a513`), `Config[9]` vai para
  2 (`0x54a4af`) e `Config[13]` para 1 (`0x54a4a5`); `Config[4]` é reservado e `Config[7]` é modo demo,
  não opção de jogador. **Cursor e câmera giratória são oferecidos:** `Config[6]` com os dois valores
  que o cliente distingue (`1` = cursor do sistema, `2` = cursor do jogo, `0x54a52c`) e `Config[10]`
  como liga/desliga (`>0` = ligada, `0x54a43d`). `Config[12]` (teclado) é aplicado (`0x54a473`), mas
  os valores 0–2 não têm significado provado nesta versão: não é oferecido e fica preservado como
  está no arquivo, como os demais campos fora da tela.
- **Contrato:** layout `SaveUpdatAndConfig` (`short Version; short Config[14]`), medido no cliente
  7662; default sem arquivo `[7,2,100,100,-1,57,2,1,1,1,0,0,0,1]` (`0x54a22b`–`0x54a2b2`).
- **Código:** `crates/wyd-launcher/src/modelo/configuracao/` (modelo e validação puros, dividido em `mod`, `erro`, `jogo`, `modos` e `tests` na `L6`), `adaptador/formato/configuracao/` (codec de 30/32 B), `aplicacao/preparar_configuracao.rs` (leitura/gravação pela porta `Arquivo`) e `config_jogo.rs` (fachada) (`V`, 2026-12-15).

### RF-LCH-010 — Janela com página inicial, configuração e Jogar
- **Entrada:** pasta do jogo resolvida (`--dir`, `WYD_LAUNCHER_DIR` ou a pasta do executável).
- **Saída:** janela Tauri com estado do cliente, menu de configuração e botão Jogar.
- **Aceitação:** o botão só abre o cliente quando o executável existe e o manifesto não diverge;
  em sucesso, a janela do launcher fecha e o cliente e o processo auxiliar continuam rodando
  (`RF-LCH-008`); em erro, a janela permanece aberta e mostra a mensagem legível; salvar
  configuração mostra o resultado; a página abre estática sem bundler.
- **Contrato:** RF-LCH-008 e RF-LCH-009; nada de regra nova na janela.
- **Código:** `crates/wyd-launcher-ui` importando só `wyd_launcher::api` (`L5`, 2026-12-15) e `crates/wyd-launcher/src/api/` como fronteira fina; build no job `launcher /` (`V`, 2026-12-04; atualizado em 2026-12-15).

## Requisitos não funcionais

| ID | Requisito | Critério verificável |
|---|---|---|
| RNF-LCH-001 | Sem segredo no binário | varredura de binário |
| RNF-LCH-002 | Manifesto verificável | assinatura Ed25519 |
| RNF-LCH-003 | Patch atômico | falha de hash aborta |
| RNF-LCH-004 | Cobertura mínima de 85% por capacidade | verificação de cobertura |
| RNF-LCH-005 | Sem PII em log | varredura de log |

*Página de planejamento. `RF-LCH-001`–`RF-LCH-004`, `RF-LCH-008`–`RF-LCH-010` têm código; `RF-LCH-005` tem o gerador `serverlist.rs` e a política de cache decidida, mas o fluxo de consulta/cache e a rota pública de canais não existem (bloqueados pelo aceite de `E1`–`E9`/captura e pela ausência de rota pública no portal); `RF-LCH-006` (notícias) e `RF-LCH-007` (atualização própria/NSIS) seguem sem implementação, este último bloqueado por Windows/NSIS e pelo fluxo de release do `wyd-ops` (`V`, 2026-12-17).*
