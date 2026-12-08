# G-09 — Teleporte e portais

> Pergunta: "quais destinos existem, o que custa teleportar e como o destino não engole o jogador?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-14`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-14`); sem código.

## 1. Escopo decidido

`/tp <destino>` com lista fixa; custo em item de teleporte (scroll); GM teleporta livremente para
qualquer destino; existem os dois caminhos, comando e portal físico no mapa; e o destino valida
colisão, buscando a célula livre mais próxima.

## 2. Requisitos

### RF-TLP-001 — Destinos fixos
- **Entrada:** `/tp` e nome do destino.
- **Saída:** personagem no destino.
- **Aceitação:** só destino da lista é aceito; destino desconhecido é recusado sem consumir custo.

### RF-TLP-002 — Custo em item
- **Entrada:** teleporte de jogador comum.
- **Saída:** item de teleporte consumido.
- **Aceitação:** sem o item, o teleporte não acontece; o item é consumido uma única vez por
  teleporte; falha no destino não consome o item.

### RF-TLP-003 — GM livre
- **Entrada:** comando de GM.
- **Saída:** teleporte para qualquer destino.
- **Aceitação:** GM não paga custo; o destino ainda passa pela validação de colisão.

### RF-TLP-004 — Portal físico
- **Entrada:** passagem por portal no mapa.
- **Saída:** teleporte no mesmo modelo do comando.
- **Aceitação:** portal e comando usam a mesma regra de destino e custo; o portal não é um caminho
  alternativo sem validação.

### RF-TLP-005 — Destino seguro
- **Entrada:** célula de destino.
- **Saída:** célula livre escolhida.
- **Aceitação:** célula bloqueada nunca recebe o personagem; a busca pega a célula livre mais próxima
  e falha de forma explícita se não houver nenhuma.

### RNF-TLP-001 — Atravessar cena não ignora mapa
- **Critério:** todo teleporte passa pela colisão de G-10; não existe caminho que escreva posição
  direto sem validação.

## 3. Dados

A lista de destinos e o custo vivem no conteúdo. Nenhuma tabela nova.

## 4. Fio e payloads

O teleporte usa os pacotes de posição existentes; opcodes específicos do legado ficam `H` até a
captura. O cliente não calcula destino nem custo.

## 5. Pendente de captura (`H`)

- Se o cliente 7662 tem pacote próprio de teleporte ou reusa o de posição.
- Efeito visual de teleporte e sua ordem em relação à mudança de cena.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-14`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de destino válido e inválido, de custo consumido uma vez e de célula ocupada.
