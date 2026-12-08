# G-10 — Colisão de jogador e pathfinding

> Pergunta: "como o jogador e o NPC andam pelo mapa sem atravessar parede?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (movimento) + `wyd-sim` (custo determinístico)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-15`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-15`); sem código.

## 1. Escopo decidido

Grade por célula (tile) com altura e bloqueio por tile; jogadores não colidem entre si; NPC usa A*
por tile com custo medido no tick; os dados de colisão vivem no content e são carregados no boot; a
paridade com o cliente 7662 é a prova final.

## 2. Requisitos

### RF-COL-001 — Bloqueio por tile
- **Entrada:** posição atual e passo desejado.
- **Saída:** posição permitida.
- **Aceitação:** tile bloqueado recusa o passo; altura incompatível recusa o passo; o personagem não
  termina o movimento dentro de tile bloqueado.

### RF-COL-002 — Jogadores não colidem entre si
- **Entrada:** dois jogadores na mesma célula.
- **Saída:** ambos permanecem.
- **Aceitação:** jogador não bloqueia jogador; o empilhamento é permitido e não corrompe posição.

### RF-COL-003 — A* por tile
- **Entrada:** origem, destino e mapa.
- **Saída:** rota ou ausência de rota.
- **Aceitação:** a rota só usa tiles livres; sem rota, o NPC não se move; o custo é o do tile, não
  uma heurística inventada.

### RF-COL-004 — Custo no tick
- **Entrada:** rotas ativas do tick.
- **Saída:** custo medido e registrado.
- **Aceitação:** o custo por tick é medido e publicado; rota cara não estoura o orçamento do tick sem
  registro.

### RF-COL-005 — Dados no content
- **Entrada:** mapa carregado no boot.
- **Saída:** grade de colisão disponível.
- **Aceitação:** a colisão vem do content, não de constante no código; mapa sem dados de colisão
  falha no boot, não no primeiro passo.

### RNF-COL-001 — Paridade com o cliente
- **Critério:** a posição resultante é comparável com a do cliente 7662 para o mesmo mapa e passo.

## 3. Dados

A grade de colisão faz parte do conteúdo do mapa. Nenhuma tabela nova.

## 4. Fio e payloads

O movimento usa os pacotes de posição existentes; a posição enviada é a validada pelo servidor. O
cliente pode prever o movimento, mas não decide a colisão.

## 5. Pendente de captura (`H`)

- Formato da grade de colisão do cliente 7662 e a ordem dos passos.
- Custo real do A* por tick no mapa maior, a medir com o mapa carregado.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-15`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de passo bloqueado, de empilhamento e de rota sem saída.
