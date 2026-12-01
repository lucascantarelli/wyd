---
name: avaliar-qualidade-de-codigo
description: Avalia complexidade, duplicação, código morto, code smells e oportunidades de refatoração em um diff ou módulo do WYD. Use quando a issue pedir revisão de qualidade, quando um arquivo ficar difícil de testar ou quando o revisor suspeitar de complexidade, duplicação ou refatoração sem prova.
---

# Avaliar qualidade de código

Qualidade aqui é o que o compilador não prova: custo de entender, testar e mudar. O veredito aponta
arquivo e linha, não "código ruim".

## Quando usar

- Revisão de PR com lógica nova, muitos ramos ou arquivo que cresceu.
- Issue de refatoração sem mudança de comportamento.
- Suspeita de duplicação, dead code, função longa ou acoplamento acidental.

## Quando não usar

- Regra de negócio, segurança ou contrato: use a skill dona do critério.
- Formatação que o `fmt`/`ruff` já resolve: corrija, não faça relatório.

## Entrada

- Diff ou arquivos alterados, comportamento esperado e testes existentes.
- Comando de lint/teste do crate ou sistema.

## Passos

1. Leia o comportamento e o teste antes do estilo. Sem isso, "simplificar" pode remover uma regra.
2. Meça o que for objetivo: tamanho da função, aninhamento, número de ramos, duplicação e uso de
   `unwrap`/`panic`/código morto. Use `cargo clippy`, `ruff check` ou o lint do sistema.
3. Classifique cada achado: **bloqueia** (risco de defeito ou teste impossível), **melhora** (custo de
   manutenção) ou **observação** (preferência sem impacto).
4. Para cada achado, proponha a menor refatoração que preserve o comportamento e diga qual teste a
   prova.
5. Se a refatoração mudar contrato, pare: é issue de arquitetura, não de qualidade.
6. Registre o que não foi medido (ex.: complexidade de fluxo sem ferramenta no crate).

## Como verificar

| Alegação | Prova |
|---|---|
| o comportamento não mudou | teste existente antes/depois, ou teste novo que falha sem a mudança |
| o código ficou mais simples | lint, contagem de ramos/duplicação ou diff legível |
| não há dead code | compilador/lint sem aviso e busca por chamadas |
| a refatoração é segura | `cargo test`/`pytest`/`make gate-fast` verde |

## Quando parar e perguntar

- A simplificação exige mudar API pública, schema ou fronteira.
- O arquivo é legado em `deprecated/` ou não tem teste que permita refatorar.
- O ganho é subjetivo e não há critério combinado.

## Armadilhas

- Refatorar e corrigir comportamento no mesmo PR.
- Trocar duplicação por abstração que esconde dependências.
- Declarar "mais limpo" sem teste ou medida.
- Aceitar `#[allow]`, `# noqa` ou `unwrap` novo para calar o lint.
