> Pergunta: "em que estado está o `wyd-bots` hoje e o que falta para ele rodar como QA de verdade?"
> Público: QA, arquitetura e desenvolvimento do `wyd-bots`
> Dono: equipe do `wyd-bots`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`lacunas.md`](lacunas.md); [`requisitos.md`](docs/specs/requisitos.md); [`proposta-decisoes-bots.md`](docs/proposta-decisoes-bots.md); `crates/wyd-bots/`
> Revisado em: 2027-01-01

**Estado:** execução. As fatias `F1`–`F3` foram entregues em **2026-12-04** (QA de processo, carga e
convivência). O plano de camadas foi aceito em 2026-12-15 e a fase `B0` foi aplicada no mesmo dia:
`environment` virou porta + adaptador local e a matriz de cenários foi publicada; a `B1` foi aplicada
também em 2026-12-15, a `B2` extraiu `modelo/` e `dominio/` puros e a `B3` criou portas, `aplicacao/` e
`bootstrap/` com execução por dublê e falha isolada. A `B4` foi aplicada em 2026-12-16: o cliente CPSock
de login entrou em `porta/cliente_cpsock` + `adaptador/cliente/cpsock`, provado contra o adaptador real
do `wyd-server` em loopback (`tests/cpsock.rs`, aceite e recusa, sem `sleep`), e o formato texto/JSON e
o hash saíram de `reporting` para `adaptador/relatorio/{texto,json}`. A `B5` foi aplicada em 2026-12-16
no contrato disponível: cenários de login e movimento (seleção + `Action`) em
`modelo/cenario`, `aplicacao/{executar_login,executar_movimento}`, `porta/cliente_cpsock` +
`adaptador/cliente/cpsock` e CLI `login`/`movimento` em `bootstrap/jogo`, provados contra o adaptador
real do `wyd-server` em loopback com feliz, recusa e isolamento sem `sleep` (`tests/jogo.rs`);
combate, skill, item, trade, quest, morte e canal ficam `H` em `LBOT-05`. A `B6` foi aplicada em
2026-12-16: `tests/qualidade.rs` + `tests/qualidade/guardas.rs` (4 testes, alvo `qualidade`) guarda importação
entre camadas (inclui `lib.rs`/`main.rs`), dependências/termos por camada (inclui `sqlx`) e o teto de
300 linhas que reprova pelo nome, com prova sintética de 300 aceito/301 reprovado
(`dominio/grande.rs (301 linhas)`). São 79 testes verdes (33 lib, 11 contrato,
12 cpsock, 5 jogo, 18 sistema; 37 `.rs` em `src/` com 2719 linhas, maior `adaptador/cliente/cpsock.rs`
com 281 linhas; 6 `.rs` de teste com 2120 linhas); `tests/jogo.rs` também prova argumento inválido e
credencial ausente da CLI sem expor senha, além do caminho feliz da CLI `login`/`movimento`. A revisão
de 2026-12-17 acrescentou 9 testes no total: 6 de protocolo no cliente CPSock (checksum, tamanho/opcode,
`AlreadyPlaying`, seleção recusada, corpo inválido e tick divergente), 2 de erro de `mover` (login
recusado/opcodes inesperados e corpos inválidos) e 1 da CLI feliz de `login`/`movimento` (68 ao fim
da revisão de 2026-12-17). O plano `B0`–`B6` está concluído e não há próximo
item desbloqueado no `wyd-bots`; `LBOT-05` segue `H`, `LBOT-03` segue como medição de jogo e a captura
real segue pendência operacional. Em 2026-12-18 o cliente HTTP foi endurecido com prazos de conexão,
recebimento e total, teto de corpo em streaming e `ErroHttp` tipificado (9 testes novos no cliente
HTTP: 7 em `tests/sistema.rs` e 2 adicionais em `http/testes.rs`), e o cliente CPSock ganhou prazo
total único em `cpsock/prazo.rs`, com 2 testes novos em `tests/cpsock.rs` para resposta em conta-gotas
e atraso entre fases (79 no total); o gateway e os demais clientes HTTP do `wyd-portal` foram
endurecidos na mesma data, e o cliente TCP de controle de `wyd-client/tools` (`responder`) também
foi endurecido em 2026-12-18 (`src/controle.rs`, prazos de conexão, escrita, leitura e total, teto de
resposta e `ErroControle` tipificado); não há próximo candidato registrado da revisão completa. O piso de cobertura do CI não foi alterado nesta fila
(CI intacto). Em 2027-01-01 o operador aceitou o plano de
[`população de bots e IA local`](docs/planos/populacao-de-bots-e-ia.md) (`V` no questionário registrado
na página §2): população híbrida (`admin1` no cliente real e `admin2`..`admin30` em bots CPSock),
override de dev/teste para o limite de rede, contratos de fio de party/trade/guilda/loja
pessoal/crafting/guerras no `wyd-server`, FSM determinística + LLM opcional `qwen3:0.6b` via Ollama
em compose dev/teste; a execução fica nas fases `B7`–`B12`, `S-BOT-0` e `S-BOT-1`, e as lacunas novas
são `LBOT-06`–`LBOT-09` (todas bloqueadas por execução). Nenhum código foi escrito nesta rodada.

## 1. Escopo

Robôs de QA: cenário, bot, ambiente, execução e relatório, sem acoplar o teste ao processo real. O
`wyd-bots` consome o codec do `wyd-protocol` e o servidor do `wyd-server`; não decide regra de jogo.

## 2. O que existe

As medições de módulo, teste e cobertura estão na §2 do
[`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) (`V`, 2026-12-18). Esta página
não repete número.

## 3. Decisões do dono (2026-12-14)

| Decisão | Como fica |
|---|---|
| Perfil de carga | 100 bots por runner, em job noturno |
| Primeiro cenário | login |
| Porta de ambiente | `porta/ambiente` + `adaptador/ambiente/local` (`B0`, 2026-12-15) |
| Piso de cobertura | CI desce de 85% para 80% na fase `B4`; ramo em 75% |
| Teto de arquivo | 300 linhas, com guarda |

## 4. O que falta

- **Aceite do plano**: concluído em 2026-12-15 (`checklist-aceite-donos.md` §2); a `B0` já foi executada.
- **Servidor real no Compose** para o cenário de convivência.
- **`B1` feita (2026-12-15):** 29 testes verdes, incluindo relatórios fixos, limites de perfil, servidor
  falso com status variados, falha isolada e despacho dos três cenários; cenários de processo não sorteiam.
- **`B2` feita (2026-12-15):** 37 testes verdes; cenário, passo, expectativa e veredito em `modelo/` e
  `dominio/` puros, avaliação separada de execução; domínio compila sem rede; helper HTTP interno
  compartilhado pelos três bots.
- **`B3` feita (2026-12-15):** 37 testes verdes (19 lib, 7 contrato, 11 sistema); `porta/{ambiente,cliente_jogo,relogio,saida_relatorio}`,
  `adaptador/cliente/http` e `aplicacao/{executar_cenario,executar_carga,executar_convivencia}` criados;
  `bootstrap/{configuracao,processo}` lê `WYD_BOTS_*` e compõe as portas; `main.rs` ficou fino; dublês de
  cliente/relógio provam execução sem socket e falha de um bot sem derrubar o lote; módulos antigos removidos.
- **`B4` feita (2026-12-16):** 42 testes verdes (22 lib, 7 contrato, 2 cpsock, 11 sistema); cliente
  CPSock de login (com `wyd-protocol` e sem `HEADER` à mão), servidor real em loopback e relatório
  texto/JSON em adaptadores; `reporting` ficou com dados e aprovação. O piso de 80% no CI não foi
  alterado nesta fila (CI intacto).
- **`B5` feita (2026-12-16) no contrato disponível:** no marco da B5, 53 testes verdes (31 lib, 7 contrato, 2 cpsock,
  2 jogo, 11 sistema); cenários `login` e `movimento` com feliz, recusa e isolamento contra o CPSock
  real do `wyd-server` em loopback, sem `sleep`; relatórios texto sem conta/senha; combate, skill,
  item, trade, quest, morte e canal ficam `H` (`LBOT-05`) porque o servidor ainda não oferece contrato
  de fio para essas famílias.
- **`B6` feita (2026-12-16):** no marco da B6, 59 testes verdes (31 lib, 11 contrato, 2 cpsock, 4 jogo, 11 sistema),
  6 `.rs` de teste (1422 linhas) e `cargo doc --no-deps` verde; `tests/qualidade/guardas.rs` guarda
  importação entre camadas, dependências/termos por camada e o teto de 300 linhas que reprova pelo nome
  (`dominio/grande.rs (301 linhas)` na árvore sintética de 300/301); métricas, plano de testes e manual
  (`modulos.md`) atualizados. O plano `B0`–`B6` está concluído e não há próximo item executável no
  `wyd-bots`; o piso de 80% no CI segue pendente fora desta fila (CI intacto).
- **Captura real e fio completo** seguem evidência operacional pendente (`LCLI-03`/`LPRT-03` fechadas
  como decisão de escopo/registro); `LBOT-03` continua bloqueada como medição de jogo e `LBOT-05` segue
  bloqueada para combate, skill, item, trade, quest, morte e canal sem contrato de fio.
- **População de bots e IA (2027-01-01):** plano aceito em
  [`populacao-de-bots-e-ia.md`](docs/planos/populacao-de-bots-e-ia.md) — fases `B7`–`B12` do
  `wyd-bots` e `S-BOT-0`/`S-BOT-1` do `wyd-server`/`wyd-protocol`/`wyd-net`; `LBOT-06` (limite de rede
  configurável), `LBOT-07` (contratos de fio), `LBOT-08` (cliente CPSock de sessão completa) e
  `LBOT-09` (IA local opcional) registradas em [`lacunas.md`](lacunas.md) §2. Execução somente depois
  de issue/fase aprovada; nenhum código escrito nesta rodada.

## 5. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | fonte: camadas, fases `B0`–`B6`, alvos de teste e critério de saída |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão |
| [`requisitos.md`](docs/specs/requisitos.md) | contrato de cenário e de relatório |
| [`proposta-decisoes-bots.md`](docs/proposta-decisoes-bots.md) | registro das decisões `Q-BOT-*` |
| [`populacao-de-bots-e-ia.md`](docs/planos/populacao-de-bots-e-ia.md) | análise de viabilidade, respostas de 2027-01-01, escopo aceito, bloqueios, resoluções, terceiros, IA local e fases `B7`–`B12`/`S-BOT-0`/`S-BOT-1` |
| [`b7-sessao-cpsock.md`](docs/planos/b7-sessao-cpsock.md) | plano executável de `B7` em fatias `B7.1`–`B7.6`, com ordem, testes em loopback e critérios de aceite |
| [`modulos.md`](../../wyd-docs/docs/sistemas/wyd-bots/modulos.md) | módulos e manual de uso da CLI |

## 6. Como verificar

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test -p wyd-bots                        # 79 testes: lib, contrato, cpsock, jogo e sistema
cargo doc --no-deps
make doc-build                                # link e âncora do site
git diff --check
```

O registro do que saiu desta árvore em 2026-12-14 está em
o corte documental §8.12.
