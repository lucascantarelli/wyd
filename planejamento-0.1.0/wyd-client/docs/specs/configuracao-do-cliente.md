# Configuração do cliente — captura A1 e patch do `serverlist`

> Pergunta: "o que o adaptador de captura grava no cliente 7662, o que ele deliberadamente não toca e como sei que os bytes originais voltam?"
> Público: operador da captura, QA, `wyd-client` e `wyd-launcher`
> Dono: equipe do `wyd-client`
> Base: [`roteiro-manual-de-captura-a1.md`](../planos/roteiro-manual-de-captura-a1.md); [`endpoint-de-captura.md`](../../../wyd-server/docs/specs/endpoint-de-captura.md) §6.2; `LCLI-02`/`LCLI-04`; `crates/wyd-launcher/src/serverlist.rs`
> Revisado em: 2026-12-18

**Estado:** aceito (2026-12-04) — descritivo do comportamento já implementado; não cria contrato novo. Revisado em 2026-12-18 com a guarda de `--client-dir` já adaptado ou compartilhado entre sessões.

**Aceite:** o dono autorizou a execução da #134 nesta sessão. Esta página documenta o adaptador existente e o teste de regressão; não autoriza distribuição de conteúdo do cliente.

## 1. O que o adaptador muda

O adaptador `serverlist-7662` é uma configuração **temporária de captura**, não um patch de distribuição. Ele
grava apenas o necessário para o cliente 7662 discar o `ECAP` em loopback e restaura os arquivos no fim.

| Arquivo | Tamanho local | O que o adaptador faz | O que não faz |
|---|---:|---|---|
| `WYD.exe` | 2.347.008 B | lê e mede `SHA-256` antes/depois; nunca escreve | não aplica patch, não altera versão, não distribui |
| `serverlist.bin` | 7.040 B | no grupo 1, grava `http://<host>/serv00.htm` na célula 0 e `<host>` nas células 1 e 2 no modo padrão; com `--dois-canais`, grava `127.0.0.1` no canal 1 e `127.0.0.2` no canal 2 (`<host>` é o IP de escuta de cada cliente); preserva os outros grupos e os canais 3..10 do grupo 1 | não copia a árvore, não publica o arquivo, não inventa host/porta |
| `sn.bin` | 143 B | atualiza o grupo 1 com o nome e os contadores existentes; preserva os demais grupos | não cria grupo novo, não mexe nos demais grupos |
| `Config.bin` | 30 B | **não lê e não escreve** | não interpreta os campos; o formato não é usado nesta fatia |

A build-alvo e o hash do executável são do [`registro-do-cliente.md`](../../registro-do-cliente.md); esta
página não duplica a identidade. A porta `8281` é fixa no cliente e a célula do canal carrega só o host,
conforme `X11`/`H4` e `crates/wyd-launcher/src/serverlist.rs`.

## 2. Backup e restauração

Antes da primeira escrita, o adaptador copia `serverlist.bin` e `sn.bin` para
`<sessão>/originais/` e grava `sha256.txt` com os hashes de antes. `stop`, `abort` e o comando
`restore` repõem os dois arquivos e conferem o hash de antes; divergência é erro, não aviso. O
`WYD.exe` é medido antes e depois, e `client_changed=true` invalida a sessão.

O adaptador recusa `--listen` fora de loopback, IPv6 ou porta diferente de `8281`, e a CLI recusa
`--capture-root` dentro do worktree. O bruto e o backup ficam fora do repositório. Para dois clientes
simultâneos, cada cliente usa seu próprio diretório (`--client-dir`, com backup próprio) e uma escuta de
loopback distinta (`--listen 127.0.0.2:8281` no segundo); cada processo ECAP continua aceitando um cliente
e publica o `serv00.htm` no próprio IP de loopback.

A guarda de `--client-dir` roda antes de criar ou sobrescrever `<sessão>/originais/`: o adaptador recusa
um `serverlist.bin` cujo grupo 1 (status ou canais 1 e 2) já aponta para IPv4 de loopback, e a CLI recusa
o mesmo `--client-dir` registrado em outra sessão aberta sob o `--capture-root`. Assim o backup só grava
um `serverlist.bin` original, fora de loopback; a mensagem orienta restaurar o backup antes de iniciar
outra sessão.

**Dois canais:** com `--dois-canais`, `preparar_dois_canais` grava o status no IP de escuta do
cliente (`http://<host>/serv00.htm`) e os canais 1 e 2 em `127.0.0.1` e `127.0.0.2`,
respectivamente. O cliente A (`--listen 127.0.0.1:8281`) seleciona o canal 1 e o cliente B
(`--listen 127.0.0.2:8281`) seleciona o canal 2; o `serverlist.bin` misto é gerado pelo próprio
adaptador, sem geração externa ou substituição posterior. O `restore` continua
repondo o original do backup. O procedimento está em
[`roteiro-manual-de-captura-a1.md`](../planos/roteiro-manual-de-captura-a1.md) §12.

## 3. O que é prova

| Critério | Comando | Resultado esperado |
|---|---|---|
| adaptador sintético | `cargo test --manifest-path wyd-client/tools/Cargo.toml --locked` | testes de unidade e de integração; grupo 1 aponta para loopback (ou canal 1 `127.0.0.1`/canal 2 `127.0.0.2` com `--dois-canais`), resto preservado, `restore` byte-exato e guarda que recusa `--client-dir` já adaptado ou compartilhado entre duas sessões sem gravar backup em loopback |
| cópia dos bytes reais | o mesmo comando, quando `wyd-client/files/client` existe | teste condicional copia `serverlist.bin`/`sn.bin`, aplica, confere o grupo 1 e restaura os bytes originais; no CI a árvore não existe e o teste declara a ausência |
| patch do launcher | `cargo test --manifest-path crates/wyd-launcher/Cargo.toml --locked` | manifesto e aplicação com rollback verdes |
| verificação curto | `make doc-build` | PASS |

O teste condicional **não abre o cliente** e não substitui a captura real. Ele prova que o adaptador
não corrompe os dois arquivos de configuração quando aplicado a uma cópia byte-exata.

## 4. Limites

- `LCLI-03` fechou em 2026-12-16 como decisão de escopo/registro; as capturas reais foram executadas em 2026-12-20/21 (A1 completa em 2026-12-21; `registro-do-cliente.md` §7.3), mas não há segunda leitura nem golden, que seguem pendentes.
- O cliente 7662 não foi aberto neste ciclo; a prova é sobre bytes, não sobre a tela ou o handshake.
- `Config.bin` não é alterado; qualquer mudança nele exigiria medição própria.
- Distribuição, patch público e redistribuição de conteúdo continuam congelados (`LCLI-05`).

## 5. Referências

- Issue #134, sobre patch e configuração do cliente.
- `LCLI-02` e `LCLI-03` em [`lacunas.md`](../../lacunas.md).
- [`roteiro-manual-de-captura-a1.md`](../planos/roteiro-manual-de-captura-a1.md) §4–§8.
- `crates/wyd-launcher/src/serverlist.rs` e `wyd-client/tools/src/adapters.rs`.
