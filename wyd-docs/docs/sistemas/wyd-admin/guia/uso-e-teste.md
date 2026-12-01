> Pergunta: "como executo o `wyd-admin` hoje, como chamo uma rota quando ela existir e como provo cada uma?"
> Público: Desenvolvedor do `wyd-admin`, QA e revisor
> Dono: equipe do wyd-admin
> Base: `crates/wyd-admin/` (medido em 2026-11-30); [contrato C4](../arquitetura/contrato-c4.md); `plano-de-testes.md`
> Revisado em: 2026-11-30

**Estado:** proposto (2026-11-30). O crate é esqueleto: as seções de sondas e de teste descrevem o que
existe; o resto descreve o que o contrato exige.

## 1. Rodar o processo hoje (`V`, 2026-11-30)

```bash
cargo run --manifest-path crates/wyd-admin/Cargo.toml            # sobe em 127.0.0.1:7600
WYD_ADMIN_BIND=127.0.0.1:7610 cargo run --manifest-path crates/wyd-admin/Cargo.toml
cargo run --manifest-path crates/wyd-admin/Cargo.toml -- --health  # sonda e sai com 0/1
```

Não existe `Cargo.toml` de workspace na raiz: por isso todo comando usa `--manifest-path` (ou é rodado
dentro de `crates/wyd-admin/`).

```bash
curl -s http://127.0.0.1:7600/health   # {"ok":true}
curl -s http://127.0.0.1:7600/ready    # {"pronto":true}
curl -s http://127.0.0.1:7600/acoes    # 404 {"erro":"rota"}
```

O binário sobe com `pronto = true` fixo: `/ready` responde `200` sem consultar banco, e o caminho `503`
existe apenas no teste unitário de `avaliar`. Nenhuma rota do C4 é atendida: `POST /accounts/1/moderation`
hoje devolve **`405`** (qualquer método diferente de `GET` é recusado antes do roteamento), e um `GET` em
caminho desconhecido devolve `404`. O `--health` é a sonda do `HEALTHCHECK` do container e não depende de
`curl` na imagem.

## 2. Chamar uma rota quando ela existir

Toda chamada leva os cabeçalhos de [contrato C4](../arquitetura/contrato-c4.md) §1: `Authorization: Bearer`
com o token de serviço, `X-Trace-Id`, o ator (`X-Staff-Person-Id` ou `X-Actor-Account-Id`) e, em `POST`/`PUT`,
`Idempotency-Key`.

Repetir com a mesma chave e o mesmo corpo devolve o resultado gravado; corpo diferente é `409
ADM_IDEMPOTENCY_KEY_REUSED`. A sequência transacional (chave, escrita, auditoria, `COMMIT`) está em
`acoes.md` §Regra comum.

Timeout não é sucesso: o estado é incerto e se reconcilia por `GET /actions/{key}` com a **mesma** chave,
nunca com chave nova. Os prazos são 5 s portal → admin, 2 s por transação e 1,5 s admin → `wyd-server`
(C4 §6).

## 3. Testar

```bash
cargo test --manifest-path crates/wyd-admin/Cargo.toml --all-targets
cargo test --manifest-path crates/wyd-admin/Cargo.toml --features pg --test custodia -- --test-threads=1
cargo llvm-cov --manifest-path crates/wyd-admin/Cargo.toml --fail-under-lines 85
```

| Alvo | O que prova | Estado |
|---|---|---|
| unitários de `http` | sonda, `200`/`503`, `404`, `405` | 4 testes no módulo, `V` 2026-11-30 |
| `tests/contrato.rs` | envelope e status de cada rota | planejado; pasta `tests/` ausente, 0 de 5 alvos |
| `tests/acoes.rs` | escrita, ledger, auditoria e rollback | planejado |
| `tests/idempotencia.rs` | replay, conflito e duas requisições simultâneas | planejado |
| `tests/custodia.rs` | item em um lugar só, mochila cheia sem perda, estado inválido | implementado em 2026-12-01; 11 cenários no alvo `custodia` |
| `tests/papel.rs` | `401`/`403` e `GRANT` real do papel | planejado |

Regras de isolamento do `plano-de-testes.md`: banco efêmero por teste, fixture por factory (sem id mágico),
barreira de transação em vez de `sleep`, nenhum estado global e nenhum `SKIP` silencioso. Cobertura de
linha não substitui os seis comportamentos que o plano lista (sem escrita sem validação, sem duplicação,
sem escrita parcial, papel errado, concorrência, timeout).

## 4. Ordem para implementar uma rota

1. Confirmar a seção da rota no C4 e a seção correspondente de `acoes.md`; se a forma mudou, o dono é o C4.
2. Escrever primeiro o teste de contrato (status, envelope, cabeçalho ausente e papel) e o de ação
   (escrita, auditoria, rollback).
3. Implementar a validação antes do banco: nenhuma transação abre com corpo inválido.
4. Fechar a transação com a chave de idempotência e a auditoria no mesmo `COMMIT`.
5. Rodar `cargo test --manifest-path crates/wyd-admin/Cargo.toml --all-targets` e o gate de documentação;
   falha não é mascarada por filtro, `--no-fail-fast` ou `|| true`.

O checklist de componentes (quem chama quem, o que não pode violar) está em
[componentes](../arquitetura/componentes.md), e o efeito por tabela em `acoes.md` §1–§8.

## 5. O que ainda não dá para fazer

- **Autenticar:** o crate não lê `Authorization` nem valida token; a decisão do token é de 2026-11-22
  (`LAC-ADM-04`), a implementação não existe.
- **Escrever:** não há pool, transação nem SQL no crate.
- **Kick e broadcast reais:** dependem do endpoint de controle do `wyd-server`, que também não existe;
  o cliente será escrito contra o contrato decidido (`LAC-ADM-03`) e testado com dublê.
- **Medir cobertura:** o job `esqueleto` do CI roda fmt, clippy e teste, mas nenhum job mede cobertura
  deste crate.
