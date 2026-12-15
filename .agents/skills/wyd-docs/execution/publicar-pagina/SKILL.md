---
name: publicar-pagina
description: Publica ou move uma página do planejamento no site Zensical do WYD, registrando-a no mapa da pasta, no índice e na navegação gerada. Use ao criar página em docs/, mover pasta de sistema ou corrigir página fora do mapa ou link quebrado no build estrito.
---

# Publicar página

## Quando usar

- Página nova em `wyd-docs/docs/sistemas/<sistema>/`.
- Página movida/renomeada, link quebrado ou página fora do mapa.

## Pré-requisitos

- Página com o cabeçalho de página e `**Estado:**` (molde de
  `wyd-docs/docs/sistemas/wyd-db/convencoes.md` §Cabeçalho de página).
- `wyd-docs/zensical.toml` e `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` lidos.
- O site usa Zensical nativo: o build é `make doc-build`.

## Passos

1. Confirme que a página é de **`docs/`**: `migrations/`, `skills/`, `tests/`, `prompts/` e `src/` não
   são publicados (`D-6`, decidida em `wyd-db-0.1.0.md`; a regra está em
   `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` §1).
2. Inclua a página no **Mapa de páginas** de `docs/index.md` do sistema (ou da pasta) — página fora do
   mapa não é alcançável pela navegação, e **o build estrito não acusa isso**: ele reprova link e
   âncora, não ausência no mapa. Confira a página na navegação montada (§passo 4).
3. Sistema novo só é publicado se a pasta `wyd-docs/docs/sistemas/<sistema>/` existir; criar o
   sistema é decisão de arquitetura, não de documentação.
4. Rode o build: `make doc-build` (`cd wyd-docs && uv run zensical build --clean --strict`). Para
 prévia local use `make doc-serve`.
5. Confira a navegação gerada: a página aparece sob o sistema certo, com título legível.

## Como verificar

```bash
make doc-build # build Zensical --strict: reprova link quebrado e âncora inexistente
```

Build verde prova forma, links e âncoras; ele **não** prova que o texto está correto.

## Quando parar e perguntar

- A publicação exige mudar `wyd-docs/zensical.toml` ou criar pasta de sistema.
- A página precisa de conteúdo que o dono do sistema não aceitou.

## Armadilhas

- **Link relativo que só funciona no GitHub** e quebra no site.
- **Página em `docs/` sem entrada no mapa** — fica fora da navegação e o build não acusa: a prova é a
 conferência manual do mapa e da navegação.
- **Copiar página para dois sistemas**: um fato, um dono.
