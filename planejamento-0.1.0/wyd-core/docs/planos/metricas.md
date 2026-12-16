> Pergunta: "quanto do planejamento do `wyd-core` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-core` e quem acompanha o fechamento
> Dono: equipe do `wyd-core`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`; `proposta-decisoes-core.md`
> Revisado em: 2026-12-16 (números remedidos nesta data)

**Estado:** vigente (2026-12-16); o planejamento foi aceito e as fases `C0`, `C1`, `C2`, `C3`, `C4` e `C6` foram aplicadas; o contrato C4 `CoreRepository`/`UnitOfWork` da §3.2 de `wyd-core-0.1.0.md` foi implementado em `modelo/sessao.rs`, `porta/core_repository.rs` e `aplicacao/sessao.rs` (incluindo `SaveCharacterPosition`/`salvar_posicao_personagem`, 11 testes de dublê em `tests/unidade/sessao.rs`); a revisão do checkpoint deixou `PortaDePersistencia` só com `salvar`, `RepositorioEmMemoria::carregar` no adaptador de teste e falhas múltiplas cobertas em ordem; `C5` está bloqueada por `LPRT-03`/captura e catálogo/curadoria do `wyd-db`; o plano de camadas está concluído e não há próximo item desbloqueado no `wyd-core`.

# `wyd-core` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos e testes. Não mede tick, combate nem persistência.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | tick e regras de jogo implementados |
| módulos `.rs` e alvos de teste | cobertura de linha |
| estado das lacunas do sistema | catálogo funcional de habilidades |

## 2. Painel medido em 2026-12-16 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **17** | `find wyd-docs/docs/sistemas/wyd-core -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **18** | `find wyd-docs/docs/sistemas/wyd-core -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **2** | `find planejamento-0.1.0/wyd-core/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **0** — as 7 saíram na poda de 2026-12-14 (`o corte documental` §8.21) | — |
| arquivos `.rs` em `crates/wyd-core/src` | **56** (`C3` acrescentou `aplicacao/{mod,tick}.rs`, `sistema/{mod,entrada,movimento,combate,habilidade,ia,saida}.rs` e `modelo/sorteio.rs`; `C4` acrescentou `porta/relogio.rs` e `adaptador/memoria/relogio.rs`; o contrato C4 acrescentou `modelo/sessao.rs`, `porta/core_repository.rs` e `aplicacao/sessao.rs`) | `find crates/wyd-core/src -name '*.rs' \| wc -l` |
| linhas em `crates/wyd-core/src` | **2464** (maior `dominio/habilidade/mod.rs`, 208; nenhum acima de 300; `C4`: `aplicacao/tick.rs` 194, `sistema/mod.rs` 160, `sistema/saida.rs` 17, `porta/relogio.rs` 11, `adaptador/memoria/relogio.rs` 47; revisão do checkpoint: `porta/persistencia.rs` 34, `adaptador/memoria/repositorio.rs` 37; contrato C4: `modelo/sessao.rs` 173, `porta/core_repository.rs` 84, `aplicacao/sessao.rs` 210) | `find crates/wyd-core/src -name '*.rs' -print0 \| xargs -0 wc -l \| tail -1` |
| funções públicas no crate | **72** | `grep -rho 'pub fn ' crates/wyd-core/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-core/Cargo.toml` |
| arquivos em `crates/wyd-core/tests/` | **8** (`unidade.rs` + sete assuntos; `guardas.rs` entrou na `C6` e `sessao.rs` no contrato C4) | `find crates/wyd-core/tests -type f \| wc -l` |
| testes no alvo `unidade` | **44** (`classes` 3, `combate` 3, `guardas` 6, `portas` 4, `sessao` 11, `skills_quests` 5, `tick` 12) | `cargo test -p wyd-core --test unidade` |
| blocos `#[test]` em `src/` | **20** | `grep -rn '#\[test\]' crates/wyd-core/src \| wc -l` |
| total de testes `#[test]` | **64** (20 lib + 44 unidade; 8 arquivos em `tests/`, 1987 linhas de teste) | soma das duas linhas anteriores; `cargo test -p wyd-core` |

## 3. O que a métrica não mede

- **Tick, combate, classes, skills e quests:** implementados como regra pura e provados pelos assuntos em `tests/unidade/` (`classes`, `combate`, `guardas`, `portas`, `sessao`, `skills_quests`, `tick`) e por blocos inline (`V`, 2026-12-16; 64 testes verdes no crate). O mapa regra → módulo → teste → fonte está em `componentes.md`; o histórico de cada fase fica em `reorganizacao-em-camadas.md` §5. Colisão de tiles segue `H` (`LCORE-15`, catálogo de mapas no `wyd-db`). **Cena** vive em `dominio/cena/area.rs`; **persistência**, **eventos** e **relógio** têm porta + adaptador em memória: eventos e relógio ficam no tick (`C4`), a persistência de entidades fica no checkpoint explícito de `Simulacao::checkpoint` no release, sem gravação por tick (`LCORE-02`), com `PortaDePersistencia` restrita a `salvar` e falhas múltiplas reportadas em ordem; o contrato C4 de sessão/personagem (`CoreRepository`/`UnitOfWork`, com `SaveCharacterPosition`) foi implementado com 11 testes de dublê; a guarda da `C6` cobre importação, termos proibidos (drivers, I/O e SQL), dependência de produção do `Cargo.toml` e teto de 300.
- **Catálogo funcional:** o mapa de fronteira existe em `sistemas-de-jogo.md`; a cobertura funcional
  medida (`V` da `0.1.0` §1.5) continua pendente.
- **Cobertura:** medida no lote do PR #335 (2026-12-04); não há piso bloqueante próprio deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
