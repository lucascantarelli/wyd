> Pergunta: "quais unidades de código o `wyd-client` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-client`
> Dono: equipe do wyd-client

**Estado:** proposto.

## `build-identity`

- **Responsabilidade:** medir versão e hash do binário do cliente (build-alvo 7662 + SHA-256).
- **API:** `identify() -> BuildInfo`.
- **Invariantes:** build-alvo fixado; comparação entre builds segue não medida.
- **Depende de:** nenhum.
- **Testes:** hash estável; versão declarada.
- **Risco:** médio.

## `capture-tool`

- **Responsabilidade:** CLI Rust `wyd-captura` em `wyd-client/tools/` que orquestra a captura via ECAP e verifica a sessão; a captura real ainda depende do cliente 7662, operador e segunda leitura.
- **API:** `capture(scenario) -> CaptureResult`.
- **Invariantes:** escopo estreito; não implementa proxy/servidor/protocolo; só ambiente controlado; sem dado de jogador.
- **Depende de:** `wyd-server` (ECAP), `wyd-protocol`.
- **Testes:** captura em ambiente sintético; recusa se surgir dado real.
- **Risco:** alto — captura é prova.

## `anonymization`

- **Responsabilidade:** remover conta, nome, IP e chat antes de gravar.
- **API:** `anonymize(raw) -> frame`.
- **Invariantes:** nenhum dado pessoal em artefato versionado; anonimizar não substitui prevenção.
- **Depende de:** nenhum.
- **Testes:** frame sem PII; varredura de log.
- **Risco:** alto — privacidade.

## `ficha`

- **Responsabilidade:** ficha de captura: data, build, cenário, o que mediu, operador, QA.
- **API:** `write_ficha(capture) -> Ficha`.
- **Invariantes:** sem ficha, a captura é registro, não prova; segunda leitura por pessoa diferente.
- **Depende de:** `build-identity`, `anonymization`.
- **Testes:** ficha completa; segunda leitura assinada.
- **Risco:** médio.

## `golden`

- **Responsabilidade:** registrar golden `G-<familia>-<nn>` com origem declarada.
- **API:** `register_golden(frame)`.
- **Invariantes:** origem datada; nível de confiança; golden nunca inventado.
- **Depende de:** `ficha`, `wyd-protocol`.
- **Testes:** golden com origem; rejeição sem origem.
- **Risco:** alto — é a prova do fio.

## `patch-content`

- **Responsabilidade:** conteúdo do patch e `strdef.bin`.
- **API:** `list_patch_files() -> Vec<File>`.
- **Invariantes:** patch descreve exatamente os arquivos; sem redistribuição sem autorização.
- **Depende de:** `wyd-launcher` (contrato).
- **Testes:** lista candidata; verificação de hash.
- **Risco:** médio.

## `ip-rights`

- **Responsabilidade:** frente de direitos: inventário, pacote do pedido, usos pretendidos.
- **API:** `inventory()`, `request_package()`.
- **Invariantes:** distribuição congelada; nenhum conteúdo publicado sem autorização.
- **Depende de:** `docs/specs/propriedade-intelectual-e-distribuicao.md`.
- **Testes:** inventário completo; pacote não enviado.
- **Risco:** alto — legal.

## `http`

- **Responsabilidade:** cliente HTTP para portal/manifesto.
- **API:** `get(url) -> bytes`.
- **Invariantes:** timeout; sem segredo.
- **Depende de:** nenhum.
- **Testes:** timeout; erro de rede.
- **Risco:** baixo.

## Árvore de código e de teste

```text
src/ # planejamento; a CLI real está em wyd-client/tools/
├── build-identity/       # versão + hash
├── capture-tool/ # CLI Rust implementada em wyd-client/tools/
├── anonymization/        # remoção de PII
├── ficha/                # ficha de captura
├── golden/               # registro de golden
├── patch-content/        # conteúdo do patch
├── ip-rights/            # frente de direitos
└── http/                 # cliente HTTP
tests/
├── unitario/            # build-identity, anonymization
├── contrato/            # golden, ficha
├── integracao/          # captura local
├── sistema/             # (n/a)
├── e2e/                 # Playwright (AGENTS.md §8)
└── propriedade/         # fuzz de manifesto
```

*Página de arquitetura. A CLI `wyd-captura` está em `wyd-client/tools/` (membro do workspace, 51 testes verdes em 2026-12-18, com suporte a duas sessões de ECAP em loopbacks distintos, guarda que recusa `--client-dir` já adaptado ou compartilhado entre duas sessões antes de gravar o backup e cliente TCP de controle em `src/controle.rs` com prazos de conexão, escrita, leitura e total, teto de resposta de 64 KiB e `ErroControle` tipificado); o binário do cliente 7662 continua fora do git; o uso técnico foi autorizado por decisão do
dono e a captura real depende de operador e segunda leitura; `LCLI-03` fechou como decisão de escopo/registro em 2026-12-16 e a captura real segue evidência operacional pendente.*
