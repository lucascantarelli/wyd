> Pergunta: "quanto do planejamento do `wyd-launcher` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-launcher` e quem acompanha o fechamento
> Dono: equipe do `wyd-launcher`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`
> Revisado em: 2026-12-16; números remedidos em 2026-12-16

**Estado:** aceito (2026-12-15) — as fases `L0`, `L1`, `L2`, `L3`, `L4`, `L5` e `L6` foram executadas e as fases `U1`/`U2`/`U3`/`U4`/`U6` da UI foram executadas em 2026-12-16; o painel abaixo foi remedido em 2026-12-16; o smoke Windows/WebView (`U5`) segue bloqueado por Windows/MSVC/WebView2 e foi pulado; não há item não bloqueado no launcher; a `N3`, a `N4` e a `N5` do `wyd-net` foram fechadas em 2026-12-17 (perfil medido de `LNET-01` no listener CPSock, recusa tipada, adaptador Tokio consumido pelo CPSock e guarda de importação/300 linhas em `tests/guardas.rs` + `tests/guardas/regras.rs`; 68 testes verdes, cobertura 89,03% linhas/89,77% regiões e verificação na §4.6.3/§4.6.4); o plano `N0`–`N5` está concluído e não há próximo item executável desbloqueado na fila.

# `wyd-launcher` — métrica do planejamento

Esta página mede o **planejamento e o crate**: páginas da árvore `docs/`, planos, módulos,
arquivos de teste e testes. Não mede distribuição nem atualização automática.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | updater e distribuição |
| módulos `.rs` e arquivos de teste | cobertura de linha (piso no CI) |
| estado das lacunas do sistema | integridade de patch em campo |

## 2. Painel medido em 2026-12-16 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas em `wyd-docs/docs/sistemas/wyd-launcher` | **6** | `find wyd-docs/docs/sistemas/wyd-launcher -name '*.md' \| wc -l` |
| páginas em `planejamento-0.1.0/wyd-launcher/docs` | **9** | `find planejamento-0.1.0/wyd-launcher/docs -name '*.md' \| wc -l` |
| total de páginas de documentação do sistema | **15** | soma das duas linhas anteriores |
| páginas em `docs/planos/` | **4** | `find planejamento-0.1.0/wyd-launcher/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **0** — as 6 saíram em 2026-12-14 (`o corte documental` §8.17) | — |
| arquivos `.rs` em `crates/wyd-launcher/src` | **68** (inclui `bin/wyd-manifest-sign.rs`; `modelo/` e `dominio/` na `L2`, `porta/`, `aplicacao/` e `adaptador/arquivo/` na `L3`, `adaptador/{http,processo,relogio,formato}/` na `L4`, `api/` na `L5` e a divisão dos 3 arquivos em 14 módulos na `L6`) | `find crates/wyd-launcher/src -name '*.rs' \| wc -l` |
| maior arquivo de `src/` | **262** (`dominio/canonizacao.rs`); nenhum acima de 300 | `find crates/wyd-launcher/src -name '*.rs' -exec wc -l {} + \| sort -nr \| head` |
| arquivos `.rs` em `crates/wyd-launcher/src/api/` | **7** (todos ≤ 300; maior `api/estado.rs`, 240 linhas) | `find crates/wyd-launcher/src/api -name '*.rs' \| wc -l` |
| arquivos `.rs` em `crates/wyd-launcher/tests/` | **22** (`V`, 2026-12-15) | `find crates/wyd-launcher/tests -name '*.rs' \| wc -l` |
| linhas em `crates/wyd-launcher/src/` | **4905** (`V`, 2026-12-16); `api/` soma **736** linhas | `find crates/wyd-launcher/src -name '*.rs' -exec wc -l {} +` |
| testes `#[test]` em `src/` | **67** | `grep -rc '#\[test\]' crates/wyd-launcher/src` |
| testes `#[test]` em `tests/` | **91** | `grep -rc '#\[test\]' crates/wyd-launcher/tests` |
| total de testes `#[test]` | **158** (11 unidade, 52 contrato, 28 integração, 67 lib) | soma das duas linhas anteriores |
| alvos `[[test]]` no `Cargo.toml` | **0** (descoberta automática) | `grep -c '\[\[test\]\]' crates/wyd-launcher/Cargo.toml` |
| arquivos `.rs` em `crates/wyd-launcher-ui/src` | **13** (873 linhas; maior `estado.rs`, 253; `main.rs` 65, `lib.rs` 22, `erro.rs` 81; `comandos/` 288 em 6 arquivos: `mod` 10, `verificar` 95, `atualizar` 64, `configurar` 38, `escolher_pasta` 29, `abrir_jogo` 52; `adaptador/` 164 em 3 arquivos: `mod` 4, `caminho` 59, `tauri` 101) | `find crates/wyd-launcher-ui/src -name '*.rs' \| wc -l` |
| arquivos da página em `crates/wyd-launcher-ui/web` | **3** (478 linhas: `index.html` 111, `estilo.css` 136, `tela.js` 231; `U4`, 2026-12-16) | `find crates/wyd-launcher-ui/web -type f \| wc -l` |
| arquivos `.rs` em `crates/wyd-launcher-ui/tests` | **3** (1556 linhas: `estado.rs` 319, `comando.rs` 1045, `guardas.rs` 192; `U6`, 2026-12-16) | `find crates/wyd-launcher-ui/tests -name '*.rs' \| wc -l` |
| testes `#[test]` da UI | **58** (13 em `tests/estado.rs`, 42 em `tests/comando.rs`, 3 em `tests/guardas.rs`, 0 inline em `src/`; `cargo test -p wyd-launcher-ui`, verde no Linux em 2026-12-16) | `grep -rc '#\[test\]' crates/wyd-launcher-ui/src crates/wyd-launcher-ui/tests` |
| guarda da UI | `tests/guardas.rs` (3 testes): importação `wyd_launcher::api`/Tauri só na borda, borda única de `#[tauri::command]` e teto de 300 reprovando por nome em árvore sintética 300/301 | `cargo test -p wyd-launcher-ui --test guardas` |

## 3. O que a métrica não mede

- **Atualizador:** desenhado em `LLCH-04`, sem código (`V`: nenhum módulo de update em `src/`).
- **Distribuição:** congelada por `LCLI-05` (`lacunas.md` — `planejamento-0.1.0/wyd-launcher/lacunas.md`).
- **Fixture binária de `Config.bin`:** não há `.bin` versionado em `tests/fixtures`; o valor medido do cliente 7662 está fixado inline em `modelo/configuracao/tests.rs` (sob `#[cfg(test)]`) e em `tests/contrato/config_jogo.rs` (30 B; trailer de 2 B no teste), com `H` para fixture binária versionada.
- **Cobertura:** o job `coverage` aplica piso de 85% de linha; o valor medido é do CI, não desta página.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
