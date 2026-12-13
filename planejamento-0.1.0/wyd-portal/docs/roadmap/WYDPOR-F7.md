# WYDPOR-F7 — Armaria read-only

> Pergunta: "o que a fatia F7 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-portal`
> Base: `docs/roadmap/roadmap.md` fatia F7; `docs/specs/requisitos.md` (`RF-POR-019` a `RF-POR-022`, `RNF-POR-008`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25
> DoD remedido em: 2026-12-10
> Filtro entregue em: 2026-12-10
> DoD desdobrado em: 2026-12-11 (símbolo de item; símbolo de skill e dano; perfil não é diretório)
> Mapa de categorias decidido em: 2026-12-11

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F7 — Armaria read-only
**Fase:** 6


## Contexto

A fatia F7 do `wyd-portal` cobre `/personagem/[id]` com cabeçalho, os 16 slots, habilidades, ficha do item, filtro e ordenação e existe para
cumprir `RF-POR-019` a `RF-POR-022`, `RNF-POR-008` sem antecipar a fatia seguinte.

## Entregável

`/personagem/[id]` com cabeçalho, os 16 slots, habilidades, ficha do item, filtro e ordenação

## DoD

Cada caixa marcada nomeia a prova; caixa sem prova continua aberta (`V`, 2026-12-09).

- [x] rota responde sem sessão. — `wyd-portal/tests/e2e/planejamento.mjs` F7: `GET /personagem/{id}` sem cookie devolve `200`, e a ficha é lida por `portal.v_character_armory` e `portal.v_character_equipment` (`0038`). O `200` só vale como prova do papel real desde o PR #506: antes dele o servidor do E2E subia com a DSN de superusuário e passava por cima do `42501`; hoje ele sobe com a DSN de `wyd_portal`, `provePapelDoRuntime()` reprova antes da primeira rota se `current_user` não for `wyd_portal`, `proveSerieAplicadaNoPortal()` consulta os treze objetos de `portal` que o BFF lê (sem tocar em `game`) e `proveHomeERankings()` exige `200` na home e em `/rankings` (`V`, 2026-12-11).
- [x] a tela declara o instante da leitura e a janela de cache. — `V`, 2026-12-11: `CharacterHeading` em `wyd-portal/src/app/personagem/[id]/page.tsx` imprime a hora do servidor em UTC e “janela de cache é de 0 s”, porque a rota é `force-dynamic` e não há cache entre pedidos; o E2E F7 confere o formato do instante e a declaração da janela (`RNF-POR-008`).
- [x] personagem apagado devolve `404`. — mesmo bloco: `deletedChar` (`deleted_at` preenchido) devolve `404`.
- [x] resposta sem `account_id`, e-mail, IP ou ouro. — `wyd-portal/src/aplicacao/caso_de_uso/armaria.ts` lê só as rotas do gateway; o E2E reprova quando o e-mail da conta ou `coin` aparecem na resposta.
- [x] slot vazio e item não catalogado não quebram a página. — E2E F7: a resposta traz `vazio` e `não catalogado`.
- [x] a coluna Efeitos do perfil e a ficha do item exibem o símbolo do efeito pelo nome do mapa de `content.item_effect`. — `V`, 2026-12-11: `wyd-portal/src/dominio/armaria.ts` e `src/aplicacao/caso_de_uso/conteudo.ts` (`getItemSheet`) juntam `content.item_effect` a `effect_names` e devolvem `effect_labels` na ordem do array; slug sem linha no mapa continua no lugar, então nenhum efeito some. `wyd-portal/tests/e2e/planejamento.mjs` reprova se o nome não aparece e se o slug cru aparece, no bloco F7 (`Defesa`) e no F3 (`Ataque`). O nome traduz o símbolo; ele não mede efeito.
- [x] o chip da habilidade mostra a linhagem que o catálogo declara, não o bloco de índice. — `V`, 2026-12-11: `category` é `skill_index / 64` (view `game.v_character_skill`, `0029`), um bloco de índices, e não classe nem linhagem — o bloco 0 mistura as quatro classes e o bloco 3 tem as 9ª a 12ª de todas. `armaria.ts` junta `content.skill_lineage` (nome em `content.skill_lineage.name`; o default privilege de `0001` libera a leitura para `wyd_portal`) e o chip imprime o nome; skill fora do mapa imprime “sem linhagem no catálogo” e a categoria fica no `hint`, para nenhum nome ser deduzido. O E2E F7 semeia a skill 5 (`Aura_da_Vida`, `faith`) e a 40 (no catálogo, sem linhagem) e exige `Faith`, a frase de fallback e nenhum chip de “categoria 0”.
- [x] o portal não publica símbolo de skill. — `V`, 2026-12-11: `content.skill_catalog` (`0015`) não tem coluna de ícone ou símbolo, e `portal.v_character_skill` (`0038`, linhas 20–22) entrega só `category`, `skill_index` e `mastery`; a tela mostra nome, categoria e maestria, e não inventa símbolo. A caixa só volta a abrir se o `wyd-db` provar a coluna e o dono aprovar a publicação.
- [x] dano e alcance não são publicados, e a página diz por quê. — `V`, 2026-12-11: opção (B) de `P-POR-08` aplicada ao portal. `content.item_catalog` (`0014`) e `game.character_item` (`0009` §6.1) não têm coluna de dano nem de alcance, `content.item_effect` guarda só o símbolo, sem magnitude (`LAC-POR-08`), e nenhum trace do `wyd-server` provou a origem. `RF-POR-021` permite: a ficha publica `stat_source` e declara a estatística como não medida. O E2E F3 confere `Origem da estatística`, a frase “não são medidos nesta ficha” e a ausência de `<dt>Dano</dt>` e `<dt>Alcance</dt>`; o E2E F7 confere a mesma declaração no perfil e a ausência de coluna. O `content.skill_catalog` tem `range_tiles`, mas o portal não o lê e a origem do alcance da skill continua sem prova. Quando `P-POR-08` provar a origem, a caixa que abre é outra, com o número; esta fica fechada pelo que o dado prova hoje.
- [x] o perfil não é diretório e não pede rastreio. — `V`, 2026-12-11: a rota aceita só id numérico de personagem existente; id não numérico e personagem apagado devolvem `404`, e não existe rota de listagem de personagens — a única lista pública é `/rankings`, limitada a 50 por `rankings(50)`. `src/app/robots.ts` publica `Disallow: /personagem/` e `next.config.mjs` manda `x-robots-tag: noindex, nofollow` na rota; o E2E F7 confere o `robots.txt`, o cabeçalho e o `404` do id não numérico. O risco que resta é um script que ignora `robots.txt` e varre ids em sequência: ele não alcança conta, e-mail, IP nem ouro (o E2E reprova os três), e o equipamento já é visível no cliente do jogo e pelos links do ranking, então o risco é **aceito** nesta fatia, com a decisão registrada em §Perfil não é diretório.
- [x] a linha do equipamento mostra grau e gema. — `V`, 2026-12-11: o BFF já lia `grade` de `content.v_item_sheet` e `gem_effect`/`gem_value` de `game.character_item`, e a tabela descartava os três. `EquipmentCard` passou a ter as colunas Grau e Gema; a Gema imprime o índice e o valor gravados, porque `content.refine_gem_effect` existe mas o seed segue bloqueado e não há nome de efeito de gema. O E2E F7 confere o cabeçalho e as células: slot 1 com grau `2` e gema `—`, slot 5 com `gema 3 · 7`, slot 6 fora do catálogo com `—` nos dois (`RF-POR-021`).
- [x] o perfil responde abaixo de 1 s no P95 local. — `V`, 2026-12-11: `wyd-portal/tests/e2e/planejamento.mjs` mede 22 pedidos a `/personagem/{id}` no mesmo servidor e banco do resto do E2E; os dois primeiros aquecem a rota e os vinte seguintes formam a amostra, com a leitura do corpo incluída. P95 medido em duas execuções: **117,8 ms** e **48,7 ms** em 20 pedidos, contra o orçamento de 1000 ms de `RNF-POR-004`. O número é local e de máquina de desenvolvimento; serve como orçamento, não como promessa de produção.
- [x] a tabela do perfil é legível em 390 px. — `V`, 2026-12-11: com seis colunas a tabela transbordava 56 px em 390 px de largura. Em `@media (max-width: 560px)`, `.table.perfil` vira ficha: o cabeçalho some, cada linha é um bloco e as colunas Refino, Grau, Gema e Efeitos ganham o rótulo por `::before`; slot vazio mostra só o número e o nome. Medido no navegador: transbordo 0 e leitura em uma linha por valor. O HTML não muda, então as asserções de célula do E2E continuam valendo.
- [x] durabilidade não aparece como número. — E2E F7 reprova `/durabilidade/i` no perfil; F3 já reprovava a ficha do item em `/wydpedia/item/[id]`.
- [x] `stat_source` declara o que não foi medido e nenhum número é inventado. — `/wydpedia/item/[id]` publica `stat_source` e o aviso de que dano, alcance e durabilidade não são medidos; o E2E F3 confere `effect_names`.
- [x] nenhuma escrita do portal em `game`. — `crates/wyd-db/migrations/0001_bootstrap.sql` não dá `USAGE` de `game` a `wyd_portal`, então o papel não lê nem escreve lá direto; `proveFronteiraDoPapel()` confere `has_schema_privilege('wyd_portal','game','USAGE') = false` pela conexão de teste (superusuário), e `proveSerieAplicadaNoPortal()` consulta home e ranking por `portal` com a conexão do próprio papel. O E2E não usa `SET ROLE`: ele sobe com a DSN de `wyd_portal` e `provePapelDoRuntime()` reprova antes da primeira rota se `current_user` não for `wyd_portal`, o que é mais estrito que trocar de papel na sessão (`V`, 2026-12-10).

## Perfil não é diretório

**Decisão (2026-12-11):** `/personagem/[id]` continua aceitando só id numérico de personagem
existente, e a rota **não** ganha listagem própria nem paginação. Quem lista personagem é
`/rankings`, com teto de 50.

**Por que:** a F7 promete uma ficha (`RF-POR-019`, `RF-POR-020`), não um diretório. Uma listagem
paginada criaria uma segunda superfície de dados sem requisito que a peça, e o perfil já é
alcançável pelo ranking, por `/conta` e por link direto. O id é `BIGINT GENERATED ALWAYS AS IDENTITY`
(`0006`), então a varredura cega é possível; por isso a rota pede para não ser rastreada.

**O que o código faz:** `characterProfile` recusa id não numérico e devolve `null` para id sem linha,
e a página responde `404` nos dois casos. `src/app/robots.ts` publica `Disallow: /personagem/` e
`next.config.mjs` manda `x-robots-tag: noindex, nofollow` na rota inteira. O E2E F7 confere os dois,
mais o `404` de `/personagem/nao-numerico`.

**Risco aceito:** um script ignora `robots.txt` e varre ids em sequência. Ele não alcança conta,
e-mail, IP nem ouro — o E2E reprova os três —, e o equipamento já é visível no cliente do jogo e
pelos links do ranking. O custo é de carga, não de segredo. Um limite por requisição mudaria a
política de tráfego do site inteiro e precisa de decisão própria; não é item da F7 e não fica
registrado aqui como pendência.

**Como verificar:** bloco F7 de `wyd-portal/tests/e2e/planejamento.mjs` (robots, cabeçalho e `404`).

## Filtro da armaria (`RF-POR-022`)

O requisito pede filtro e ordenação. A ordenação entrou com `?ordem=`; o filtro entrou em 2026-12-10 com
categoria e texto e foi completado em 2026-12-11 com slot e grau, os quatro combináveis com a ordem,
sem consulta nova e sem migration.

| Parâmetro | Valores | Efeito |
|---|---|---|
| `?ordem=` | `slot`, `nome`, `refino` | ordena; sem critério, ordem de slot |
| `?categoria=` | `armadura`, `arma`, `acessorio`, `especial` | filtra pelo grupo de slot do mapa abaixo |
| `?slot=` | 0 a 15 | filtra pelo slot exato; fora de 0–15 não filtra |
| `?grau=` | um grau do catálogo | filtra pelo grau; o formulário só oferece os graus que o personagem tem |
| `?texto=` | texto livre | filtra pelo nome do item, sem caixa e sem acento |

**Mapa de categorias (dono deste bloco):**

| Categoria | Slots |
|---|---|
| `armadura` | 0 capacete, 1 armadura, 2 calça, 3 luva, 4 bota |
| `arma` | 5 arma, 6 escudo |
| `acessorio` | 7 capa, 8 anel, 9 colar, 10 brinco, 11 cinto, 12 orbe, 13 asa, 14 montaria |
| `especial` | 15 item especial |

O mapa cobre os dezesseis slots (5 + 2 + 8 + 1). Até 2026-12-11 o slot 15 ficava fora dos grupos e
alcançável só por “Todas”; a decisão de 2026-12-11 deu nome a ele (`especial`). O mapa vive em
`SLOT_GROUPS`, em `wyd-portal/src/app/personagem/[id]/page.tsx`, e esta tabela o descreve; mudar um
dos dois é mudar o filtro do jogador.

- **Sem filtro:** a tabela mantém os 16 slots, com slot vazio declarado (`RF-POR-020`).
- **Com filtro:** só as linhas que casam aparecem, na ordem pedida, e o resumo acima da tabela diz
  quantos dos 16 slots sobraram. Nenhum item que casa é descartado pela combinação com `?ordem=`.
- **Categoria fora do mapa, slot fora de 0–15, grau não numérico e texto vazio não filtram:** o parâmetro
  errado não esconde item.
- **Sem resultado:** a página responde `200` com “Nenhum item corresponde ao filtro” e o link de
  limpar, nunca `404`.
- **Sem cursor:** a tabela tem no máximo 16 linhas, e `RF-POR-022` foi reescrito em 2026-12-11 para
  descrever o filtro e a ordem, sem paginação.

**Decisão do mapa (`aceita`, 2026-12-11):** a comparação entre categoria por slot e por `kind_slug`
está em `docs/proposta-decisao-filtro-de-categoria.md`, que registra a opção **A** adotada: o slot 15
vira a quarta categoria, `especial`, e os dezesseis slots passam a ter grupo. Este bloco continua dono
do mapa.

**Prova (`V`, 2026-12-11):** `wyd-portal/tests/e2e/planejamento.mjs` (bloco F7) confere
`?categoria=` nos quatro grupos, inclusive `especial` com um item no slot 15, `?texto=` sem caixa e o mesmo termo em dois slots, `?slot=5`, o slot 99 e o
grau `abc` sem filtro, `?grau=2` com o resumo “3 de 16 slots”, a combinação de slot com grau e de slot com
categoria (nesta, zero linha), a combinação com `?ordem=`, o resumo “N de 16 slots”, o estado vazio e a
categoria fora do mapa. Os critérios de ordem e as 16 linhas sem filtro continuam no mesmo bloco.

## Fora de escopo

edição de perfil, importação manual de dado, simulador de build

## Depende de

F2; views de `wyd-db/armaria-e-mercado.md` §2 no lote; `LAC-POR-08` fechada em 2026-11-22 (ficha publica só o provado; captura em `P-POR-08`)

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F7 concluída em `docs/roadmap/roadmap.md`.
