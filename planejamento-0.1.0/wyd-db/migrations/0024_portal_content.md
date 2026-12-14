> Pergunta: "o que o arquivo `0024_portal_content.sql` cria para o CMS e o launcher, e como eu reverto?"
> Público: desenvolvimento do portal e do launcher, arquitetura de schema
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0024_portal_content.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0024` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0024_portal_content.sql` |
| Schema | `portal` (4 tabelas) |
| Posição | 24 de 38 (`V`) |
| Depende de | `0003` (`portal.person`, autor das linhas) e `0001` (`ops.fn_set_updated_at`) |
| É dependência de | `0033` e `0036` (`GRANT` de leitura e escrita do gateway) e `portal.launcher_release` no manifesto do launcher |
| Tabelas criadas | 4 |
| Índices criados | 11 |
| Triggers criados | 4 |

## 2. O que o `up` cria

| Tabela | Guarda |
|---|---|
| `portal.news` | notícia: `slug`, título, resumo, corpo em Markdown, capa, estado, fixação e autor |
| `portal.banner` | banner por `slot`, com imagem, link, personagem em destaque, prioridade e janela de exibição |
| `portal.guide` | guia: `slug`, categoria, título, corpo em Markdown, estado e autor |
| `portal.launcher_release` | release do launcher por canal e versão, com `manifest_url`, `manifest_sha256`, versão mínima e estado |

Índices principais: `ux_news_slug`, `ix_news_publicadas` (parcial), `ux_guide_slug`, `ix_guide_publicados` (parcial), `ux_launcher_release_versao`, `ux_launcher_release_vigente` (um release publicado por canal) e `ix_launcher_release_historico`.

Triggers de `updated_at`: `news`, `banner`, `guide` e `launcher_release`.

## 3. Contratos que o arquivo fixa

- `slug` de notícia e guia segue `^[a-z0-9]+(-[a-z0-9]+)*$`, com 3 a 120 caracteres, e é único.
- Estado editorial é `draft`, `published` ou `archived`, e o carimbo acompanha: fora de `draft`, `published_at` é obrigatório; `archived` exige `archived_at`.
- Notícia fixada (`pinned`) precisa estar publicada.
- `banner.slot` só aceita `home_hero`, `home_side`, `login` ou `launcher`; imagem e link exigem `https://`.
- `launcher_release.version` e `min_version` seguem `X.Y.Z` (com sufixo opcional); `manifest_sha256` tem 64 hexadecimais.
- Só existe **um** release publicado por canal (`ux_launcher_release_vigente`); `revoked` exige `revoked_at` e autor.
- Autor e revisor apontam para `portal.person` com `ON DELETE RESTRICT`: pessoa com conteúdo não é apagada em silêncio.

## 4. O `down`

O `down` derruba `launcher_release`, `guide`, `banner` e `news`, nessa ordem. O dado editorial se perde.

## 5. Permissões

Nenhum `GRANT`/`REVOKE` neste arquivo. Escrita é do `wyd_portal` pelo default privilege de `0001`; a leitura pelo `wyd_admin` entra em `0033` e a escrita do CMS em `0036`.

## 6. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM information_schema.tables WHERE table_schema = 'portal';` antes e depois: a diferença é 4.
2. `INSERT` em `news` com `status = 'published'` e `published_at` nulo → `23514`.
3. `INSERT` em `news` com `pinned = true` e `status = 'draft'` → `23514`.
4. Publicar dois releases no mesmo canal → `23505` em `ux_launcher_release_vigente`.
5. `INSERT` em `banner` com `image_url` sem `https://` → `23514`.

## 7. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Texto editorial e imagens | equipe de conteúdo, pelo CMS |
| Upload e hospedagem de capa e manifesto | `wyd-admin`/armazenamento externo; o banco guarda URL |
| Quem publica e quem revisa | permissão de pessoa em `wyd-admin` |
| Assinatura do manifesto do launcher | `wyd-launcher` (`ADR-LCH-0001`) |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
