---
name: publicar-pagina
description: Publica ou move uma página do planejamento no site MkDocs do WYD, registrando-a no mapa da pasta, no índice e na navegação gerada. Use ao criar página em docs/, mover pasta de sistema ou corrigir página órfã apontada pelo gate.
---

# Publicar página

## Quando usar

- Página nova em `wyd-docs/docs/sistemas/<sistema>/`.
- Página movida/renomeada e o gate acusa órfã.

## Pré-requisitos

- Página com o cabeçalho de página e `**Estado:**` (molde de
  `wyd-docs/docs/sistemas/wyd-db/convencoes.md` §Cabeçalho de página).
- `wyd-ops/src/wyd_ops/docs/build.py` e `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` lidos.

## Passos

1. Confirme que a página é de **`docs/`**: `migrations/`, `skills/`, `tests/`, `prompts/` e `src/`
   não são publicados (`D-6`, decidida em `wyd-db-1.0.0.md`; a regra está em
   `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` §1).
2. Inclua a página no **Mapa de páginas** de `docs/index.md` do sistema (ou da pasta) — página fora do
   mapa não é alcançável pela navegação, e **o gate não acusa isso**: ele verifica link, estado,
   contagem e censo, não alcance a partir do mapa. Confira na navegação montada (§passo 5).
3. Sistema novo só é publicado se a pasta `wyd-docs/docs/sistemas/<sistema>/` existir; criar o
   sistema é decisão de arquitetura, não de documentação.
4. Rode o build: `make gate` (ou `make gate-fast` no ciclo curto).
5. Confira a navegação gerada: a página aparece sob o sistema certo, com título legível.

## Como verificar

```bash
uv run --project wyd-ops wyd-ops gate fast --details
uv run --project wyd-ops wyd-ops gate full --details   # build + links
```

Gate verde prova build e link; ele **não** prova que o texto está correto.

## Quando parar e perguntar

- A publicação exige mudar `SISTEMAS` (sistema novo ou renomeado).
- A página precisa de conteúdo que o dono do sistema não aceitou.

## Armadilhas

- **Link relativo que só funciona no GitHub** e quebra no MkDocs.
- **Página em `docs/` sem entrada no mapa** — fica fora da navegação e nenhum check reprova: o gate
  não detecta órfã, só link quebrado.
- **Copiar página para dois sistemas**: um fato, um dono.
