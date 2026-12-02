---
name: escrever-testes
description: Escolhe o nível de prova e escreve o teste no WYD — unidade, integração, contrato ou ponta a ponta — para Rust, Python e Next.js, determinístico e falhando sem a correção. Use ao fechar DoD, cobrir bug, criar fixture ou decidir se precisa de PostgreSQL, cliente ou navegador.
---

# Escrever testes

Teste é prova, não ritual. Primeiro se decide **o que** precisa ser provado e em que nível; depois se
escreve o menor teste que falha sem a correção. O nível errado custa tempo e não prova nada: unidade que
mocka o banco não prova migration, e E2E que repete a unidade só deixa o CI lento.

## Quando usar

- Fechar DoD de issue que muda comportamento.
- Bug reproduzido: o teste nasce vermelho e fica verde com a correção.
- Fixture, seed ou dado de teste que precisa de dono.
- Decidir se a prova exige PostgreSQL, cliente real ou só função pura.

## Quando não usar

- DDL e série de migrations: `provar-schema`.
- Pacote contra o cliente: `provar-contra-cliente`.
- Cenário de carga: `implementar-bot`; balanceamento: `implementar-simulacao`.
- Revisar teste de outra pessoa: `revisar-codigo` com o eixo de testes.

## Pré-requisitos

- Critério de aceite escrito, com entrada e saída esperada.
- Nível de teste previsto na página do sistema e em
  `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` (limiar e pirâmide são do documento).
- Ferramenta disponível: `cargo test`, `pytest` ou `npm run build`; runner de Next.js não existe hoje.

## Passos

1. **Nomeie a prova.** Uma frase: "dado X, a operação devolve Y" ou "com o dado inválido, a rota responde
   400". Sem essa frase, o teste ainda não sabe o que prova.
2. **Escolha o nível mínimo que prova.**
   - **unidade** — função pura, regra, parser, DTO; sem rede, banco, relógio real ou arquivo temporário;
   - **integração** — crate/CLI com PostgreSQL, Compose ou árvore real; marcada como tal;
   - **contrato** — API, migration, pacote ou schema que outro sistema consome;
   - **ponta a ponta** — fluxo completo com cliente ou navegador; só quando o risco está na integração.
3. **Rust.** `#[cfg(test)]` no módulo para unidade; `crates/<crate>/tests/` quando o `Cargo.toml` já
   declara o alvo. Teste que exige PostgreSQL usa a feature `pg` e a variável de conexão documentada;
   sem a credencial, o alvo não roda e isso é limitação registrada, não teste pulado em silêncio.
4. **Python.** `pytest` em `wyd-ops/tests/`, espelhando `src/`; fixture pequena e literal; marcador
   `integration` quando tocar árvore real ou subprocesso; `make test-gate` no fechamento.
5. **Next.js.** Não há runner configurado: a prova mínima é `npm run build` e conferência de contrato da
   rota; introduzir Vitest/Playwright é decisão registrada, não efeito de um teste isolado.
6. **Um comportamento por teste.** Arrange/act/assert curto; nome descreve o comportamento, não o método.
   Teste que verifica cinco coisas falha uma vez e esconde quatro.
7. **Falhe sem a correção.** Rode o teste antes do conserto e confirme a mensagem; depois da correção,
   confirme o verde. Teste que nasce verde não prova a mudança.
8. **Torne determinístico.** Sem `sleep`, sem ordem implícita de `HashMap`/`set`, sem data real. Sorteio,
   relógio e id entram por parâmetro ou semente fixa; porta e arquivo temporário são únicos.
9. **Cubra a fronteira.** Entrada vazia, inválida, limite, sem permissão e repetição idempotente. O caso
   triste é o que o bug usa.
10. **Deixe a evidência.** Comando, saída e o que não rodou (PostgreSQL, cliente, navegador). "Testei
    localmente" não é prova; cobertura só vale com o limiar do documento dono.

## Prova por item


<!-- prova-por-item: testes -->
| Critério | Norma dona | Prova |
|---|---|---|
| unidade Rust | `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` §2 | `cargo test --manifest-path crates/wyd-db/Cargo.toml` |
| integração Rust | `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` §2 | `crates/wyd-db/tests/sistema/` |
| contrato | `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` §3 | `crates/wyd-db/tests/contrato/` |
| unidade Python | `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` §2 | `make test-gate` |
| integração Python | `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` §7 | `wyd-ops/tests/` |
| script de CI (Node) | `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` §3 | `node --test wyd-ops/tests/unitario/` |
| Next.js | `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` §3 | `npm run build` e `LAC-SKILL-05` |
| determinismo | `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` §8 | `make test-gate` |
| fixture e factory | `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` §4 | `wyd-ops/tests/gate/arvore.py` |
| falha sem a correção | `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` §8 | `make test-gate` |
| rastreabilidade do DoD | `planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §2 | `gh issue view` |
| cobertura | `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` §6 | `make test-gate` |
| não executado | `planejamento-1.0.0/wyd-ops/docs/planos/estrategia-de-testes.md` §11 | `make test-gate` |

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `cargo test` | unidade e integração Rust | sempre `--manifest-path`, `--locked` no CI |
| `pytest` / `make test-gate` | Python e contrato do gate | sem rede em unidade |
| `make test` | suíte de crates do repositório | pg exige credencial |
| `provar-contra-cliente` | pacote contra cliente real | fora do escopo desta skill |
| `sequential-thinking` | decidir nível de prova com trade-off | plano no PR |

Contrato completo em `usar-ferramentas`.

## Como verificar

| Alegação | Prova |
|---|---|
| teste prova a mudança | vermelho antes, verde depois, com a mensagem |
| nível certo | sem banco/rede na unidade; integração marcada |
| determinístico | duas execuções seguidas com o mesmo resultado |
| no lugar previsto | arquivo na pasta de teste do sistema |
| suíte inteira | comando do crate/CLI com saída e código de retorno |
| o que faltou | alvo não executado nomeado, com o motivo |

## Quando parar e perguntar

- A prova exige PostgreSQL, cliente, navegador ou serviço que não está disponível.
- O critério de aceite não existe ou é ambíguo: é requisito, não teste.
- O teste exige runner, dependência ou fixture nova no projeto.
- A mudança de comportamento é tão ampla que o nível de prova vira decisão de arquitetura.

## Armadilhas

- **Teste que espelha a implementação** e passa mesmo com a regra errada.
- **`sleep` e polling** para "esperar" assíncrono.
- **Mock do que se quer provar**: mockar o banco e chamar de teste de migration.
- **Teste no root** ou fora da pasta prevista pelo sistema.
- **Pular teste** e chamar de verde; `#[ignore]` sem issue e motivo é dívida escondida.
- **Cobertura como meta** sem caso de fronteira.
