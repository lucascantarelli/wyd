# Configuração do cliente — captura A1 e patch do `serverlist`

> Pergunta: "o que o adaptador de captura grava no cliente 7662, o que ele deliberadamente não toca e como sei que os bytes originais voltam?"
> Público: operador da captura, QA, `wyd-client` e `wyd-launcher`
> Dono: equipe do `wyd-client`
> Base: [`roteiro-manual-de-captura-a1.md`](../planos/roteiro-manual-de-captura-a1.md); [`endpoint-de-captura.md`](../../../wyd-server/docs/specs/endpoint-de-captura.md) §6.2; `LCLI-02`/`LCLI-04`; `crates/wyd-launcher/src/serverlist.rs`
> Revisado em: 2026-12-04

**Estado:** aceito (2026-12-04) — descritivo do comportamento já implementado; não cria contrato novo.

**Aceite:** o dono autorizou a execução da #134 nesta sessão. Esta página documenta o adaptador existente e o teste de regressão; não autoriza distribuição de conteúdo do cliente.

## 1. O que o adaptador muda

O adaptador `serverlist-7662` é uma configuração **temporária de captura**, não um patch de distribuição. Ele
grava apenas o necessário para o cliente 7662 discar o `ECAP` em loopback e restaura os arquivos no fim.

| Arquivo | Tamanho local | O que o adaptador faz | O que não faz |
|---|---:|---|---|
| `WYD.exe` | 2.347.008 B | lê e mede `SHA-256` antes/depois; nunca escreve | não aplica patch, não altera versão, não distribui |
| `serverlist.bin` | 7.040 B | no grupo 1, grava a URL de status na célula 0 e `127.0.0.1` nas células 1 e 2; preserva os outros grupos e canais | não copia a árvore, não publica o arquivo, não inventa host/porta |
| `sn.bin` | 143 B | reconstrói o grupo 1 com o nome e os contadores existentes | não cria grupo novo, não mexe nos demais grupos |
| `Config.bin` | 30 B | **não lê e não escreve** | não interpreta os campos; o formato não é usado nesta fatia |

A build-alvo e o hash do executável são do [`registro-do-cliente.md`](../../registro-do-cliente.md); esta
página não duplica a identidade. A porta `8281` é fixa no cliente e a célula do canal carrega só o host,
conforme `X11`/`H4` e `crates/wyd-launcher/src/serverlist.rs`.

## 2. Backup e restauração

Antes da primeira escrita, o adaptador copia `serverlist.bin` e `sn.bin` para
`<sessão>/originais/` e grava `sha256.txt` com os hashes de antes. `stop`, `abort` e o comando
`restore` repõem os dois arquivos e conferem o hash de antes; divergência é erro, não aviso. O
`WYD.exe` é medido antes e depois, e `client_changed=true` invalida a sessão.

O adaptador recusa `--listen` fora de loopback e porta diferente de `8281`, e a CLI recusa
`--capture-root` dentro do worktree. O bruto e o backup ficam fora do repositório.

## 3. O que é prova

| Critério | Comando | Resultado esperado |
|---|---|---|
| adaptador sintético | `cargo test --manifest-path wyd-client/tools/Cargo.toml --locked` | 18 testes de unidade + 1 de integração; grupo 1 aponta para loopback, resto preservado, `restore` byte-exato |
| cópia dos bytes reais | o mesmo comando, quando `wyd-client/files/client` existe | teste condicional copia `serverlist.bin`/`sn.bin`, aplica, confere o grupo 1 e restaura os bytes originais; no CI a árvore não existe e o teste declara a ausência |
| patch do launcher | `cargo test --manifest-path crates/wyd-launcher/Cargo.toml --locked` | manifesto e aplicação com rollback verdes |
| gate curto | `make gate-fast` | PASS |

O teste condicional **não abre o cliente** e não substitui a captura real. Ele prova que o adaptador
não corrompe os dois arquivos de configuração quando aplicado a uma cópia byte-exata.

## 4. Limites

- Não há captura A1 real, segunda leitura nem golden; `LCLI-03` continua bloqueada como evidência.
- O cliente 7662 não foi aberto neste ciclo; a prova é sobre bytes, não sobre a tela ou o handshake.
- `Config.bin` não é alterado; qualquer mudança nele exigiria medição própria.
- Distribuição, patch público e redistribuição de conteúdo continuam congelados (`LCLI-05`).

## 5. Referências

- Issue #134 (WYDCLI-F1) e [`WYDCLI-F1.md`](../roadmap/WYDCLI-F1.md).
- [`WYDCLI-F2.md`](../roadmap/WYDCLI-F2.md) e `LCLI-03` em [`lacunas.md`](../../lacunas.md).
- [`roteiro-manual-de-captura-a1.md`](../planos/roteiro-manual-de-captura-a1.md) §4–§8.
- `crates/wyd-launcher/src/serverlist.rs` e `wyd-client/tools/src/adapters.rs`.
