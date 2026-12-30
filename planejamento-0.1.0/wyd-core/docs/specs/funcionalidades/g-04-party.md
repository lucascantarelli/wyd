# G-04 — Party/grupo no fio

> Pergunta: "como o grupo se forma, como o EXP e o drop são divididos e o que o cliente enxerga?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-protocol` (fio)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-09`); `planejamento-0.1.0/checklist-aceite-donos.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-09`). Em 2026-12-29
`RF-PTY-005` entrou contra a porta de domínio, sem payload de fio; o formato do pacote de posição no
mini-mapa segue `H` até a captura A1. O grupo é pré-requisito de guerra e de conteúdo em grupo.

## 1. Escopo decidido

Até oito membros com líder eleito e transferível; EXP rateada por nível e drop por rolagem
individual; convite pelo líder, aceite do convidado e saída livre; vida e posição visíveis no
mini-mapa para os membros; `MSG_Party*` mapeados de referência.

## 2. Requisitos

### RF-PTY-001 — Formar e dissolver
- **Entrada:** convite do líder, aceite do convidado, saída.
- **Saída:** grupo com membros e líder.
- **Aceitação:** no máximo oito membros; o grupo nasce com o primeiro convite aceito; sair é livre;
  o grupo se dissolve quando fica sem membros.

### RF-PTY-002 — Liderança
- **Entrada:** transferência ou saída do líder.
- **Saída:** líder atual.
- **Aceitação:** o líder transfere a liderança para um membro; se o líder sai, um membro assume; o
  grupo nunca fica sem líder enquanto tiver membro.

### RF-PTY-003 — Rateio de EXP
- **Entrada:** morte de criatura com membros elegíveis.
- **Saída:** EXP creditado por membro.
- **Aceitação:** o rateio considera o nível dos membros; membro fora de alcance não recebe; o total
  não é duplicado.

### RF-PTY-004 — Drop individual
- **Entrada:** morte de criatura.
- **Saída:** rolagem de drop por membro.
- **Aceitação:** cada membro rola o próprio drop; a rolagem usa o RNG de paridade (G-20); não há
  divisão de um único item.

### RF-PTY-005 — Visibilidade no mini-mapa
- **Entrada:** estado do membro.
- **Saída:** vida e posição para os demais membros.
- **Aceitação:** só membros do mesmo grupo recebem a posição; quem sai deixa de receber.

### RNF-PTY-001 — Ordem por conexão
- **Critério:** os eventos de grupo chegam na ordem em que o servidor os produziu para cada conexão.

## 3. Dados

O grupo é estado de sessão, sem persistência própria: ele existe enquanto houver membro conectado. O
que precisa durar (posição, vida) já é estado do personagem.

## 4. Fio e payloads

`MSG_Party*` do cliente 7662, com offsets de referência por ora; a validação por captura entra quando a
captura A1 existir. O convite e o aceite carregam identificadores, não regra.

## 5. Pendente de captura (`H`)

- Offsets e ordem dos `MSG_Party*` no cliente 7662.
- Formato do pacote de posição no mini-mapa.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-09`)
  e em `planejamento-0.1.0/checklist-aceite-donos.md` §3.
- Prova futura: teste de dois membros, de transferência de liderança e de rateio de EXP.
- Prova de 2026-12-29 (`RF-PTY-005`): `EstadoDoMembro`/`GruposDeParty::outros_membros` no
  `wyd-core` e porta `VisibilidadeDeParty` no `wyd-server`, com os testes
  `party_visivel_so_para_outros_membros_do_mesmo_grupo`,
  `entrada_no_party_entrega_vida_e_posicao_so_aos_membros_do_grupo` e
  `saida_do_party_interrompe_entrega_de_vida_e_posicao`; o fio `MSG_Party*` continua pendente (`H`).
