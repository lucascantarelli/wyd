# Decisões de aceite dos oito planos

> Pergunta: "quais perguntas o dono precisa responder para tirar os oito planos de `aceito com ressalva` e liberar a fase `0` de cada sistema?"
> Público: donos dos oito sistemas, produto, QA e arquitetura
> Dono: arquitetura (registro) — cada decisão é do dono citado no item correspondente da §6.1
> Base: [`checklist-aceite-donos.md`](checklist-aceite-donos.md) §1 e §6.1; [`revisao-dos-oito-planos.md`](revisao-dos-oito-planos.md) §2; [`medicao-de-cobertura-dos-oito.md`](medicao-de-cobertura-dos-oito.md) §5; [`matriz-de-contratos-entre-os-oito-planos.md`](matriz-de-contratos-entre-os-oito-planos.md); planos de referência [db](wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md), [admin](wyd-admin/docs/planos/reorganizacao-em-camadas.md) e [portal](wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-14

**Estado:** 20 respondidas (2026-12-14). As `Q1`–`Q17` estão no [`checklist`](checklist-aceite-donos.md)
§3.2; as `Q18`–`Q20`, na §6 deste arquivo. Nenhuma opção foi aplicada em plano dono e nenhum aceite foi
marcado. As respostas também estão no `lacunas.md` de cada sistema.

## 0. Como usar e como as perguntas foram contadas

Cada pergunta tem: opções concretas, o efeito de cada uma, a recomendação e a base. A coluna **base**
diz de onde a opção vem. Quando a documentação de referência já responde o mesmo ponto, a opção cita
o documento. Quando não há base, a linha diz **proposta nova**; o estado de cada pergunta está no fim
dela.

A §6.1 tem 12 itens. O item 5 (metas e níveis de teste) tem seis divergências (`D1`–`D6`), e cada uma
virou pergunta própria. A conta:

| Item da §6.1 | Perguntas | Quantas |
|---|---|---|
| 1 leitura e aceite | `Q1` | 1 |
| 2 camadas e dependências | `Q2` | 1 |
| 3 fases e critério de saída | `Q3` | 1 |
| 4 matriz de auditoria | `Q4` | 1 |
| 5 metas e níveis de teste | `Q5`–`Q10` (D1–D6) | 6 |
| 6 teto de 300 linhas | `Q11` | 1 |
| 7 §7 de ambiente | `Q12` | 1 |
| 8 citações do `GAP_INVENTORY` | `Q13` | 1 |
| 9 decisão gravada no dono | `Q14` | 1 |
| 10 `wyd-server` ≠ `wyd-admin` | `Q15` | 1 |
| 11 UI é do launcher | `Q16` | 1 |
| 12 regra de fecho | `Q17` | 1 |
| **total** | | **17** |

As `Q18`–`Q20` nasceram depois, na §6, e não entram nesta conta.

## 1. Leitura, estrutura e fase

### Q1 — O plano de cada sistema foi lido e aceito

**Pergunta.** O dono leu o plano do sistema e o aceita como está?

**Base.** O `wyd-db` fechou por aceite explícito do dono, sistema por sistema (`wyd-db` §12).

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | O dono lê e marca a §1 e a §6 do sistema que leu | o aceite fica datado e rastreável; um sistema pode fechar antes dos outros |
| B | O dono aceita os oito de uma vez | rápido, mas um erro em um plano contamina os oito |
| C | Arquitetura revisa e o dono assina depois | mais uma rodada de leitura; o dono não lê o próprio plano |

**Recomendada: A.** Foi o modelo do `wyd-db` e permite fechar sistema por sistema sem esperar os
outros. **Estado: respondida em 2026-12-14 — opção A (por sistema).**

### Q2 — Camadas, limites e direção das dependências

**Pergunta.** As camadas e a direção das dependências de cada plano ficam como estão?

**Base.** Os planos de `wyd-db`, `wyd-admin` e `wyd-portal` usam a mesma divisão
(`dominio` → `aplicacao` → `adaptadores` → `bootstrap`) e foram aceitos assim.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Confirma as camadas dos oito como escritas | mantém a mesma arquitetura dos três planos de referência |
| B | Confirma, mas reabre a fronteira de `wyd-core` e `wyd-server` na `R4` | adia o aceite desses dois até a composição estar provada |
| C | Pede uma revisão de camadas antes do aceite | custa uma rodada nova e não muda o código hoje |

**Recomendada: A.** A divisão já é a dos três planos aceitos; reabrir um crate cria exceção sem
motivo. **Estado: respondida em 2026-12-14 — opção A.**

### Q3 — Fases e critério de saída

**Pergunta.** As fases de cada plano (`C0`–`C6`, `N0`–`N5`, `P0`–`P5`, `R0`–`R7`, `S0`–`S5`,
`B0`–`B6`, `L0`–`L6`, `U0`–`U6`) e o critério de saída ficam como estão?

**Base.** O `wyd-admin` e o `wyd-portal` fecharam as fases por critério observável ("teste verde",
"guarda reprova por nome de módulo").

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Confirma as fases e o critério como escritos | a fase `0` pode começar sem nova análise |
| B | Confirma em ordem sequencial, um sistema por vez | menos trabalho paralelo; a fila fica longa |
| C | Pede critério mais forte, com prova de execução em cada fase | mais confiança, mais custo por fase |

**Recomendada: A.** O critério já é observável e o `C5` do core foi reduzido ao loop. **Estado: respondida em 2026-12-14 — opção A.**

### Q4 — Matriz de auditoria 8×8

**Pergunta.** A matriz da revisão §2 vale como prova, célula a célula, ou basta uma matriz reduzida
com justificativa?

**Base.** **Proposta nova.** Os três planos de referência não têm matriz 8×8; eles usam checklist de
aceite e gate.

| Opção | O que acontece | Efeito |
|---|---|---|
| A | Cada uma das 64 células recebe âncora e justificativa de e2e | prova máxima; 64 leituras para o dono conferir |
| B (recomendada) | Matriz reduzida declarada: uma linha por sistema, uma coluna por elemento, e a célula agrupada cita as seções que a sustentam | mesma cobertura com 8 leituras; o detalhe fica na revisão §2 |
| C | Uma página por sistema, com os oito elementos listados e link | leitura fácil por dono; perde a visão dos oito lado a lado |

**Recomendada: B.** A revisão §2 já tem as 64 células preenchidas; agrupar reduz a leitura sem
perder âncora. **Estado: respondida em 2026-12-14 — opção B (matriz reduzida declarada).**

## 2. Metas e níveis de teste (as seis divergências)

### Q5 — D1: meta de 90% do `wyd-sim` contra piso de 85% do CI

**Pergunta.** O piso do `wyd-sim` no CI sobe para 90% ou a meta do plano desce para 85%?

**Base.** O piso de 85% vem do `wyd-db` (§9 do plano de testes). A meta de 90% é escolha do plano do
`wyd-sim`, sem precedente nos três planos de referência. **Metade proposta nova.**

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Piso do CI sobe para 90% | cumpre a meta do plano; exige teste novo antes de o job passar |
| B | Meta do plano desce para 85% | alinha com o `wyd-db`; perde ambição no crate mais puro |
| C | Mantém os dois e declara a diferença | nada muda; o número do plano continua sem cobrança |

**Recomendada: A.** O `wyd-sim` é puro e já exige 100% das funções públicas; 90% é alcançável e a
meta foi escrita com motivo. **Estado: respondida em 2026-12-14 — opção A (piso do CI sobe para 90%).**

### Q6 — D2: meta de 80% do `wyd-bots` contra piso de 85% do CI

**Pergunta.** O piso do `wyd-bots` desce para 80% ou a meta do plano sobe para 85%?

**Base.** Proposta nova: nenhum plano de referência mede um crate de sonda.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Piso do CI desce para 80% | casa com a meta; reconhece que o bots é sonda, não regra |
| B | Meta sobe para 85% | mantém o padrão dos outros crates; exige teste de relatório e cenário |
| C | Mantém os dois e declara a diferença | o job segue mais rígido que o plano |

**Recomendada: A.** O bots prova processo, não regra de jogo; cobrar 85% nele paga teste de estrutura.
**Estado: respondida em 2026-12-14 — opção A (piso do CI desce para 80%).**

### Q7 — D3: `wyd-protocol` sem entrada na matriz de cobertura

**Pergunta.** O `wyd-protocol` ganha entrada no CI de cobertura, com qual recorte?

**Base.** As entradas de `wyd-db` e `wyd-admin` são o padrão (`_cobertura.yml`). A exclusão do gerado
está no plano do protocolo §6.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Entrada com `--ignore-filename-regex 'generated'` e piso de 85% | mede o código escrito à mão, como o plano pede |
| B | Entrada sem exclusão, piso de 85% | a tabela gerada de 1.488 linhas entra na conta e distorce o número |
| C | Sem entrada; a meta fica só no texto | custo zero; a meta de 85% não é medida |

**Recomendada: A.** É o comando que o próprio plano manda usar e separa o gerado do manual.
**Estado: respondida em 2026-12-14 — opção A (entrada com o gerado fora).**

### Q8 — D4: `wyd-launcher-ui` sem entrada na matriz de cobertura

**Pergunta.** A UI do launcher ganha entrada no CI, com qual recorte?

**Base.** Proposta nova: nenhum plano de referência mede UI Tauri. O recorte de "sem WebView" está no
plano da UI §6.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Entrada com recorte de estado, comando e erro, sem WebView, piso de 70% | mede o que tem teste hoje; a janela continua no smoke |
| B | Entrada com tudo, piso de 70% | puxa o denominador para código que só o smoke cobre |
| C | Sem entrada; fica só o smoke Windows | custo zero agora; a meta de 70% não tem número |

**Recomendada: A.** O plano já diz que a página estática fica fora da meta; a entrada segue o plano.
**Estado: respondida em 2026-12-14 — opção A (entrada sem WebView).**

### Q9 — D5: nenhum crate aplica piso de ramo

**Pergunta.** Como as metas de ramo (80%, 85%, 75%) passam a ser verificadas?

**Base.** Proposta nova: o `wyd-db` mede linha, não ramo, e nenhum plano de referência tem piso de
ramo.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Um passo lê `BRF`/`BRH` do `lcov.info` que o job já publica e falha abaixo da meta | cumpre as metas escritas; um passo novo por crate |
| B | Troca a meta de ramo por meta de região | mais simples de medir; muda o número publicado nos planos |
| C | Remove a meta de ramo dos planos | nada a medir; perde a promessa de caminho coberto |

**Recomendada: A.** O `lcov.info` já é publicado; o passo usa o dado que existe. **Estado: respondida em 2026-12-14 — opção A (piso de ramo pelo `lcov.info`).**

### Q10 — D6: `tests/` entra no denominador em `core`, `net` e `sim`

**Pergunta.** O código de teste sai da conta da cobertura, como no `wyd-db`?

**Base.** O `wyd-db` aplica `--ignore-filename-regex '(^|[\\/])(bin|tests)[\\/]'` no passo do
relatório (§9 do plano de testes). É a única referência com o recorte.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Aplica a mesma regex nos três crates, no relatório | o número passa a medir produção; pode cair no primeiro run |
| B | Mantém `--all-targets` sem exclusão | nada muda; teste novo "sobe" a cobertura |
| C | Aplica só em `core` | corrige o pior caso; `net` e `sim` seguem diferentes |

**Recomendada: A.** É a regra já provada no `wyd-db` e iguala os oito crates. **Estado: respondida em 2026-12-14 — opção A (`tests/` fora do denominador).**

## 3. Arquivo, ambiente e citações

### Q11 — Teto de 300 linhas e os arquivos acima dele

**Pergunta.** O teto de 300 linhas vale como está, e o que acontece com os arquivos acima dele? A
medição de 2026-12-14 conta 12 em `src/`: 11 escritos à mão e 1 gerado.

**Base.** O `wyd-admin` e o `wyd-portal` dizem "módulo acima de 300 linhas reprova na revisão; o alvo
é 150" e criam guarda que reprova por nome de módulo (`P6`).

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Teto 300, alvo 150, guarda que lista o módulo acima do teto, e cada arquivo escrito à mão vira dívida nomeada por fase | segue o padrão dos planos aceitos; a dívida fica visível |
| B | Teto 300 sem guarda | menos trabalho; a dívida volta sem aviso |
| C | Teto 300 com exceção para os arquivos atuais | congela o tamanho atual; o teto deixa de valer na prática |

**Recomendada: A.** É a regra dos dois planos de referência, com a guarda que já existe lá.
**Estado: respondida em 2026-12-14 — opção A (guarda e dívida por fase).**

### Q12 — §7 de ambiente e as 11 linhas do `.env.example`

**Pergunta.** As 18 chaves do `wyd-server` ficam documentadas onde, e quem escreve as 11 linhas que
faltam?

**Base.** O `wyd-db` e o `wyd-admin` documentam ambiente no plano e no `.env.example`; a regra "a
chave é do processo que a lê, a linha é do `wyd-ops`" já está na matriz de contratos §2.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | As 18 linhas entram no `.env.example` com uso, formato e onde, escritas pelo `wyd-ops` | fecha a lacuna e o deploy fica conferível |
| B | Só o plano §7 documenta; o `.env.example` fica como está | nada muda; a divergência volta na primeira subida |
| C | Gerar o `.env.example` a partir do código | some a divergência; exige ferramenta nova no gate |

**Recomendada: A.** É a decisão já tomada para as 11 chaves e a regra da matriz. **Estado: respondida em 2026-12-14 — opção A (18 linhas no `.env.example`, escritas pelo `wyd-ops`).**

### Q13 — Citações do `GAP_INVENTORY`

**Pergunta.** Como os planos citam o `GAP_INVENTORY`?

**Base.** Os planos citam por seção e número de item ("Próximos passos medidos" 3 e 5), porque o
inventário não usa IDs `GAP-*`.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Mantém seção e número, com data da leitura | nada quebra quando o inventário muda de ordem apenas |
| B | Cria IDs `GAP-*` no inventário e cita por ID | citação estável; exige editar o inventário |
| C | Remove a citação e remete ao inventário inteiro | menos manutenção; a referência fica vaga |

**Recomendada: A.** É o formato atual e não exige mudar o inventário. **Estado: respondida em 2026-12-14 — opção A (seção e item, com data).**

## 4. Fronteiras e regra de fecho

### Q14 — Onde a decisão fica gravada

**Pergunta.** Depois de responder, onde cada escolha é registrada?

**Base.** `AGENTS.md` §3 diz que a decisão mora no `lacunas.md` do sistema ou no documento dono.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | A escolha entra no `lacunas.md` do sistema e a §3.1 do checklist aponta para ela | um dono por decisão, como a regra pede |
| B | Tudo fica na §3.1 do checklist | leitura única; o `lacunas.md` do sistema fica sem registro |
| C | Nos dois lugares, com o mesmo texto | fácil de achar; dois lugares podem divergir |

**Recomendada: A.** Respeita a regra de dono único e mantém o checklist como índice. **Estado: respondida em 2026-12-14 — opção A (`lacunas.md` do sistema, checklist como índice).**

### Q15 — `wyd-server` não é `wyd-admin`

**Pergunta.** A distinção entre `wyd-server` e `wyd-admin` precisa de reforço na documentação?

**Base.** A distinção está no `status-planejamento.md` §3.1 e na matriz de contratos.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Mantém como está, com a frase no §1 do plano do server | nada muda; a distinção já está escrita |
| B | Acrescenta um parágrafo de fronteira no plano do server | mais visível; duplica o que o status já diz |
| C | Cria página de fronteira dos dois processos | prova formal; mais uma página para manter |

**Recomendada: A.** A fronteira já está escrita em dois lugares e o dono só precisa confirmar.
**Estado: respondida em 2026-12-14 — opção A (manter como está).**

### Q16 — `wyd-launcher-ui` é a UI do `wyd-launcher`

**Pergunta.** A UI continua tratada como parte do launcher, sem sistema próprio?

**Base.** Decisão registrada no `status-planejamento.md` §3.1 e no plano da UI.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Confirma a UI como parte do launcher | mantém uma pasta, um plano e um dono |
| B | Abre sistema `wyd-launcher-ui` | separa o dono; exige pasta, dashboard e censo novos |
| C | Move o plano da UI para dentro do plano do launcher | um plano só; fica um arquivo maior |

**Recomendada: A.** É a fronteira atual e não cria sistema novo sem motivo. **Estado: respondida em 2026-12-14 — opção A (UI segue no launcher).**

### Q17 — Regra de fecho: o aceite roda o gate?

**Pergunta.** O aceite de um plano exige gate verde ou é ato documental?

**Base.** O plano do `wyd-db` diz que "o aceite pressupõe gate verde". A missão desta rodada diz
"não executar o gate". As duas coisas divergem.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Aceite documental; o gate roda na fase `0` do sistema | segue a regra desta rodada; o gate fica para a execução |
| B | Gate verde antes do aceite, como no `wyd-db` | prova mais; contraria a regra desta rodada |
| C | Gate só no primeiro PR da fase `0` | meio-termo; o aceite não espera, a execução sim |

**Recomendada: A.** É a regra que a missão fixou e a única que não exige rodar o gate agora.
**Estado: respondida em 2026-12-14 — opção A (aceite documental; gate na fase `0`).**

As duas regras, o conflito e o efeito em cada um dos oito sistemas estão em
[`gate-e-aceite-dos-oito-planos.md`](gate-e-aceite-dos-oito-planos.md).

## 5. O que este registro não faz

- Não aceita nada. As 20 perguntas têm resposta; a §1 do checklist continua sem marca e a §6 continua
  `aceito com ressalva`.
- Não marca aceite. A §1 do checklist continua com 0 caixas e a §6 continua `aceito com ressalva`.
- Não altera plano dono. As opções citam o que o plano já diz; nenhuma escolha foi escrita nele.
- Não mede nada. Os números de cobertura citados vêm do workflow e dos planos, não de um run.

## 6. Perguntas da auditoria, respondidas (2026-12-14)

Três escolhas que a `Q11` deixou em aberto e que a auditoria do mesmo dia encontrou. As três foram
respondidas em 2026-12-14, todas em A; nada foi escrito nos planos.

### Q18 — O alvo de 150 linhas, que nenhum plano cita

**Pergunta.** A `Q11` = A fixa "teto 300, alvo 150". Os oito planos falam só em 300. O alvo de 150
entra no texto dos planos?

**Base.** `wyd-admin` e `wyd-portal` dizem "o alvo é 150" na regra de arquivo. Medição de 2026-12-14:
nos oito crates, nenhum arquivo de `src/` de core, net, sim e bots passa de 235, 236, 181 e 173 linhas.

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Alvo de 150 como meta de leitura na §3.1 de cada plano, sem reprovar arquivo | texto igual ao dos dois planos aceitos; custo: como não reprova, o alvo não cobra nada |
| B | Tirar o alvo de 150 e manter só o teto de 300 | regra menor; custo: os oito planos deixam de citar o padrão do `wyd-admin` |
| C | Alvo de 150 só para arquivo novo, com isenção para os existentes | cobra o alvo onde é barato; custo: duas regras de tamanho e mais uma exceção para explicar |

**Recomendada: A.** É o texto dos dois planos aceitos e não cria reprovação nova.
**Estado: respondida em 2026-12-14 — opção A (alvo de 150 como meta de leitura).**

### Q19 — A guarda de tamanho que reprova por nome de módulo

**Pergunta.** A `Q11` = A pede guarda que lista o módulo acima do teto. As fases de guarda dos oito
planos (core `C6`, net `N5`, protocol `P5`, server `R7`, sim `S5`, bots `B6`, launcher `L6`, UI `U6`)
só testam importação e atualizam documento. Onde a guarda de 300 linhas entra?

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Teste na fase de guarda de cada plano: lista o módulo acima de 300 e reprova pelo nome | cumpre a `Q11`; custo: oito planos ganham um teste novo e o gerado do protocol precisa de dispensa explícita |
| B | A checagem fica no gate do `wyd-ops`, fora destes planos | um lugar só para a regra; custo: depende do backlog de outro sistema e a fase `0` fica sem prova |
| C | Revisão manual, sem teste automático | nada a escrever; custo: a regra volta a depender de memória e quebra em silêncio |

**Recomendada: A.** É o que a `Q11` prometeu e cabe na fase que já existe em cada plano.
**Estado: respondida em 2026-12-14 — opção A (teste na fase de guarda de cada plano).**

### Q20 — O arquivo gerado do protocol no teto e na cobertura

**Pergunta.** `wire/generated/opcode_table.rs` tem 1.488 linhas e é produzido por ferramenta. O plano
o trata como exceção declarada ao teto e o deixa fora do denominador de cobertura (`Q7`). A exceção
fica como está?

| Opção | O que acontece | Efeito |
|---|---|---|
| A (recomendada) | Exceção declarada: fora do teto e fora da cobertura | é o estado atual do plano; custo: cada mudança no gerador exige reconferir a dispensa |
| B | O teto vale também para o gerado | uma regra só de tamanho; custo: dividir a geração em arquivos e mudar a ferramenta |
| C | Exceção só no teto, contando o gerado na cobertura | teto preservado e número mais completo; custo: 1.488 linhas geradas dominam o denominador e o número deixa de dizer algo sobre o codec |

**Recomendada: A.** É o que o plano e a `Q7` já fazem, e não mistura gerado com escrito à mão.
**Estado: respondida em 2026-12-14 — opção A (exceção declarada).**
