---
name: revisar-documentacao
description: Revisa página publicada ou de planejamento no WYD — cabeçalho, dono, evidência, link, navegação, contagem e duplicação — e confere o site montado. Use ao revisar texto técnico, fechar página antes do merge ou corrigir link quebrado, página órfã e número divergente.
---

# Revisar documentação

Documento se revisa contra o molde, o dono e o que o gate consegue provar. Forma errada é bloqueio;
texto sem fonte é bloqueio; opinião de estilo é sugestão. O parecer nomeia a página, o problema, o dono do
valor e a correção.

## Quando usar

- Página nova ou alterada em `wyd-docs/docs/` ou `planejamento-1.0.0/`.
- Link quebrado, página órfã, contagem divergente ou duplicação de fato.
- Site montado: navegação, título, censo e página publicada.
- Antes de declarar uma página revisada.

## Quando não usar

- Auditar o planejamento inteiro, censo e afirmação do sistema: `auditar-planejamento`.
- Escrever a página: `escrever-documentacao`.
- Revisar DDL e schema descritos na página: `revisar-schema`.
- Revisar código que a página descreve: `revisar-codigo`.

## Pré-requisitos

- Molde de página e cabeçalho em `wyd-docs/docs/sistemas/wyd-db/convencoes.md`.
- Dono declarado no cabeçalho e a página do sistema a que ela pertence.
- Gate disponível: `make gate-fast` no ciclo, `make gate` para build e links.

## Passos

1. **Confira o cabeçalho.** Pergunta, público, dono, base e data de revisão; `**Estado:**` logo abaixo.
   Campo ausente ou dono vago reprova antes do conteúdo.
2. **Confira a pergunta do título.** A página responde o que prometeu, sem virar enciclopédia do sistema?
   Seção que não pertence ao dono vira link, não cópia.
3. **Procure afirmação sem fonte.** Fato medido tem comando, arquivo, § ou link; decisão tem dono e data;
   pendência tem lacuna. Número solto é o defeito mais comum.
4. **Confira valor de outro dono.** Contagem de migration, limiar de cobertura, número de sistemas, lista
   de ADR e formato de cabeçalho são citados por link e §, nunca republicados.
5. **Resolva link e navegação.** Link relativo funciona no GitHub e no site; página nova está no mapa da
   pasta e aparece na navegação montada. Página fora do mapa não é alcançável e o gate não avisa.
6. **Cheque duplicação e órfã.** Mesmo fato em dois donos é divergência futura; página que ninguém aponta
   é órfã, mesmo com link interno válido.
7. **Confira o site montado.** `make gate` gera build e links; título legível, sistema certo, sem 404.
   Censo e contagem publicados batem com a fonte medida na data.
8. **Classifique.** Bloqueio: cabeçalho, dono, evidência, link quebrado, número divergente. Sugestão:
   ordem, título, exemplo. Entregue `página | problema | dono | correção`.
9. **Não reescreva o texto inteiro.** Correção mínima no dono; quando o problema é estrutural, proponha a
   divisão da página em vez de reescrever por gosto.
10. **Feche com o gate.** `make gate` verde na árvore revisada; se o build não rodou, diga que a prova é
    parcial.

## Prova por item


<!-- prova-por-item: documentacao -->
| Critério | Norma dona | Prova |
|---|---|---|
| cabeçalho e estado | `wyd-docs/docs/sistemas/wyd-db/convencoes.md` §Cabeçalho de página | `make gate` |
| pergunta e dono | `wyd-docs/docs/sistemas/wyd-db/convencoes.md` §Cabeçalho de página | `make gate` |
| evidência | `wyd-docs/docs/sistemas/wyd-db/convencoes.md` §Marcações de evidência | `make gate` |
| número com fonte | `wyd-docs/docs/sistemas/wyd-db/convencoes.md` §Números | `make gate` |
| valor de outro dono | `wyd-docs/docs/sistemas/wyd-db/convencoes.md` §Coluna de dono | `make gate` |
| link e âncora | `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` §5.2 | `make gate` |
| mapa e navegação | `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` §4 | `make gate` |
| órfã | `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` §7 | `make gate` |
| duplicação | `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` §6 | `make gate` |
| artefato gerado | `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` §1 | `make gate` |
| censo e contagem | `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` §6 | `make gate` |
| publicação | `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` §7 | `make gate` |
| build | `wyd-docs/docs/sistemas/wyd-docs/convencoes.md` §7 | `make gate` |

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `make gate-fast` | forma, caminhos, contagens, links internos | não monta o site |
| `make gate` | build do site e links | exige Docker |
| `documentation-writer` (cloud) | critério de redação | o molde do projeto vence |
| `code_search` | achar o dono real de um valor | leitura |
| GitHub | issue, PR e página publicada | sem push sem pedido |

Contrato completo em `usar-ferramentas`.

## Como verificar

| Alegação | Prova |
|---|---|
| página no padrão | cabeçalho, estado e dono presentes |
| link e build | `make gate` verde |
| página alcançável | entrada no mapa e navegação montada |
| fato com dono | comando, arquivo ou § no trecho |
| sem duplicação | valor de outro dono citado por link |
| contagem correta | fonte medida na data, não número copiado |

## Quando parar e perguntar

- Dois documentos publicam o mesmo valor: decidir o dono é do dono do sistema.
- A correção exige mover pasta, criar sistema ou mudar navegação.
- O texto depende de decisão ainda aberta.
- O número não existe medido.

## Armadilhas

- **Aprovar pelo visual** sem conferir dono e fonte.
- **Link relativo que só abre no GitHub.**
- **Página órfã** com links internos válidos: o gate não acusa.
- **Contagem copiada** de outro documento e já vencida.
- **Reescrever a página inteira** quando o defeito era um parágrafo.
