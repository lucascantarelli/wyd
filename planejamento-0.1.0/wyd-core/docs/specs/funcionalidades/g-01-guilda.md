# G-01 — Guilda: criação, cargos, fama e saída

> Pergunta: "como a guilda se comporta na `0.1.0` e o que prova cada regra?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-protocol` (fio)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-06`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-06`); nenhum código
existe — esta página vem antes do primeiro `.rs`, como exige a invariante §5.1. O que depende do
cliente 7662 está marcado como `H` e não bloqueia a regra.

## 1. Escopo decidido

O dono respondeu as seis perguntas de escopo em 2026-12-06: as seis operações mínimas, a árvore de
quatro cargos, a fama como efeito de PK e guerra, a inatividade com sucessão e dissolução, o
mapeamento dos `MSG_Guild*` do legado e o reaproveitamento de `game.guild`.

## 2. Requisitos

### RF-GLD-001 — Criar guilda
- **Entrada:** líder fundador sem guilda, nome e insígnia.
- **Saída:** guilda criada, fundador como Líder.
- **Aceitação:** nome único e dentro do limite do legado; fundador não pode estar em outra guilda;
  criação é transacional com o vínculo do fundador.

### RF-GLD-002 — Convidar, entrar e recusar
- **Entrada:** convite de quem tem permissão e aceite do convidado.
- **Saída:** membro com cargo Recruta.
- **Aceitação:** convite só por cargo com permissão; aceite é do convidado; convite expira; pessoa
  em outra guilda não entra.

### RF-GLD-003 — Sair, expulsar e promover
- **Entrada:** comando do membro, do líder ou de cargo superior.
- **Saída:** vínculo removido ou cargo alterado.
- **Aceitação:** sair é livre para quem não é Líder; expulsar exige cargo superior ao alvo; promover
  e rebaixar respeitam a árvore Líder → Vice-líder → Membro → Recruta; o Líder não se expulsa.

### RF-GLD-004 — Fama
- **Entrada:** PK e guerra (G-02, G-03).
- **Saída:** fama da guilda na faixa 0–9999.
- **Aceitação:** fama só muda por evento de PK ou guerra; o efeito é bônus de EXP e de drop para os
  membros; a faixa nunca sai de 0–9999.

### RF-GLD-005 — Inatividade, sucessão e dissolução
- **Entrada:** ausência do líder e dos membros medida pelo servidor.
- **Saída:** vice assume ou guilda é dissolvida.
- **Aceitação:** líder sem acesso por 30 dias → o vice assume; sem membro ativo por 60 dias → a
  guilda é dissolvida e o registro vira histórico.

### RNF-GLD-001 — Um dono por membro
- **Critério:** um personagem pertence a no máximo uma guilda; garantido por constraint, não por
  checagem de aplicação.

## 3. Dados

Reaproveita `game.guild` e estende com fama, cargo e data da última atividade, conforme a decisão
(6) de `LCORE-06`. O vínculo membro↔guilda guarda cargo e entrada; a dissolução preserva o
histórico. A migração nasce depois desta página e antes do código que a usa.

## 4. Fio e payloads

Os `MSG_Guild*` do cliente 7662 são mapeados por offsets do legado por ora; a validação por captura
entra quando a captura A1 existir. O servidor é dono da regra: o payload só transporta a intenção e
o resultado.

## 5. Pendente de captura (`H`)

- Offsets e ordem dos `MSG_Guild*` no cliente 7662.
- Limite de caracteres do nome e da insígnia, se o cliente impuser um menor que o do banco.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-06`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de criar/entrar/sair e teste de sucessão, no alvo de sistema do `wyd-core`.
