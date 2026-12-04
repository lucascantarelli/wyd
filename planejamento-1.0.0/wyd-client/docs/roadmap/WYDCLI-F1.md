# WYDCLI-F1 — Patches e configuração do cliente

> Pergunta: "o que a fatia F1 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-client`
> Base: `docs/roadmap/roadmap.md` fatia F1; `docs/specs/requisitos.md` (`RF-CLI-003`, `RF-CLI-004`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-12-04

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F1 — Patches e configuração do cliente
**Fase:** 2


## Contexto

A fatia F1 do `wyd-client` cobre patches de configuração, arquivos de cliente, validação e existe para
cumprir `RF-CLI-003`, `RF-CLI-004` sem antecipar a fatia seguinte.

## Entregável

patches de configuração, arquivos de cliente, validação

## DoD

- [x] patch aplica sem quebrar cliente — `cargo test -p wyd-launcher --test patch_1_0_0` verde em
  2026-12-04 com 3 casos (`V`). O caso `patch_do_1_0_0_aplica_na_copia_sem_quebrar_o_cliente` copia a
  árvore local do cliente 7662, aplica `patch-1.0.0.json` por `FonteDeDiretorio` + `aplicar` e confere
  byte a byte os três arquivos, o tamanho declarado, a ausência de `.wyd-bak` e o `verify` do
  consumidor. Onde `wyd-client/files` não existe — CI, máquina limpa — o caso imprime o motivo e passa
  sem medir; a conferência sintética do caminho de escrita continua em
  `crates/wyd-launcher/tests/patch.rs`.
- [x] configuração documentada — `## Configuração do cliente` desta página, com a lista fechada de
  `registro-do-cliente.md` §5.1 e o manifesto `patch-1.0.0.json`.
- [x] teste de regressão verde — os 3 casos de `patch_1_0_0` e a suíte de `patch.rs`, todos verdes em
  2026-12-04 (`V`).

## Configuração do cliente

O patch da `1.0.0` não substitui executável nem asset: entrega as três tabelas de strings que o
cliente 7662 lê de `client/UI/` — `strdef.bin`, `strdef.txt` e `UI_strdef.bin` —, com tamanho e
`SHA-256` medidos em `registro-do-cliente.md` §5.1 e declarados em
`planejamento-1.0.0/wyd-launcher/docs/specs/patch-1.0.0.json` (`V`, 2026-11-25; `LCLI-02`).

O que a configuração fixa:

| Item | Onde | Efeito |
|---|---|---|
| lista fechada de arquivos | `files` do manifesto | o patch escreve esses três caminhos e nenhum outro |
| identidade do alvo | `client_build` do manifesto | amarra o patch ao build medido em `LCLI-01` |
| conferência antes da escrita | `patch.rs` fase 1 | `size`/`sha256` divergente recusa o patch inteiro sem tocar na raiz |
| rollback | `patch.rs` fase 2 (`.wyd-bak`) | falha de I/O restaura o arquivo anterior |
| endereço do servidor | `serverlist.bin`/`sn.bin` (`LCLI-04`) | fora do patch: a captura adapta e repõe, não distribui |

Distribuição de conteúdo continua congelada (`LCLI-05`): esta seção documenta configuração técnica e
não autoriza publicar arquivo do cliente.

## Fora de escopo

distribuição

## Depende de

F0; `LCLI-02`/`LCLI-03`

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F1 concluída em `docs/roadmap/roadmap.md`.
