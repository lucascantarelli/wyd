> Pergunta: "quais peças internas do `wyd-db` executam migrations e provisionamento, e como elas se ligam?"
> Público: Arquiteto, desenvolvedor do crate e revisor de PR
> Dono: equipe do `wyd-db`
> Base: `docs/planos/proposta-reorganizacao-em-camadas.md` §10; `docs/planos/proposta-reorganizacao-em-camadas.md` §5; `wyd-db-0.1.0.md` §6.16
> Revisado em: 2026-11-23

**Estado:** proposto (2026-11-22)

Esta página é o C4 de componentes (nível 3) de **dois módulos executáveis**: `src/migracao/` e
`src/provisionamento/`. O resto do crate (`dominio`, `modelo`, `pool`, `porta`, `aplicacao`,
`adaptador`) tem contrato de componente na
[`guia-desenvolvedor/mapa-do-crate.md`](../guia-desenvolvedor/mapa-do-crate.md); ele não é
desenhado aqui. A árvore antiga (`migrate/`, `provision/`, `repo/`, `transfer/`) não existe mais. O contexto e os containers estão em
[`contexto-c4.md`](contexto-c4.md).

## 1. Componentes do runner

```mermaid
flowchart LR
    subgraph APP["app/ — orquestração"]
        RUN["runner<br/>preflight → lock → prepare → apply/down"]
    end
    subgraph PURE["migration/ — modelo puro"]
        SET["set / plan"]
        FILE["file / checksum"]
        VER["version / sql"]
    end
    subgraph PORT["port/ — contratos"]
        SRC["Source"]
        LED["Ledger"]
        UOW["MigrationExecutor / MigrationTxn"]
        LOCK["AdvisoryLock"]
    end
    subgraph ADP["adapter/ — infraestrutura"]
        PG["PgAdapter"]
        FS["FsSource"]
    end
    RUN --> SET
    RUN --> SRC
    RUN --> LED
    RUN --> UOW
    RUN --> LOCK
    SRC -.-> FS
    LED -.-> PG
    UOW -.-> PG
    LOCK -.-> PG
    SET --> FILE
    SET --> VER
```

| Componente | Arquivos | Responsabilidade | Contrato |
|---|---|---|---|
| modelo de migration | `migration/version.rs`, `checksum.rs`, `sql.rs`, `file.rs`, `set.rs`, `applied.rs`, `plan.rs` | validar versão, slug, checksum e SQL; ler a série; decidir `UpToDate`/`Apply`/`Drift` | não conhece banco, arquivo nem ambiente |
| portas | `port/source.rs`, `ledger.rs`, `unit_of_work.rs`, `lock.rs` | receber arquivos, ler ledger, executar transação e serializar | cinco traits pequenas, sem `sqlx` e sem `std::fs` |
| orquestração | `app/runner.rs` | ordenar preflight, lock, prepare, plano e execução | depende de `migration` e `port`, nunca de `adapter` |
| adapters | `adapter/pg.rs`, `adapter/fs.rs` | falar PostgreSQL e ler o diretório | único lugar com `sqlx` e `std::fs` |
| fachada | `mod.rs`, `config.rs`, `error.rs` | montar `run`, validar `MigrateConfig`, fechar a taxonomia de erro | não lê ambiente; o binário monta a configuração |

## 2. Componentes do provisionamento
**Sem arquivo no repositório:** `domain/spec.rs`, `domain/observed.rs`, `domain/plan.rs`, `port/catalog.rs`, `port/script.rs` — caminho planejado (ou nome do legado citado como referência); nenhum desses arquivos está versionado hoje.

```mermaid
flowchart LR
    RUN["app/runner<br/>render / plan / check / apply"]
    SPEC["domain/spec<br/>ROLES + render()"]
    OBS["domain/observed"]
    PLAN["domain/plan"]
    CAT["port/catalog"]
    SCR["port/script"]
    ADP["adapter/pg<br/>PgProvisionAdapter"]
    RUN --> SPEC
    RUN --> PLAN
    PLAN --> OBS
    CAT -.-> ADP
    SCR -.-> ADP
    RUN --> CAT
    RUN --> SCR
```

| Componente | Arquivos | Responsabilidade | Contrato |
|---|---|---|---|
| estado desejado | `domain/spec.rs` | manter `ROLES`, `OWNER`, `MIGRATOR` e emitir o texto determinístico | `render()` é infalível e não lê ambiente |
| observado | `domain/observed.rs` | representar o que o catálogo leu | dado puro, sem I/O |
| plano | `domain/plan.rs` | comparar desejado × observado e separar `Apply` de `Drift` | função pura, sem conexão |
| portas | `port/catalog.rs`, `port/script.rs` | ler `pg_roles`/`pg_auth_members` e aplicar o script | duas portas separadas, sem `sqlx` |
| adapter | `adapter/pg.rs` | implementar as duas portas com um pool | único ponto de SQL do módulo |
| fachada | `mod.rs`, `error.rs` | expor `run` e a taxonomia de erro | não formata saída; o binário formata |

## 3. Regra de dependência

`migration/` e `domain/` não importam `port`, `app` nem `adapter`; `app` não importa `adapter`;
`sqlx` e `std::fs` só existem em `adapter/`. A regra completa, arquivo por arquivo, está em
`docs/planos/proposta-reorganizacao-em-camadas.md` §10 e `docs/planos/proposta-reorganizacao-em-camadas.md` §5. Ela é o contrato que permite testar o runner
com portas falsas, sem PostgreSQL e sem disco.

## 4. O que esta página não cobre

- **Componentes de `model`, `pool`, `repo` e `transfer`:** só têm nome de página em
  `wyd-db-0.1.0.md` §6.16; não há desenho de componente aprovado.
- **Portas de repositório:** a C4 do core tem contrato em [`portas-e-contratos.md`](../guia-desenvolvedor/portas-e-contratos.md)
  §5 e em `wyd-core-0.1.0.md` §3.2; pessoa, item e economia continuam sem contrato.
- **Implantação, porta de rede e volume:** são de `../planos/plano-de-implantacao.md` (`planejamento-0.1.0/wyd-db/docs/planos/plano-de-implantacao.md`)
  e não foram medidos.
- **Fluxo de dados do jogo:** é de [`fronteira-hot-cold.md`](fronteira-hot-cold.md), não do runner.
