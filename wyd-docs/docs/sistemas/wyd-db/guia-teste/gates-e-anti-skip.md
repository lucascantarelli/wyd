# Regra de `SKIP` e testes que não rodam

> Pergunta: "como impedir que um teste passe sem rodar?"
> Público: Desenvolvedor e revisor do `wyd-db`
> Dono: equipe do `wyd-db`

**Estado:** aceito.

Um teste que não roda não é verde. A regra vale para teste unitário, de integração e de sistema.

## 1. O que reprova

- `SKIP` por variável de ambiente ausente. Falhe nomeando a variável que falta.
- `#[ignore]` sem issue e sem data de remoção.
- Asserção enfraquecida para destravar o teste.
- Teste que depende de `sleep`, estado global ou ordem de execução.
- Teste que passa sem tocar o banco quando o contrato exige PostgreSQL.

## 2. O que fazer

1. Se o ambiente falta, falhe com a variável e o comando que a define.
2. Se o teste é caro, marque o alvo e o motivo no plano de teste; não use `ignore` silencioso.
3. Se o teste é instável, corrija a causa; não aumente o timeout.
4. Se o teste não pode rodar no CI, registre a lacuna em `lacunas.md` com dono e prazo.

## 3. Verificação

A conferência é leitura do diff e revisão do PR. Não há verificação automática para esta regra.
