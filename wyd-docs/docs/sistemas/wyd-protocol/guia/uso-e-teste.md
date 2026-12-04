> Pergunta: "como executo o `wyd-protocol` hoje, como uso o codec quando existir e como provo uma família de bytes?"
> Público: Desenvolvedor do `wyd-protocol`, QA e pesquisa do cliente
> Dono: equipe do wyd-protocol
> Base: `crates/wyd-protocol/` (medido em 2026-12-04); `plano-de-testes.md`; `goldens/como-capturar.md`; `lacunas.md` §2
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-30); **codec, wire e payloads implementados em 2026-12-04** (`V`). A seção 1
descreve o que roda hoje; as seções 2–3 descrevem o contrato e a prova que ainda falta.

## 1. Rodar e testar hoje (`V`, 2026-12-04)

```bash
cargo test --manifest-path crates/wyd-protocol/Cargo.toml --all-targets
cargo clippy --manifest-path crates/wyd-protocol/Cargo.toml --all-targets -- -D warnings
```

O crate tem 23 arquivos `.rs` (`codec`, `error`, `wire`, `payload` e tabelas geradas) e 20 funções
públicas. Há 2 arquivos de teste (`pacotes` e `roundtrip`) que exercitam o codec gerado; eles
não são golden de captura e não provam o handshake. O crate é biblioteca pura: sem binário, servidor ou
comando de captura — a CLI fica em `wyd-client/tools`.

Não existe `Cargo.toml` de workspace na raiz — por isso todo comando usa `--manifest-path` ou é rodado
dentro de `crates/wyd-protocol/`.

## 2. Usar o codec quando existir (`P`)

O uso é `decode(buf) -> Frame` e `encode(frame) -> bytes`; o payload atravessa tipado e validado, e a
reação a erro é de `wyd-net`, não do crate. A superfície, os limites e o que o chamador pode assumir estão
no [contrato do codec](../referencia/contrato-do-codec.md) §1, §3 e §5. Hoje não há assinatura pública
para chamar.

## 3. Provar uma família de bytes

O caminho é o de `goldens/como-capturar.md`, e a prova só existe depois da segunda leitura:

1. **Capturar** com o procedimento aprovado (`LPRT-10`): frame datado, conta/nome/IP anonimizados.
2. **Segunda leitura** aprova; sem ela nada entra e a lacuna continua bloqueada.
3. **Alocar o ID** `G-<familia>-<nn>` no [catálogo](../goldens/catalogo.md) §3, com o que o byte prova.
4. **Guardar** o frame anonimizado e a ficha resumida em `tests/golden/`.
5. **Escrever o teste** que consome o golden e citá-lo na linha do catálogo.

| Alvo planejado | O que prova | Estado |
|---|---|---|
| unitários de `wire`, `codec`, `error` | offsets, limites, checksum, taxonomia | 0 arquivos |
| `tests/contrato/` | catálogo de opcodes e golden por família | 0 arquivos |
| `tests/propriedade/` | roundtrip `encode(decode(x)) == x` e fuzz sem panic | 0 arquivos |
| `tests/golden/` | bytes com origem declarada | 0 arquivos |
| E2E `wyd-net`/`wyd-bots` | fio ponta a ponta com o codec real | fora deste sistema |

O que cada teste precisa provar (sete comportamentos, do checksum recusado ao gerador reprodutível) está
em `planejamento-1.0.0/wyd-protocol/docs/planos/plano-de-testes.md` §"O que cada teste precisa provar".
Cobertura mínima: 85% por capacidade, com código gerado fora da métrica de linha (`LPRT-15`).

A ordem de implementação segue a prova: confirmar que a página de `wire/`/`payloads/` da família já é
`aceita` (se não, o primeiro entregável é a captura), escrever o teste de contrato contra o golden antes
do código, provar roundtrip e fuzz e, na mesma entrega, atualizar o catálogo e a lacuna.

## 4. O que ainda não dá para fazer

- **Capturar:** a captura A1 está autorizada desde 2026-11-23 e não executada; B/C dependem do mesmo
  `ECAP`/`PEER-A1`, que não está operado, e de operador nomeado (`LPRT-03`, `LPRT-06`).
- **Medir cobertura:** nenhum job mede cobertura deste crate; o job `esqueleto` do CI roda fmt, clippy e
  teste.
- **Regenerar o catálogo:** o gerador de `Opcode`/`KEY_TABLE` não existe (`LPRT-16`).
