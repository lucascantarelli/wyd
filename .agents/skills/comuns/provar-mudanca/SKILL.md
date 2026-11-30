---
name: provar-mudanca
description: Prova que uma mudança do WYD funciona no nível certo — unidade, integração ou ponta a ponta — com teste determinístico na pasta prevista e comando executado. Use ao escrever teste novo, corrigir teste instável ou quando o DoD pedir prova além da compilação.
---

# Provar mudança

Skill comum de teste. O critério de pirâmide, cobertura e alvo E2E tem dono na estratégia de testes;
aqui está como aplicar sem inventar limiar nem prova.

## Quando usar

- Issue com DoD que exige teste além de compilar.
- Teste instável, dependente de ordem ou de relógio.
- Dúvida sobre qual nível de teste prova o comportamento.

## Pré-requisitos

- Página da issue e `planejamento-1.0.0/<sistema>/docs/planos/plano-de-testes.md` abertos.
- Pasta de teste do sistema identificada.
- Container ou serviço de apoio disponível quando o teste for de integração.

## Passos

1. **Escolha o nível mais baixo que prova.** Regra pura → unidade; contrato com banco, fila ou HTTP →
   integração; fluxo de usuário ou cliente real → ponta a ponta. Subir de nível sem necessidade é
   teste caro e frágil.
2. **Nomeie a invariante.** O teste diz qual regra protege ("dano não fica negativo"), não "teste 3".
3. **Coloque na pasta prevista.** `crates/<crate>/tests/` para integração do crate,
   `wyd-ops/tests/unitario/` para script/CI, `wyd-ops/tests/` para gate. Teste no root reprova.
4. **Elimine a fonte de não-determinismo.** Seed fixa, factory para dado (sem id mágico), relógio
   injetado, nenhum `sleep` como sincronização e nenhum estado global compartilhado entre testes.
5. **Prove o caminho de falha.** Teste que só cobre o caso feliz não pega regressão: inclua a entrada
   inválida, o limite e o rollback quando existirem.
6. **Rode o comando e guarde a saída.** Um teste que você não executou não é prova. Se o teste depende
   de serviço que não está de pé, registre o bloqueio em vez de declarar verde.
7. **Rode o gate curto** (`make gate-fast`) para pegar o que o teste isolado não vê: layout, skill,
   contagem, link.

## Comandos por stack

| Stack | Comando | Onde vale |
|---|---|---|
| Rust, crate isolado | `cargo test --manifest-path crates/<crate>/Cargo.toml` | sem workspace na raiz; `-p` não resolve |
| Rust, integração com banco | teste em `crates/wyd-db/tests/` com container do Compose | série e DDL |
| Node (scripts e CI) | `node --test wyd-ops/tests/unitario/` | scripts `.mjs` |
| Python (gate) | `uv run --project wyd-ops pytest wyd-ops/tests` | gate, contrato e integração |
| Python (domínio isolado) | `uv run --project wyd-ops wyd-ops gate check <dominio> --root .` | diagnóstico rápido |
| Qualquer entrega | `make gate-fast` no ciclo, `make gate` no fechamento | caminho do CI |

## Como verificar

| Alegação | Prova |
|---|---|
| teste novo falha sem a correção | rode antes e depois, ou reverta em memória e confirme |
| teste é determinístico | duas execuções seguidas com o mesmo resultado, sem espera fixa |
| teste está no lugar | caminho dentro da pasta de teste do sistema |
| cobertura do nível certo | unidade para regra, integração para contrato, E2E só onde o plano exige |
| sem limiar inventado | número de cobertura citado tem dono na estratégia de testes |

## Quando parar e perguntar

- A prova exige serviço externo, cliente real ou credencial que você não tem.
- O teste exige mudar a arquitetura para ser possível (decisão, não ajuste local).
- O limiar de cobertura do sistema não está definido na página dona.

## Armadilhas

- **Declarar verde sem rodar** ou rodar só o teste que já passava.
- **`sleep` como sincronização** e teste que passa sozinho e falha na suíte.
- **Teste no root** ou em pasta de outro sistema.
- **Cobrir só o caminho feliz** e chamar de cobertura.
- **Enfraquecer asserção** para o teste passar: isso é regressão disfarçada.
