---
name: atualizar-manifesto
description: Atualiza o manifesto de patch do launcher WYD com caminho, papel, tamanho e sha256 medidos, mantendo a verificação de integridade e sem versionar binário de terceiro. Use ao publicar patch, ao corrigir hash divergente e ao registrar arquivo novo do cliente.
---

# Atualizar manifesto

## Quando usar

- Arquivo novo do cliente entra no patch.
- Hash ou tamanho do manifesto divergiu do arquivo real.

## Pré-requisitos

- Arquivo medido na máquina: `stat -c '%s'` e `sha256sum`.
- `planejamento-0.1.0/wyd-client/registro-do-cliente.md` e a página do manifesto do launcher.

## Passos

1. **Meça antes de escrever**: bytes e `sha256` do arquivo real; manifesto é declaração, não estimativa.
2. **Registre a linha** com caminho relativo, papel, origem, bytes e hash — na ordem da tabela do
   documento dono.
3. **Não versione binário**: o que entra no git é o manifesto e a medição, nunca o `.exe`/`.zip`.
4. **Verifique pelo código**: o launcher compara tamanho e hash; teste com arquivo alterado deve falhar.
5. **Teste pelo manifesto do crate**: `cargo test --manifest-path crates/wyd-launcher/Cargo.toml` — o
   núcleo é Rust puro e roda em Linux (matriz `ubuntu-latest`); só o empacotamento NSIS futuro exige
   Windows. `cargo test -p wyd-launcher` não resolve sem workspace.

## Recursos do projeto

| Recurso | Caminho | Papel |
|---|---|---|
| Dashboard | `planejamento-0.1.0/wyd-launcher/wyd-launcher-0.1.0.md` | estado e checklist do sistema |
| Páginas | `wyd-docs/docs/sistemas/wyd-launcher/` | contrato, manifesto e requisitos |
| Plano do sistema | `planejamento-0.1.0/wyd-launcher/docs/planos/reorganizacao-em-camadas.md` | camadas, fases e critério de saída |
| Lacunas | `planejamento-0.1.0/wyd-launcher/lacunas.md` §1 | o que bloqueia a execução |
| Código | `crates/wyd-launcher/` | crate do launcher |
| Teste | `crates/wyd-launcher/tests/` | verificação de manifesto e integridade |
| Gate | `make doc-build` | verificação |

Fluxo de issue, prova de teste e revisão vêm de `executar-issue`, `escrever-testes` e
`revisar-entrega`; esta skill só cobre o que é próprio do manifesto de patch.

## Como verificar

- `sha256sum` do arquivo igual ao manifesto.
- Teste do verificador passa para arquivo íntegro e falha para arquivo adulterado.
- CI `clippy+unit / wyd-launcher / ubuntu-latest` e `cobertura / wyd-launcher` verdes.

## Quando parar e perguntar

- O patch muda a origem de download (CDN, hospedagem) — é decisão de operação.
- O arquivo do cliente muda de versão sem registro: pare e meça de novo.

## Armadilhas

- **Hash copiado de execução antiga.**
- **Colocar o binário no repositório** "só para o teste".
- **Manifesto sem `sha256`**, que torna a verificação decorativa.
