---
name: escrever-codigo-rust
description: Escreve ou altera código Rust no WYD com as convenções dos crates — erro tipado, domínio puro, sqlx parametrizado, async sem bloqueio e teste no lugar previsto. Use ao implementar módulo, corrigir panic, tratar Result ou revisar Rust recém-escrito.
---

# Escrever código Rust

O crate define o contrato; a linguagem só não atrapalha. Código novo segue o formato dos crates
existentes: `Result` tipado com `thiserror` na biblioteca, domínio puro sem I/O no `wyd-core`, SQL
sempre parametrizado e teste onde o manifesto do crate declara.

## Quando usar

- Implementar ou corrigir módulo em `crates/<crate>/`.
- Erro de compilação, `clippy`, panic ou `unwrap` em caminho de produção.
- Refatoração sem mudança de comportamento dentro de um crate.
- Revisar Rust antes do PR (com `revisar-codigo` no veredito).

## Quando não usar

- Regra de jogo: carregue `implementar-regra-de-dominio`.
- Migration ou DDL: `escrever-migration`.
- Laço de tick: `implementar-tick`; transporte: `implementar-transporte`.
- Só teste: `escrever-testes`.

## Pré-requisitos

- `rust-toolchain.toml` e o `crates/<crate>/Cargo.toml` lidos: edição, features e dependências são do
  manifesto, não da memória.
- Página do sistema e requisito que a mudança atende.
- O workspace Cargo mora na raiz (`Cargo.toml` e `Cargo.lock`); use `-p <crate>` ou
 `--manifest-path crates/<crate>/Cargo.toml` — o resultado é o mesmo.

## Passos

1. **Escolha o crate certo.** Regra pura em `crates/wyd-core/`; persistência em `crates/wyd-db/`;
   HTTP em `crates/wyd-admin/`; nada de I/O no núcleo de domínio.
2. **Modele com tipos.** Newtype para identidade (`JogadorId`, não `String`), enum para estado, struct
   para entrada. Se um `bool` muda o fluxo, é enum. Parse na borda e passe o tipo já válido adiante.
3. **Erro tipado, não texto.** `thiserror` no crate; variante por causa; `Display` sem segredo, DSN,
   token, hash de jogador ou payload. `Result` sobe até a borda que decide; `expect` só em invariante
   impossível e com mensagem que explica o porquê.
4. **Async sem bloquear.** Nada de `std::fs`, `reqwest::blocking` ou lock padrão dentro de `async`.
   Guard de `Mutex` não atravessa `.await`; prefira dono único ou canal.
5. **SQL parametrizado.** `sqlx::query` com bind, nunca `format!` de valor. SQL dinâmico só com
   `sqlx::AssertSqlSafe` e justificativa; coluna escolhida por `match` fechado, não por string do cliente.
6. **Fronteira enxuta.** Trait só onde há mais de uma implementação real ou teste que precisa dela.
   Adapter concreto não vaza para a regra; dependência aponta para dentro.
7. **Sem `unsafe`.** Se algum dia for inevitável, é decisão de arquitetura com ADR, `// SAFETY:` e
   teste — não atalho de performance.
8. **Teste no lugar do manifesto.** `[cfg(test)]` no módulo para unidade; `crates/<crate>/tests/` quando
   o `Cargo.toml` já declara o alvo. Teste de PostgreSQL usa a feature `pg` e a variável de conexão
   documentada, nunca DSN no código.
9. **Rode o ciclo local antes de dizer pronto.** `cargo fmt --check`, `cargo clippy --all-targets -D
   warnings` e `cargo test` no crate tocado; `cargo build --all-targets` quando a mudança cruza crate.

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `cargo` (fmt, clippy, test, tree) | prova de compilação e dependência | workspace único na raiz; `-p` ou `--manifest-path` |
| `freebuff-sequential-thinking` | decompor mudança em três ou mais módulos | plano vai para o PR |
| GitHub | issue e PR do trabalho | sem push sem pedido |
| `freebuff-memory` | retomada do crate e da issue | pista, não fonte |

Contrato completo em `usar-ferramentas`.

## Segurança

- **Entrada não confiável** (rede, arquivo, banco, argumento): valide na borda e passe o tipo já
  validado; nada de `unwrap()`/`expect()` que vira panic em dado externo.
- **SQL parametrizado** em toda consulta; valor nunca entra em `format!`; coluna dinâmica só por
  `match` fechado.
- **Segredo fora de log, erro e teste**: DSN, token, senha, hash de jogador e PIN são descritos por
  tipo e lugar; `Display` de erro não imprime payload nem credencial.
- **Limite e prazo em I/O**: conexão, leitura e resposta têm prazo e teto de tamanho; falha de prazo é
  erro tipado, não espera infinita.
- **Autorização no servidor**: permissão se prova no handler/query, nunca só no cliente; teste de
  negação acompanha o caso permitido.

## Como verificar

<!-- prova-por-item: codigo-rust -->
| Critério | Norma dona | Prova |
|---|---|---|
| compila | `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2.3 | `cargo build --manifest-path crates/wyd-db/Cargo.toml` |
| sem lint | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `make rust-lint` |
| testado | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §2 | `make rust-test-unit` |
| sem panic novo | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `cargo clippy --manifest-path crates/wyd-db/Cargo.toml --all-targets` |
| SQL seguro | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §Ameaça considerada × controle | `git grep -n "format!" -- crates/wyd-db/src/` |
| fronteira respeitada | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `cargo tree --manifest-path crates/wyd-core/Cargo.toml` |

## Quando parar e perguntar

- A mudança exige dependência nova, feature de crate ou versão de toolchain diferente.
- O comportamento depende de Windows e Linux de formas diferentes.
- A correção muda API pública, contrato de trait ou schema.
- O erro só aparece com PostgreSQL real e a credencial de teste não está disponível: registre como
  limitação, não invente resultado.

## Armadilhas

- **`unwrap()` novo** em entrada de biblioteca, arquivo, rede ou banco.
- **`clone()` para calar o borrow checker** sem entender o dono.
- **`String` para tudo**: id, papel, estado e caminho perdem a checagem do compilador.
- **`format!` em SQL** "porque o filtro é interno".
- **`tokio::spawn` sem dono** e tarefa que morre em silêncio.
- **Teste no root** ou teste que exige Docker para rodar unidade.
- **`#[allow(clippy::...)]`** para esconder o diagnóstico em vez de corrigir.
