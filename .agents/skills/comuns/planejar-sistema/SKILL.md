---
name: planejar-sistema
description: Abre o planejamento de um sistema do WYD que ainda está vazio, definindo fronteira, contrato com outros sistemas, requisitos, arquitetura, plano de teste e roadmap antes de qualquer código. Use quando a pasta em `planejamento-0.1.0/` só tiver `.gitkeep`, quando o time pedir para iniciar um sistema novo ou quando for preciso decidir o que cada sistema consome e fornece.
---

# Planejar sistema

## Quando usar

- O sistema tem pasta em `planejamento-0.1.0/` mas nenhum documento.
- O time pediu para iniciar `wyd-protocol`, `wyd-core`, `wyd-launcher` etc.
- É preciso definir o contrato entre dois sistemas antes de planejar o interior deles.

Não use para escrever página dentro de sistema já aberto (a não ser que seja o único alvo): siga o
molde e o dono que já existem. Pedido vago vira requisito e onda antes de abrir issue — os
procedimentos estão nas seções "Levantar requisito" e "Planejar onda" abaixo.

## Pré-requisitos

- `AGENTS.md` lido, em especial §5 e §6.
- Escopo e dono aprovados pelo time. Sem “sim”, o máximo que se produz é **proposta**.
- Sistema consumidor e fornecedor identificados. Se não estiver claro, pare aqui.
- Molde de referência: `planejamento-0.1.0/wyd-db/` (estrutura, não conteúdo).

## Passos

### 1. Escrever a fronteira em uma página

Responda, em no máximo uma tela:

| Pergunta | Saída |
|---|---|
| O que este sistema faz? | 3–5 linhas, sem adjetivo |
| O que ele **não** faz? | lista, com o dono de cada item |
| Quem consome? | sistema + o que consome |
| O que ele consome? | sistema + contrato (porta, mensagem, arquivo) |
| O que é estado dele? | o que persiste, o que é efêmero |
| O que quebra se ele cair? | efeito no jogador e nos outros sistemas |

Se a resposta depender de decisão não tomada, vira lacuna com ID e dono — não vira suposição no
texto.

### 2. Definir o contrato antes do interior

Para cada troca com outro sistema, registre: mensagem/porta, direção, garantia (ordem, idempotência,
timeout), erro esperado e dono do contrato. Protocolo de fio não se descreve por “o cliente manda”:
o servidor é autoridade.

Contrato sem dono é o defeito que produz duas implementações incompatíveis.

### 3. Criar a árvore mínima

A árvore reservada de cada pasta — quais diretórios existem, com `.gitkeep`, e o que cada um
guarda — tem dono em `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2; esta
skill não recria a árvore. Espelhe o molde aprovado sem copiar texto: pasta que não tem pergunta
própria não é criada — estrutura vazia por simetria é enfeite.

### 4. Escrever requisitos com ID

Um bloco por requisito, com: enunciado, entrada, saída, critério de aceitação verificável, contrato
envolvido e issue que entrega. Regra de cálculo leva exemplo numérico. Sem critério de aceitação não
é requisito, é intenção.

Os prefixos de requisito e a numeração são convenção do sistema dono, registrada em
`wyd-docs/docs/sistemas/<sistema>/convencoes.md` (molde: `wyd-docs/docs/sistemas/wyd-db/convencoes.md`
§Coluna de dono). Não renumere o que já existe.

### 5. Planejar arquitetura e código

- Uma página por unidade de responsabilidade, com “responsabilidade”, “API pública”, “invariantes”,
  “quem depende”, “testes que cobrem” e “risco de alteração”.
- Nada de espelho 1:1 de arquivo `.rs` — exceto módulo que o próprio plano declare implementável
  isoladamente (como `migrate/` e `provision/` no `wyd-db`).
- Árvore de código e de teste vem antes do primeiro arquivo.

### 6. Planejar teste

Defina alvos, o que cada um prova, dado necessário, isolamento e comando. A pirâmide, o limiar de
cobertura, o alvo E2E por sistema e os anti-padrões proibidos têm dono em
`planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §2, §6 e §8; esta skill cita, não
recria o critério.

### 7. Fatiar o roadmap

Uma página por issue, com os campos e o critério de aceite do molde do projeto: modelo de página em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §2 e campos obrigatórios em
`.github/ISSUE_TEMPLATE/` (dono do padrão). Issue sem DoD verificável — comando ou arquivo — não entra.

### 8. Fechar o dashboard

`<sistema>-0.1.0.md` mede, não narra: quantas páginas por pasta, quantas escritas, quantos requisitos,
quantas issues, qual verificação. Número com fonte e data.

## Levantar requisito

Use quando o pedido chega como frase de produto ou a issue não tem critério de aceitação verificável.
Não use para requisito já numerado: ali o trabalho é implementar.

1. **Pergunte em uma rodada curta**: quem usa, o que entra, o que sai, o que acontece no erro, quem
   pode ver e quem pode escrever. Uma pergunta por vez, com opção recomendada.
2. **Escreva o enunciado sem solução**: "o sistema registra X quando Y", não "criar tabela Z".
3. **Numere** com o prefixo do sistema (`RF-DB-nnn`/`RN-DB-nnn`, `RF-CORE-nnn`/…): próximo livre,
   nunca reaproveitado, na página dona do sistema.
4. **Diga onde cai**: tabela(s), porta(s), página e papel que lê/escreve.
5. **Escreva o critério de aceitação como comando ou dado observável** — `SELECT` que devolve linha,
   `INSERT` que devolve `23514`, teste que falha antes e passa depois.
6. **Abra a issue** só depois de o requisito estar aceito pelo dono. Sem dado para o critério, registre
   a lacuna em `<sistema>/lacunas.md`; requisito que muda fronteira ou schema vira ADR.

## Planejar onda

Use quando há várias issues da mesma frente e a ordem entre elas importa (DDL, página, dado medido).
Não use para issue isolada: ela já cabe em `executar-issue`.

1. **Liste os arquivos da onda** com caminho real e estado atual (`existe`/`falta`), do disco.
2. **Declare a dependência** como "A antes de B porque B referencia A"; dependência sem motivo não entra.
3. **Separe o que depende de dado medido** e deixe fora da onda, com o motivo — não empurre seed sem
   medição para fechar contagem.
4. **Escreva o critério de pronto da onda**: um comando único que prova o conjunto (testes, série
   aplicando do zero, build estrito da documentação, censo fechando).
5. **Dimensione**: onda grande se divide por arquivo, não por "fase 2".
6. **Só então abra as issues**, uma por arquivo, citando a onda e o critério. Mudar ordem já aprovada
   em `docs/planos/` é decisão do dono.

## Como verificar

```bash
# toda página tem cabeçalho
grep -rL '^> Pergunta:' planejamento-0.1.0/<sistema>/docs --include='*.md'

# não há código dentro do planejamento
find planejamento-0.1.0/<sistema> -type f \( -name '*.rs' -o -name '*.sql' -o -name '*.ts' \)

# não há ADR sem decisão
ls planejamento-0.1.0/<sistema>/docs/arquitetura/adr/ 2>/dev/null
```

Depois, se o sistema publica no site, rode `make doc-build` sem link quebrado (Zensical com
`strict`).

## Quando parar e perguntar

- Escopo, dono ou contrato não estão aprovados.
- O sistema precisa de tabela nova no `wyd-db` (muda contagem e exige decisão).
- Aparece regra de jogo que pertence a `wyd-sim`/`wyd-core` e não ao sistema em planejamento.
- A estrutura do `wyd-db` não serve e você quer propor outra: proponha, não crie em paralelo.
