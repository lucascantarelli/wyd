# G-05 — Chat: canal, sussurro, grito e `/gm`

> Pergunta: "quais canais existem, quem ouve cada um e o que é moderado?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (roteamento) + `wyd-net` (transporte)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-10`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-10`); sem código. O
chat é só trânsito: não há persistência de mensagem nesta entrega.

## 1. Escopo decidido

Sete canais (local, global, party, guilda, sussurro, grito e GM); local por raio de cena, global para
todos, party e guilda para membros, sussurro para o par, grito com raio ampliado e GM para staff;
mute por jogador no local, filtro básico de palavras e `/gm` para staff; só trânsito, sem
persistência; `MSG_Chat*` mapeados do legado.

## 2. Requisitos

### RF-CHT-001 — Sete canais
- **Entrada:** mensagem com canal escolhido.
- **Saída:** entrega aos destinatários do canal.
- **Aceitação:** todo canal listado acima é endereçável; canal desconhecido é recusado.

### RF-CHT-002 — Alcance por canal
- **Entrada:** posição e vínculo do remetente.
- **Saída:** conjunto de destinatários.
- **Aceitação:** local e grito usam raio de cena (o grito com raio ampliado); global atinge todos;
  party e guilda atingem membros; sussurro atinge só o par; GM atinge staff.

### RF-CHT-003 — Mute e filtro
- **Entrada:** lista de mute do jogador e texto da mensagem.
- **Saída:** mensagem entregue ou descartada.
- **Aceitação:** o mute silencia o autor no canal local para quem o bloqueou; o filtro básico
  substitui termos da lista; o filtro não altera o original enviado aos não filtrados.

### RF-CHT-004 — `/gm` para staff
- **Entrada:** comando de staff.
- **Saída:** mensagem no canal GM.
- **Aceitação:** só papel de staff usa o canal; jogador comum recebe recusa.

### RNF-CHT-001 — Sem persistência
- **Critério:** nenhuma mensagem de chat é gravada em banco; a entrega é fire-and-forget.

## 3. Dados

Nenhuma tabela nova. A lista de mute é estado do jogador; a lista de termos do filtro vive no
conteúdo.

## 4. Fio e payloads

`MSG_Chat*` do cliente 7662, com offsets do legado por ora. O canal e o texto viajam no payload; o
servidor decide o alcance e nunca confia no destinatário informado pelo cliente.

## 5. Pendente de captura (`H`)

- Offsets dos `MSG_Chat*` e o limite de tamanho aceito pelo cliente 7662.
- Lista de termos do filtro, que é conteúdo e não regra.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-10`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de roteamento por canal, de mute e de recusa do `/gm` para jogador comum.
