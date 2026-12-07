# ADR-LCH-0002 — Dois crates irmãos em `crates/`, não um grupo `wyd-launcher/{core,ui}`

> Pergunta: "por que a `0.1.0` tem `wyd-launcher` e `wyd-launcher-ui` lado a lado, e não o grupo `core/ui` do
> `ADR-0030` do legado, e como isso se verifica?"
> Público: Arquitetura, `wyd-launcher`, `wyd-ops` (CI) e revisores
> Dono: equipe do `wyd-launcher` (com aprovação de arquitetura)
> Base: `ADR-0030` do `deprecated`; `ADR-OPS-0001` (workspace Cargo único); `Cargo.toml` da raiz; `.github/workflows/ci.yml`;
> `crates/wyd-launcher/`; `crates/wyd-launcher-ui/`
> Revisado em: 2026-12-05

**Estado:** aceito (2026-12-06) — **diverge do `ADR-0030` do legado** e adota a divergência, aprovada pelo dono em 2026-12-06.
**Implementação:** [#398](https://github.com/lucascantarelli/wyd/issues/398)

## Contexto

O `ADR-0030` do `deprecated` (aceito em 2026-11-15) transformou `crates/wyd-launcher/` em **grupo de pacotes**,
com `core/` e `ui/` dentro, sem `Cargo.toml` próprio no grupo (`H`: leitura do ADR do legado). O motivo
declarado era tirar a janela Tauri de `apps/launcher-ui/`, que era membro do workspace fora de `crates/` e
obrigava um `COPY` extra nos Dockerfiles.

A `0.1.0` manteve dois crates irmãos e **não registrou a troca**:

| Fato | Medição (`V`, 2026-12-05) |
|---|---|
| Crates | `crates/wyd-launcher/Cargo.toml` (pacote `wyd-launcher`) e `crates/wyd-launcher-ui/Cargo.toml` (pacote `wyd-launcher-ui`) |
| Workspace | os dois são `members` explícitos na raiz; **só** `crates/wyd-launcher` está em `default-members` |
| Janela Tauri | compila só em Windows (WebView2 + MSVC, conforme o comentário do job em `.github/workflows/ci.yml`); o job `launcher / windows-latest` roda `cargo test -p wyd-launcher` e `cargo build -p wyd-launcher-ui --release` |
| Nomes de pacote | iguais aos do legado (`wyd-launcher`, `wyd-launcher-ui`), então `cargo -p`, `--bin WYDLauncher` e `release.yml` seguem válidos |

O ganho que o `ADR-0030` buscava — tirar crate Rust de `apps/` — já está garantido pela regra de árvore da
`0.1.0`: os dois crates moram em `crates/`, sem exceção. O que o grupo acrescentaria é um nível de pasta que
não muda nada de build.

## Decisão

A `0.1.0` **adota a divergência do `ADR-0030`**: o launcher é um par de crates irmãos em `crates/`
(`wyd-launcher` e `wyd-launcher-ui`), ambos membros explícitos do workspace, com a janela Tauri fora de
`default-members` por ser Windows-only. Não existe `crates/wyd-launcher/core/` nem `ui/`; agrupar volta a ser
proposta, não estado.

## Consequências

- **Positivas:** sem `--workspace`, `cargo test`/`clippy` usam `default-members` e não compilam a janela em
  Linux; o núcleo portátil roda em `ubuntu-latest` e a janela em `windows-latest`, com nomes de pacote que o
  `release.yml` já usa; nenhuma exceção de árvore (tudo em `crates/`).
- **Negativas/custos:** a família do launcher não fica visualmente agrupada; quem procura "a UI do launcher"
  precisa saber que o irmão existe. Um dia com três ou mais crates do launcher, o grupo volta a valer.
- **O que muda nos outros sistemas:** `release.yml` e a matriz do CI continuam por nome de pacote; `wyd-ops`
  mantém a regra "crate mora em `crates/`" sem precisar varrer dois níveis dentro do launcher.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Adotar o grupo `crates/wyd-launcher/{core,ui}` | adiciona nível de pasta, muda caminho de manifesto e exige gate que varra dois níveis — para zero ganho de build |
| Um crate só, com a janela como `bin` opcional | a janela Tauri é Windows-only; um crate único levaria WebView2/MSVC ao `default-members` |
| Mover a UI de volta para `apps/` | é o desenho que o próprio `ADR-0030` corrigiu |
| Manter como está e não registrar | é o estado atual: a troca existe sem decisão, e `0030` fica como decisão do legado sem resposta |

## Como verificar

```bash
# 1. dois crates irmãos, sem grupo
ls crates/wyd-launcher/Cargo.toml crates/wyd-launcher-ui/Cargo.toml
for d in core ui; do [ -d "crates/wyd-launcher/$d" ] && echo "grupo voltou: $d" || echo "sem $d"; done

# 2. membros explícitos, janela fora de default-members
grep -c 'crates/wyd-launcher-ui' Cargo.toml                                 # 1: só em members
sed -n '/^default-members/,/^]/p' Cargo.toml | grep -c 'launcher-ui'        # 0

# 3. a janela só compila no job do Windows
grep -n 'launcher / windows-latest' .github/workflows/ci.yml
```

A decisão está em vigor quando existe um `Cargo.toml` por crate, nenhum `crates/wyd-launcher/core/`, e a
janela é construída no job `launcher / windows-latest`. Criar o grupo, ou pôr a UI em `default-members`,
reverte a decisão sem registro.

## Referências

- `deprecated/docs/arquitetura/adr/0030-*.md` — decisão substituída (nível 4, `H`).
- `ADR-OPS-0001` — workspace Cargo único, `members`/`default-members` explícitos.
- `crates/wyd-launcher/Cargo.toml`, `crates/wyd-launcher-ui/Cargo.toml`, `.github/workflows/ci.yml` (job `launcher`).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
