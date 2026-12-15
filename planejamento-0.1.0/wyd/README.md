# Manual de WYD (Kersef) — índice

Documentação **de domínio** do jogo: o que cada sistema é, como funciona passo a passo, o que
o jogador precisa e o que o servidor precisa implementar. Não é código: é o contrato que o
código tem de cumprir.

## Como este manual está organizado

| Documento | Responde |
|---|---|
| `lore.md` | história completa: criação, cinco deuses, guerra celestial, queda de Armia, Arch, reinos, cronologia |
| `classes.md` | 4 classes, 12 linhagens, skills 9ª a 12ª por linhagem, regras de Arch |
| `skills.md` | mecânica de pontos e maestria, custos, reset, o que o servidor valida |
| `progressao.md` | Mortal → God → Arch → Subcelestial → God2 → Nightmare; pontos por nível; **prêmios de nível reais** |
| `itens.md` | grades N/M/A/Le/Anct, **uso de cada consumível**, armas com stats, sets por classe |
| `sistemas/refino.md` | +0 a +15, Anct, celestial, God2, repleção, imbue — com taxa e falha |
| `sistemas/drops.md` | algoritmo do drop, configuração, onde farmar por nível, o que cai onde |
| `sistemas/guerras.md` | cidade, Noatun, reinos, torres, PK/chaos, máquina de estado |
| `sistemas/mundo.md` | cidades e NPCs, teleportes, **as 52 regiões**, dungeons, zonas |
| `sistemas/quests.md` | story line, Kefra, **Pista de Runas sala por sala**, Arch, destraves |
| `sistemas/eventos.md` | evento de drop, Kefra, invasões, calendário, sazonais |
| `sistemas/ameacas.md` | catálogo B1–B17 + §6 do `wyd2.md`, com estado real no Rust, teste/aberto e decisão pendente |
| `canais-e-cidadania.md` | **servidor × canal**, cidadania (Kibita, bônus, `/getout`), canal verde/novato e guildas donas de cidade por canal |
| `fontes.md` | **de onde vem cada afirmação** e onde cada site engana |
| `referencia-externa-2026-11.md` | pesquisa de 2026-11-09: fontes, confirmações, lacunas e perguntas abertas |
| `ongame-guia.md` | guia do WYD2 distribuído pela Ongame: o que é oficial e o que é prática de servidor privado |

Os logs de pesquisa datados (`pesquisa-wyd2-missao-fase1`…`fase7`, `pesquisa-internet-2026-11-10` e
`pesquisa-campo-de-treinamento-2026-11-10/11`) foram removidos em 2026-12-14: eram diário de missão,
não manual, e ficaram vencidos quando a série do banco e o cliente mudaram. O que sobreviveu deles
está nas páginas acima. Registro em [`../LIMPEZA-2026-12-14.md`](../LIMPEZA-2026-12-14.md).

## Confiança

| Marca | Significado |
|---|---|
| **CONFIRMADO** | duas fontes independentes, ou fonte oficial + evidência no repositório |
| **UNVERIFIED** | uma fonte só ou texto ambíguo — **nunca** vira regra de código (invariante 5 do `AGENTS.md`) |
| **E** | dado do próprio repositório (seed/migração/cliente 7662) — prevalece sobre qualquer site |

Detalhamento dos níveis A–E em `fontes.md`.

## Estado do dado no banco

O schema real é o de `crates/wyd-db/migrations/` e o catálogo de tabelas é de
[`../wyd-db/ddl-confirmado.md`](../wyd-db/ddl-confirmado.md) e
[`dicionario-dados/`](../../wyd-docs/docs/sistemas/wyd-db/dicionario-dados/index.md). Este manual não é dono de
contagem de migration nem de tabela: linha de seed muda com a série nova.

Números que este manual usa e que **só existem** no nosso dado: prêmios de nível por classe
(`progressao.md`), as 52 regiões (`sistemas/mundo.md`), `statsapphire = 30`, `maxNightmare = 3`,
`GTorreHour = 22`, `RVRHour = 23`, `BRHour = 19`, `partydif = 200`.

## Regra de ouro

1. **Nada aqui autoriza ler arquivo em runtime.** A fonte canônica é o PostgreSQL (ADR-0009).
2. **Mecânica é estável; número não é.** Taxa de servidor privado não vira regra.
3. **Lacuna é informação.** Onde não há prova, o manual diz "UNVERIFIED" em vez de inventar —
   e o portal deve exibir "não classificado" em vez de rótulo falso.

## O que este manual **não** cobre (de propósito)

- **Cliente** (formato de `.dat`, pacotes, renderização): `docs/cliente/`.
- **Protocolo** (HEADER, checksum, catálogo de opcode): `docs/arquitetura/protocolo.md`.
- **Banco** (DDL, CHECKs, proveniência): `docs/arquitetura/modelo-banco.md`.
- **Portal** (BFF, telas): `wyd-portal/README.md`.

## Próximos aprofundamentos

| Tema | O que falta |
|---|---|
| Fórmula de dano | ordem de aplicação (defesa, absorção, crítico, perfuração) — FASE-10 |
| Curva de EXP | não publicada; exige extração do binário |
| Taxa de drop por item | idem |
| Texto de diálogo | não publicado em nenhuma fonte |
| Catálogo de 151 skills × classe | mapeamento por nome confirmado (12 feitos) |
