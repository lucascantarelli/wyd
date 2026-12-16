> Pergunta: "como o `wyd-launcher` prova manifesto, assinatura e patch sem inventar byte?"
> Público: QA e desenvolvedor do `wyd-launcher`
> Dono: equipe do wyd-launcher
> Base: `AGENTS.md` §8; `wyd-launcher-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-16

**Estado:** vigente (2026-12-16) — `L1`, `L2`, `L3`, `L4`, `L5` e `L6` executados; a suíte está implementada, sem `#[ignore]`; a última cobertura medida no CI foi 89,70% de linha em 2026-12-03 (não remedida nesta entrega).

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `tests/unidade.rs` | canonização RFC 8785, ciclo de assinatura em memória, vetor SHA-256 e decodificação `.wyt` | funções puras |
| Contrato | `tests/contrato.rs` | manifesto, assinatura, `Config.bin`, `serverlist.bin` dourado (encoder/decoder), schema publicado, guarda de pureza `modelo`/`domínio`/`aplicação` (sem `adaptador`/`api`), guarda de importação entre camadas e teto de 300 linhas reprovando por nome, casos de uso com dublês de porta, adaptadores implementando as portas e fronteira da API fina da UI com dublês, erro/progresso tipados e varredura do `main.rs` e da UI | JSON, `.sig`, `.bin`, schema e fontes versionadas |
| Integração | `tests/integracao.rs` | patch em disco e com dublê de `Fonte`, download por HTTP local, assinador como processo e roundtrip do `serverlist` | arquivos temporários, socket local, processo |
| Sistema | (n/a) | — | — |
| E2E | (n/a) | app nativo | — |
| Propriedade | (planejado) | fuzz de manifesto | corpus gerado |

**Medido em 2026-12-15 (`cargo test -p wyd-launcher -- --list`):** **3 alvos**, descobertos pelo Cargo
em `tests/<alvo>.rs` e sem `[[test]]` no manifesto; o assunto de cada um entra por `#[path] mod`.

| Alvo | Assuntos | Testes |
|---|---|---:|
| `unidade` | `rfc8785`, `ciclo-assinatura`, `hash`, `wyt` | 11 |
| `contrato` | `schema`, `serverlist_golden`, `assinatura`, `manifesto`, `config_jogo`, `modelo_dominio`, `aplicacao`, `adaptadores`, `interface`, `importacao` | 52 |
| `integracao` | `atualizacao`, `assinador`, `patch`, `patch_duble`, `serverlist_integracao` | 28 |

Os testes dos alvos mais os 67 de `src/` dão **158 testes** e **0** `#[ignore]`. A `L1` acrescentou
os vetores e recusas de `Config.bin` (`contrato/config_jogo.rs`), o vetor SHA-256
(`unidade/hash.rs`), o encoder do `serverlist` igual ao golden, recusas de grupo/canal/slot/nome e
o patch com dublê da porta `Fonte` (`integracao/patch_duble.rs`, sem socket). A `L2` acrescentou
`contrato/modelo_dominio.rs` (3): varre `src/modelo` e `src/dominio` contra `std::fs`, `std::net`,
`std::process`, `std::env`, `reqwest` e chamadas de arquivo/processo, e prova verificação,
integridade e canais com bytes/grade em memória. A `L3` acrescentou `contrato/aplicacao.rs` (9):
varre `modelo`, `dominio` e `aplicacao` contra as mesmas chamadas proibidas e prova verificação,
patch (sucesso, recusa e rollback), configuração e abertura com dublês em memória das portas
`Arquivo`, `Fonte` e `Processo`. A `L4` acrescentou `contrato/adaptadores.rs` (3): confere que os adaptadores concretos implementam as portas, que os drivers ficam em `src/adaptador/` e que não leem confiança nem ambiente; o relógio é substituído por dublê, e `ArquivoLocal` e `FonteDeDiretorio` são exercitados em diretório temporário. A `L5` acrescentou `contrato/interface.rs` (6): prova a API fina com `ArquivoMemoria`, `ProcessoFalso` e `FabricaFonte`/`Fonte` falsas — assinatura válida/inválida pelo fixture, assinatura ausente e UTF-8 inválido, estado e configuração pelas portas, abertura na ordem integridade → plano → configuração → processo com erros tipados (plano, divergência, elevação 740 e abertura), observador da integridade chamado uma única vez, atualização com `Progresso` tipado, `PlanoAtualizacao::assinatura_ausente` e recusa de patch —, e varre `crates/wyd-launcher-ui/src/main.rs` proibindo `TrustStore`, `verify`, `patch::aplicar`, `FonteHttp` e módulos antigos, garantindo que a UI importa só `wyd_launcher::api`. As guardas de pureza de `modelo_dominio.rs` e `aplicacao.rs` compartilham a varredura (`modelo_dominio.rs`) e proíbem `adaptador`/`api`, relógio, macros de ambiente e, em `modelo`/`domínio`, também `porta`/`aplicacao`. A `L6` acrescentou `contrato/importacao.rs` (3): varre `src/modelo`, `src/dominio` e `src/aplicacao` contra `crate::adaptador`/`adaptador::`/`crate::api`/`api::`, varre todos os `.rs` de `crates/wyd-launcher-ui/src` garantindo que só `wyd_launcher::api` é importado e reprova nomeando qualquer arquivo de `crates/wyd-launcher/src` acima de 300 linhas; os três arquivos acima do teto (`modelo/configuracao.rs` 679, `dominio/verificacao.rs` 391 e `dominio/assinatura.rs` 304) foram divididos em 14 módulos, todos ≤300 (maior `dominio/canonizacao.rs`, 262), preservando os 67 testes de `src/` e as fachadas. Antes eram 12
arquivos soltos, 14 binários e testes: o `patch_1_0_0.rs` saiu em 2026-12-11, com a decisão do
§5.4 de `ajustes-devops.md`, e levou os seus testes. Nenhum comportamento planejado ficou sem
alvo; a pasta `tests/propriedade/` continua só planejada, e o domínio `antiskip` da verificação reprova
`#[ignore]`.

`tests/fixtures/serverlist/golden-7662.bin` (7040 B) é a **fixture dourada** do `serverlist.bin`: gerada pelo gerador de referência do legado (`serverlist.mjs`, fora desta árvore) a partir de `tests/fixtures/serverlist/servers.txt`, com endereços de teste próprios e nenhum conteúdo do cliente, e verificada por `tests/contrato/serverlist_golden.rs` no CI. Ela dá um oráculo independente do encoder Rust sem versionar a árvore ignorada `wyd-client/files/`, que a `LCLI-05` mantém fora da distribuição; o gerador não está versionado nesta árvore, então a fixture versionada é a regressão.

A paridade com os arquivos reais do cliente 7662 — inclusive os `.wyt` de `wyd-client/files/client/`, arte do cliente em megabytes — é a ferramenta `cargo run --example paridade_cliente`, não um teste `#[ignore]`: ela falha nomeando o caminho quando o cliente está ausente. Copiar arquivos do cliente para `tests/` não é opção: a `LCLI-05` congela a distribuição e só dados e peças próprias entram no repositório. O domínio `antiskip` da verificação reprova `#[ignore]` em qualquer crate.

## O que cada teste precisa provar

1. **Manifesto:** JSON canônico; hash por arquivo; divergência reprova.
2. **Assinatura:** Ed25519 verificada antes de aplicar; chave errada reprova.
3. **Patch:** arquivo divergente não inicia; patch aplicado só com assinatura válida.
4. **Integridade:** arquivo ok/divergente/ausente classificado.
5. **Canais:** canal inválido recusado e lista vazia com estado vazio; canal fora do ar oculto e cache local (regra de `Q-LC-4`) seguem pendentes de implementação.
6. **Sem segredo no binário:** varredura de binário.
7. **Updater:** update disponível/indisponível.
8. **Fronteira da UI:** a UI importa só `wyd_launcher::api`, recebe erro e progresso tipados e não verifica assinatura nem aplica patch.
9. **Camadas e teto:** `modelo`, `dominio` e `aplicacao` não importam `adaptador` nem `api`; nenhum arquivo de `src/` passa de 300 linhas e a guarda reprova pelo nome do módulo.

## Isolamento

- Testes Rust com `cargo test`; arquivos temporários por teste.
- Fixtures por arquivo JSON versionado.
- Proibido `sleep` como sincronização.
- Cobertura mínima de 85% por capacidade.

## Fixtures byte-exatas

As fixtures vivem em `crates/wyd-launcher/tests/fixtures/` e são **byte-exatas**: o teste compara
bytes, não texto. `assinatura/manifest.json.sig` é a assinatura Ed25519 em hexadecimal sobre a forma
canônica RFC 8785 de `assinatura/manifest.json`, `chave-publica.hex` e `chave-errada.hex` são chaves
em hexadecimal, e `dados/tabela.bin` é a tabela cujo hash e tamanho o manifesto declara. Um `\n` a
mais no fim de qualquer uma delas muda o valor lido e reprova o teste sem que nenhuma linha de código
mude.

`dados/tabela.bin` não tem byte NUL, então o git não a reconhece como binária e `text=auto` a
trataria como texto. Por isso a exclusão é explícita, em dois lugares, e as duas precisam continuar
existindo:

- `.gitattributes`: `crates/wyd-launcher/tests/fixtures/** -text` impede a conversão de fim de linha
  no checkout.
- `.pre-commit-config.yaml`: `trailing-whitespace` e `end-of-file-fixer` excluem o mesmo caminho.

Não remova a exclusão nem “formate” a fixture: o valor esperado vem dos bytes. Fixture nova nasce da
geração com a chave de teste e é conferida pelo hash, não de edição manual.

## Comandos

```bash
cargo test --manifest-path crates/wyd-launcher/Cargo.toml --locked --all-targets
# Mesmo comando do job `coverage` do CI, que falha abaixo de 85% de linha.
cargo llvm-cov --manifest-path crates/wyd-launcher/Cargo.toml --fail-under-lines 85
```

## CI, cobertura e monitoramento

- **CI:** o job `clippy+unit` de `.github/workflows/ci.yml` roda `cargo fmt --manifest-path crates/wyd-launcher/Cargo.toml -- --check`, `cargo clippy --manifest-path crates/wyd-launcher/Cargo.toml --all-targets -- -D warnings` e `cargo test --manifest-path crates/wyd-launcher/Cargo.toml --locked --all-targets` em `ubuntu-latest`; `cargo deny` cobre o crate no job `audit e deny` do mesmo workflow. O núcleo é Rust puro (sem Tauri nem `cfg(windows)`), então fmt, clippy e teste rodam em Linux; só o empacotamento NSIS do instalador, quando existir, exige Windows.
- **Cobertura:** `cargo llvm-cov --fail-under-lines 85` é o piso, aplicado pelo job `cobertura` do `ci.yml` em `ubuntu-latest` desde 2026-11-27; medição de 2026-12-03: 89,70% de linha (981 linhas, 101 não cobertas). A cobertura de linha não substitui os comportamentos listados acima e `#[ignore]` exige issue dona e prazo. `wyd-db` passou a ter piso bloqueante no job `coverage-db` desde 2026-12-07 (`D-02 = B` executada).
- **Monitoramento:** Resultado da verificação de manifesto, hash divergente, falha de assinatura e update aplicado. Log local sem token nem conteúdo do jogador; não há telemetria remota por desenho.
- **Critério verificável:** o comando de teste e a verificação de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de manifesto, assinatura, patch e integridade verdes; `LLCH-01`–`LLCH-03` implementados; `LLCH-04` (instalador/updater) pendente; nenhuma lacuna de prova aberta.
