---
name: manter-adr
description: Cria, revisa, supersede e mantém ADRs do WYD com decisão aprovada, alternativas, consequências e como verificar. Use ao propor decisão estrutural, revisar ADR existente, atualizar índice ou detectar decisão sem registro.
---

# Manter ADR

ADR registra decisão **tomada e aprovada**, não ideia, prática ou hipótese. Sem "sim" do dono, é
proposta.

## Quando usar

- Decisão de fronteira, contrato, tecnologia, persistência ou operação.
- Revisão de ADR aceito contra o código atual.
- Índice de ADR desatualizado ou decisão duplicada.

## Quando não usar

- Regra de negócio ou schema: pertence a `specs/`/dicionário.
- Prática geral já documentada em norma: não vira ADR.
- Decisão ainda em aberto: registre a pergunta e o dono.

## Passos

1. Confirme decisão, dono, data e alternativas descartadas. Sem aprovação, pare.
2. Escolha o ID do sistema (`ADR-<SISTEMA>-NNNN`) e verifique que não existe.
3. Use o template do índice de ADR; escreva contexto, decisão, alternativas, consequências e **como
   verificar**.
4. Registre o que a decisão não cobre e o custo de reverter.
5. Atualize o índice de ADRs e a lacuna/decisão correspondente com data e evidência.
6. Se substituir um ADR, remova o antigo do índice e da árvore; a decisão vigente fica só no novo.
7. Rode o build estrito da documentação (`make doc-build`) e confira links/âncoras.

## Como verificar

| Alegação | Prova |
|---|---|
| decisão foi aprovada | issue/comentário do dono com data |
| ADR está no índice | linha no índice com ID, status, sistema e arquivo |
| "como verificar" é executável | comando, arquivo ou teste nomeado |
| não há duplicata | busca por ID e assunto no índice |
| links resolvem | `make doc-build` verde |

## Quando parar e perguntar

- O dono não aprovou ou há duas alternativas sem escolha.
- A decisão muda contrato entre sistemas.
- O ADR existente é citado por código/teste e a substituição exige migração.

## Armadilhas

- Escrever ADR para toda escolha pequena.
- Manter ADR substituído na árvore ou no índice.
- "Como verificar" genérico ("rodar testes").
- Criar ADR sem atualizar índice e decisão dona.
