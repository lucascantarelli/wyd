---
name: medir-cliente
description: Inventaria e mede um arquivo do cliente 7662 do WYD — tamanho, sha256, contagem de registros e papel — registrando a procedência. Use ao precisar de dado do cliente para seed ou protocolo, ao reconferir contagem declarada, ou ao atualizar o registro do cliente.
---

# Medir cliente

## Quando usar

- Um seed ou uma spec precisa de contagem/valor do cliente 7662.
- Uma contagem declarada no planejamento precisa ser reconferida.

## Pré-requisitos

- Arquivo real do cliente no caminho local informado pelo dono, fora do repositório. A CLI
 `wyd-captura` existe em `wyd-client/tools/`; o diretório local do cliente e seus binários não são
 versionados.
- `planejamento-0.1.0/wyd-client/registro-do-cliente.md` aberto.
- Se o arquivo não estiver disponível, pare: a medição exige o arquivo real, não número inventado.

## Passos

1. **Meça sem abrir o executável em produção**: tamanho e hash do arquivo alvo. Aponte `CLIENTE` para o
 diretório local indicado pelo dono (fora do repositório):

   ```bash
 CLIENTE=<diretorio-local-do-cliente>
   stat -c '%n %s' "$CLIENTE/ItemList.bin"
   sha256sum "$CLIENTE/ItemList.bin"
   ```

2. **Registre a identidade** no `planejamento-0.1.0/wyd-client/registro-do-cliente.md`: caminho
 relativo ao diretório do cliente, papel, bytes e `sha256`.
3. **Conte registros** pela estrutura do arquivo (tamanho ÷ tamanho de registro quando o layout é
   conhecido) e diga qual divisor foi usado.
4. **Não confunda arquivo com tabela**: contagem do arquivo e contagem da entidade podem divergir
   (ex.: `Itemname.bin` tem 3.163 nomes para 3.220 itens). Divergência é dado, não erro a esconder.
5. **Procedência** de conteúdo segue o
 `planejamento-0.1.0/wyd-db/pedido-de-curadoria-dos-seeds.md` §4.

## Como verificar

| Alegação | Prova |
|---|---|
| identidade do arquivo | `sha256sum` igual ao registrado |
| contagem | divisor inteiro e resto declarado |
| origem | caminho e `sha256` na entrega, sem binário no repositório |

## Quando parar e perguntar

- O arquivo muda entre medições (cliente patchado): pare e registre a nova identidade antes de usar.
- O diretório do cliente não está disponível: a captura A1 exige o cliente real e operador; a CLI já
 existe em `wyd-client/tools/`, mas não substitui os arquivos. Não invente caminho.
- A medição exige rodar o cliente (login, servidor): é teste do dono, não do agente.

## Armadilhas

- **Versionar arquivo do cliente** ou print no lugar de tabela; não grave binário no repositório.
- **Citar `wyd-client/files/client/` como pasta existente** — os arquivos do cliente ficam fora do
 git; na árvore só existe `wyd-client/tools/`.
- **Contagem declarada "confirmada"** sem divisão inteira que a sustente.
