# WYDLCH-F1 — Manifesto e patch

> Pergunta: "o que a fatia F1 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-launcher`
> Base: `docs/roadmap/roadmap.md` fatia F1; `docs/specs/requisitos.md` (`RF-LCH-003`, `RF-LCH-004`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02)
**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F1 — Manifesto e patch
**Fase:** 2


## Contexto

A fatia F1 do `wyd-launcher` cobre leitura de manifesto, download e aplicação de patch e existe para
cumprir `RF-LCH-003`, `RF-LCH-004` sem antecipar a fatia seguinte.

## Entregável

leitura de manifesto (já existente), aplicação de patch com rollback em
`crates/wyd-launcher/src/patch.rs` e teste em `crates/wyd-launcher/tests/integracao/patch.rs`. O download
HTTPS do passo 1 do spec (`manifesto-e-patch.md` §4) segue **não implementado**: a aplicação recebe
os bytes por uma porta (`Fonte`) e não abre socket. Isso está declarado aqui, não coberto pelo DoD.

## DoD

- [x] patch corrompido é recusado — `tests/patch.rs::patch_corrompido_e_recusado_sem_escrever`
  (hash divergente recusa antes de qualquer escrita) e `caminho_fora_da_raiz_e_recusado`.
- [x] patch válido aplica — `tests/patch.rs::patch_valido_aplica_e_nao_deixa_backup` (dois arquivos,
  conteúdo conferido, backup removido).
- [x] rollback em falha — `tests/patch.rs::falha_no_meio_do_commit_restaura_o_arquivo_anterior`
  (o segundo item falha no `create_dir_all`; o primeiro volta ao conteúdo anterior e o arquivo que
  ocupava o lugar do diretório fica intacto).

## Fora de escopo

serverlist

## Depende de

F0; manifesto íntegro

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Prova do aceite (2026-12-02)

`cargo test --manifest-path crates/wyd-launcher/Cargo.toml` → **testes verdes**, 0 falhas
(`patch` 4/4, `manifesto` 5/5, `schema` 9/9, `rfc8785` 3/3, `assinatura` 7/7, `ciclo-assinatura`
4/4, unidade da lib 28/28, doc-tests 2/2). `cargo fmt --check` e
`cargo clippy --all-targets -- -D warnings` exit 0, e `make gate-fast` PASS na mesma árvore.

**O que continua fora:** o download HTTPS (passo 1) e o cache local de canais. A aplicação não
inventa transporte: quem baixa entrega uma `Fonte`.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F1 concluída em `docs/roadmap/roadmap.md`.
