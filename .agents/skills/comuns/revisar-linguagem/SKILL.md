---
name: revisar-linguagem
description: Revisa sintaxe, erros comuns e boas práticas específicas da linguagem do diff — Rust, Python, TypeScript/JavaScript ou SQL — com foco no que compilador/linter não pega. Use ao revisar código de uma linguagem, diagnosticar erro recorrente ou propor idioma mais seguro.
---

# Revisar linguagem

A linguagem tem armadilhas que o compilador não cobre. O parecer cita o idioma, o risco e a forma
segura; não reescreve o arquivo inteiro por preferência.

## Quando usar

- PR de código Rust, Python, TypeScript/JavaScript ou SQL.
- Erro recorrente de panic, tipagem, async, null ou query.
- Dúvida de idioma/estilo que afeta corretude.

## Quando não usar

- Regra de negócio: use a skill do domínio.
- Estilo que `rustfmt`/`ruff`/`eslint` já resolve.

## Passos

1. Identifique linguagem, versão e ferramentas do sistema (`rust-toolchain.toml`,
   `wyd-ops/pyproject.toml`, `wyd-portal/package.json`).
2. Rode o compilador/linter/teste antes de opinar; leia o primeiro erro.
3. Procure as armadilhas da linguagem:
   - **Rust:** `unwrap`/`expect` em entrada, `panic` em biblioteca, `unsafe`, clone/lock desnecessário,
     async bloqueante, erro engolido.
   - **Python:** tipagem ausente em fronteira, mutável como default, exceção ampla, `subprocess` com
     shell, encoding, import circular.
   - **TypeScript/JavaScript:** `any`, `null`/`undefined`, promise não aguardada, validação de entrada,
     prototype pollution, dependência de `Date`/locale.
   - **SQL:** concatenação, `SELECT *`, índice ausente, transação/lock, tipo e NULL.
4. Confirme se a correção preserva o contrato e tem teste.
5. Entregue achados com arquivo:linha, risco e forma segura.

## Como verificar

| Alegação | Prova |
|---|---|
| o código compila/passa lint | comando e saída |
| o erro é da linguagem, não do domínio | reprodução mínima |
| a forma segura preserva contrato | teste existente/novo |
| não há panic/segredo | busca e teste de erro |
| a versão é a do projeto | toolchain/manifesto |

## Quando parar e perguntar

- A correção exige mudar versão da linguagem ou dependência.
- O comportamento depende de plataforma (Windows/Linux).
- A forma segura muda API pública.

## Armadilhas

- Reescrever por estilo sem bug.
- `unwrap` novo para "simplificar".
- `except Exception`/`catch` vazio.
- Query concatenada "porque é interno".
- Ignorar `clippy`/`ruff`/`tsc` vermelho.
