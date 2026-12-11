# Ajustes de DevOps — análise, decisões e plano

**Documento de trabalho.** Não é fonte de verdade do projeto. Serve para validar os achados e as
decisões antes de mexer no código. O que for aprovado entra em `planejamento-0.1.0/` (dono da
decisão) e no `AGENTS.md` (norma para agentes).

- **Data da medição:** 2026-12-11
- **Revisão:** 3 (incorpora as decisões recomendadas da §11)
- **Escopo:** testes Rust, testes Next.js, Makefile, pre-commit, CI e ferramentas de qualidade
- **Regra seguida:** só leitura. Nenhum arquivo de código, teste ou configuração foi alterado.

---

## 0. Revisão do usuário

| # | Achado original | Sua decisão | Efeito neste documento |
|---|---|---|---|
| 1 | Makefile perdeu 25 alvos | Remoção proposital; você vai refazer manualmente | Não restauro nada. O §6 é um **mapa** de alvos, não um patch |
| 2 | `make help` falha por `python` | Funciona no seu ambiente | Corrigido: não é P0. Ver §3.2 |
| 3 | `rust-test-e2e` inválido | É só um exemplo; definir o comando correto | Comando correto no §6.3 |
| 4 | Scripts do portal apontam para pasta errada | Será organizado depois | Adiado para a organização do portal (§5.2) |
| 5 | `test:e2e` não roda o E2E principal | Idem | Adiado para §5.2 |
| 6 | Separar unitário de integração | Como fazer? | Resposta no §4.1 |
| 7 | `--lib` ignora testes dos bins | Por quê? Como incluir? | Resposta no §4.2 |
| 8 | Nenhum alvo roda doctest | Como incluir e melhorar? | Resposta no §4.3 |
| 9 | Organização dos testes | **Prioridade máxima** | Proposta no §5 |
| 10 | Teste de contrato testa cópia do código | Analisar manter, melhorar ou remover | Análise no §3.10 |
| 11 | `patch_1_0_0.rs` passa sem medir | Remover | §3.11 |
| 12 | `url_setup`/`url_runtime` repetidos | Incluir no plano de organização | §5.3 |
| 13 | Fixtures em código de produção | Remover | §3.13 |
| 14 | Fixtures em cinco lugares | Resolver | §5.3 |
| 15 | `sleep` para sincronizar | Resolver | §3.15 |
| 16 | Nomenclatura misturada | Resolver | §5.1 |
| 17 | `contas.dev` solto na raiz | Resolver | §3.17 |
| 18 | `-j 4` fixo | Analisar o que melhorar | §7.1 |
| 19 | Testes do portal não existem | Criar base para evoluir | §7.3 |
| 20 | Banco por variável de ambiente | Planejar testcontainers | §7.2 |
| 21 | Cobertura sem piso no local | Corrigir comentário e comando | §6.4 |
| 22 | Makefile sem modo local/CI | Manter padrão: local no recipe, CI no comentário | §6.1 |
| 23 | `.PHONY` incompleto | Completar | §6.5 |
| 24 | Help frágil | Melhorar | §6.6 |
| 25 | Mensagem de erro pobre | Melhorar | §6.7 |
| 26 | Cobertura do portal sem uso | Ajustar e criar testes reais | §8.1 |
| 27 | Playwright não instalado | Resolver | §8.2 |

---

## 1. Como medi

Comandos de leitura usados:

```bash
ls -la; ls crates; ls wyd-portal
cat Makefile; cat Cargo.toml; cat wyd-portal/package.json
cat wyd-portal/vitest.config.ts; cat wyd-portal/biome.json
cat .pre-commit-config.yaml
cat .github/actions/testes-rust/action.yml
cat .github/actions/testes-pg/action.yml
cat .github/workflows/_cobertura.yml
find crates -path '*/tests/*' -name '*.rs'
grep -rE '^\s*#\[(test|tokio::test)' crates/*/tests
grep -rE '^\s*#\[(test|tokio::test)' crates/*/src
cargo metadata --no-deps --format-version 1
cargo test --help
cargo test -p wyd-core --test '*' --no-run
cargo test -p wyd-core --lib --bins --no-run
make help
npm run test:unit
npm run test:integration
```

O que **não** rodei: a suíte Rust completa, o build do portal (`npm run build`), o E2E do portal e os
testes com PostgreSQL. Não há banco preparado nesta sessão.

### Ambiente de Python

No Git Bash desta sessão, `python` é o atalho da Microsoft Store e falha com `Error 9009`. O `py`
funciona (Python 3.15.2). No seu ambiente o `make help` funciona. Portanto o help **não** é P0. Ele
continua em Python: o `make` do Windows roda em `cmd` e não tem `awk` (§6.6).

---

## 2. Estado atual medido

### 2.1 Workspace Rust

| Item | Medição |
|---|---|
| Membros | 10 crates em `crates/` + `wyd-client/tools` |
| Libs | 9 |
| Bins | 9 |
| Examples | 1 (`wyd-launcher`) |
| Alvos de teste | **54** |
| Funções de teste em `crates/*/tests/` | **349** |
| Funções de teste em `crates/*/src/` | **501** |
| Asserts em `crates/*/tests/` | 1431 |
| Núcleos da máquina | 8 |
| `cargo-nextest` | 0.9.152 instalado em 2026-12-11 (`cargo install cargo-nextest --locked`); antes não existia |
| `cargo-llvm-cov` | 0.9.1 instalado |

Alvos de teste por crate:

| Crate | Alvos |
|---|---|
| `wyd-admin` | 7: `auditoria`, `canais`, `conta`, `custodia`, `economia`, `integracao_pg`, `kick_broadcast` |
| `wyd-db` | 12: `contrato_api_migrate`, `contrato_api_provision`, `contrato_catalogo`, `contrato_migrations`, `provision_pg`, `reversibilidade_pg`, `runner_pg`, `sistema_pg`, `sistema_requisitos`, `sistema_sessoes`, `sistema_stack_caps`, `unidade` |
| `wyd-launcher` | 12: `assinador`, `assinatura`, `atualizacao`, `ciclo-assinatura`, `manifesto`, `patch`, `patch_1_0_0`, `rfc8785`, `schema`, `serverlist_golden`, `serverlist_integracao`, `wyt` |
| `wyd-server` | 10: `composicao`, `controle_http`, `delivery_pg`, `ecap`, `http_status`, `login_do_binario`, `monitoramento`, `peer_a1`, `processo`, `status` |
| `wyd-core` | 3: `classes`, `skills_quests`, `tick` |
| `wyd-protocol` | 3: `golden_pacotes`, `hardening_codec`, `integracao_roundtrip` |
| `wyd-sim` | 3: `contrato`, `fixtures_sim`, `propriedade` |
| `wyd-bots` | 2: `contrato`, `sistema` |
| `wyd-net` | 2: `carga`, `integracao` |
| `wyd-launcher-ui` | 0 |

### 2.2 Portal Next.js

| Item | Medição |
|---|---|
| Arquivos de teste Vitest | **0** |
| Pastas de teste | `tests/acessibilidade` (vazia), `tests/contrato`, `tests/e2e`, `tests/integracao` (vazia), `tests/unidade` (vazia, criada no passo 3) |
| Scripts | `test:unit` → `tests/unit` (não existe); `test:integration` → `tests/integration` (não existe); corrigidos no passo 3, ver §6.0.5 |
| E2E | 3 scripts Node, sem navegador: `run.mjs` (191 linhas), `planejamento.mjs` (1934), `fronteira-papel.mjs` (316) |
| Playwright | não instalado |
| Cobertura | `@vitest/coverage-v8`, sem `thresholds`, nunca rodou no CI |
| Lint/format | Biome 2.6.10 |
| Typecheck | `tsc --noEmit` |

### 2.3 Makefile

19 alvos hoje: `help`, `rust-fmt`, `rust-lint`, `rust-build`, `rust-test-unit`,
`rust-test-integration`, `rust-test-e2e`, `rust-cov`, `rust-cov-html`, `rust-test`, `next-fmt`,
`next-lint`, `next-typecheck`, `next-build`, `next-test-unit`, `next-test-integration`, `next-cov`,
`next-test-e2e`, `next-test`.

A remoção foi proposital. O §6 lista os alvos necessários para a nova organização, no mesmo padrão:
comando local no recipe, comando de CI/pre-commit no comentário.

### 2.4 Referências a alvos que não existem mais

| Alvo | Referências no repositório |
|---|---|
| `make gate` | 271 |
| `make gate-fast` | 140 (inclui o hook `pre-push`) |
| `make layout` | 44 |
| `make test` | 31 |
| `make rollback` | 23 |
| `make lint` | 15 |
| `make e2e-fronteira` | 14 (inclui o job `portal` do `ci.yml`) |

Esses números são o tamanho da dívida de documentação e CI que a reescrita manual precisa fechar.
Não são regressão: são o ponto de partida.

---

## 3. Achados revisados

### P0 — Revisado

#### 3.1 Alvos removidos de propósito

Não é regressão. O Makefile atual é a base da reescrita. O §6 define o que cada alvo deve fazer.

#### 3.2 `make help` e o Python

**Corrigido.** No seu ambiente o comando funciona. No Git Bash desta sessão, `python` é o atalho da
Store e falha; `py` funciona. O comentário errado do `rust-test-doc` (`# rust-test:`) já foi corrigido
no Makefile, e os 19 alvos aparecem. O que falta é remover as 11 linhas `# help:` repetidas (§6.6).
O gerador fica em Python, porque `awk` não existe no `make` do Windows.

#### 3.3 `rust-test-e2e` é um exemplo

**Corrigido.** O alvo é um rascunho. O comando correto está no §6.3. Ele depende de quais testes são
E2E de verdade: hoje só `crates/wyd-server/tests/e2e/processo.rs` sobe processo e faz HTTP real.

#### 3.4 e 3.5 Scripts do portal

Adiados. Serão definidos junto com a organização do portal (§5.2). O alvo é pasta de nível com nome
em português e script que aponta para a pasta certa.

### P1 — Organização

#### 3.6 `cargo test --tests` não é "só integração"

A documentação do Cargo diz que `--tests` seleciona "all targets that have the `test = true` manifest
flag set. By default this includes the library and binaries built as unittests, and integration
tests".

- <https://doc.rust-lang.org/stable/cargo/commands/cargo-test.html>
- <https://github.com/rust-lang/cargo/issues/10936>

Logo `make rust-test-integration` roda os unitários da lib e dos bins junto. A solução está no §4.1.

#### 3.7 `--lib` ignora os testes dos bins

`--lib` seleciona só o alvo `lib`. Cada bin é um alvo separado. A solução é `--bins` (ou os dois
juntos). Detalhe no §4.2.

#### 3.8 Nenhum alvo roda doctest

`--all-targets` não inclui doctests. O `cargo test --help` desta máquina confirma:
`--all-targets  Test all targets (does not include doctests)`. Solução no §4.3.

#### 3.9 A separação por pasta já existe no Rust, com outro nome

- Unitário: dentro de `src/`, porque precisa de acesso a item privado.
- Integração: `crates/<crate>/tests/`, cada arquivo é um crate separado.

O `crates/wyd-db` já usa o modelo certo: um alvo por nível (`tests/unidade/unidade.rs`,
`tests/sistema/sistema_pg.rs`, `tests/contrato/...`) com `#[path] mod`. É o modelo que o §5 replica
nas outras crates.

### P1 — Testes inflados, repetidos ou que não provam nada

#### 3.10 Teste de contrato que testa a própria cópia

`wyd-portal/tests/contrato/abuso-auth-portal.test.mjs` define `normalizeEmail` e `sha256Hex` dentro
do teste e valida essas funções locais. O `AB-13d` é `assert.ok(true, ...)`.

**Análise:** as funções reais existem e são exportadas em `wyd-portal/src/auth/auth.ts`. Mas
`auth.ts` importa `@/banco/db` no topo, que cria o pool. Importar `auth.ts` num teste unitário puxa
o banco.

**Decisão proposta:** extrair as duas funções puras para `wyd-portal/src/auth/identidade.ts`, sem
imports de banco. `auth.ts` passa a importar de lá. O teste passa a importar a função real e vira
`tests/unidade/auth/identidade.test.ts` (Vitest). O `AB-13d` sai. O que sobra de contrato de schema
(índice único em `token_hash`, `used_at`) fica em `tests/contrato/auth/abuso.test.ts` e é provado
contra o banco, não com `assert.ok(true)`.

Se a extração não for aceita, o teste deve ser removido: hoje ele não prova o código de produção.

#### 3.11 `patch_1_0_0.rs`

**Remover.** Ele depende de `wyd-client/files/`, que o git ignora. No CI ele imprime o motivo e
passa. O teste futuro deve usar uma fixture sintética commitada (três arquivos pequenos) e um
manifesto de teste, sem depender da árvore do cliente.

#### 3.12 Helpers duplicados

Sete arquivos de `crates/wyd-admin/tests/` repetem `url_setup()` e `url_runtime()` (8 ocorrências de
cada). Entra no plano do §5.3: um módulo `tests/suporte/banco.rs` por crate, ou um crate
`test-support` no workspace.

#### 3.13 Fixtures em código de produção

`crates/wyd-sim/src/fixtures` é `pub mod` na lib, não `#[cfg(test)]`. **Remover** do código de
produção. A fixture vive em `tests/suporte/fixtures/` ou no crate `test-support`.

#### 3.14 Fixtures em cinco lugares

- `crates/wyd-db/tests/resources/`
- `crates/wyd-db/tests/golden/`
- `crates/wyd-launcher/tests/fixtures/`
- `crates/wyd-protocol/tests/{fixtures,common}/`
- `crates/wyd-sim/tests/fixtures/` e `crates/wyd-sim/src/fixtures/`

**Decisão proposta:** um crate `test-support` no workspace para o que é código (helpers, banco,
polling) e `tests/suporte/fixtures/` por crate para o que é dado (JSON, SQL, golden). Regra: dado
que só um crate usa fica no crate; dado compartilhado sobe para `test-support/fixtures/`.

#### 3.15 `sleep` como sincronização

19 chamadas de `thread::sleep`/`tokio::time::sleep` em testes. Exemplos: `ecap.rs` espera 5 s;
`atualizacao.rs` espera 2 s.

**Solução:** helper `esperar_ate(cond, timeout)` em `test-support`, com poll de 10–50 ms e erro claro
no timeout. Nenhum `sleep` fixo. O teste falha rápido quando a condição nunca chega.

#### 3.16 Nomenclatura

Mistura português e inglês e separadores no mesmo crate:

- `patch.rs`, `patch_1_0_0.rs`, `ciclo-assinatura.rs`, `serverlist_golden.rs` (launcher)
- `atualizacao.rs`, `hardening.rs`, `sistema_pg.rs`, `http_status.rs` (outros)

**Regra proposta:** pasta = nível; arquivo = assunto em `snake_case` português; sem ID de issue; sem
hífen. Exemplos: `tests/sistema/sistema.rs`, `tests/contrato/contrato.rs`,
`tests/integracao/atualizacao.rs`.

#### 3.17 `contas.dev`

`crates/wyd-server/contas.dev` (hash argon2 de conta de teste) mora na raiz do crate. **Mover** para
`crates/wyd-server/tests/suporte/fixtures/contas.dev` e referenciar por `CARGO_MANIFEST_DIR`.

### P1 — Paralelismo e banco

#### 3.18 `-j 4` fixo

Correção técnica: em `cargo test`, `-j` controla os **jobs de compilação**, não a paralelização dos
testes. A execução dos testes é controlada por `--test-threads` (libtest) ou `RUST_TEST_THREADS`.
Com 8 núcleos, `-j 4` só deixa o build mais lento. Detalhe no §7.1.

#### 3.19 `--fileParallelism=false` no Vitest

Desliga o paralelismo da integração. Hoje é irrelevante, porque não há testes. Na nova base, o
paralelismo volta e cada teste usa schema próprio (§7.2).

#### 3.20 Banco por variável de ambiente

`crates/wyd-db/tests/comum/mod.rs` aceita `WYD_DB_TEST_URL` (service container) ou
`WYD_DB_TEST_CONTAINER` (`docker exec psql`). Sem nenhum dos dois, falha. Não há testcontainers.
Plano no §7.2.

#### 3.21 Cobertura

- CI: `cargo llvm-cov` com piso de 85% por crate, em `_cobertura.yml`.
- Local: `make rust-cov` sem piso, sem `--locked`.
- `make rust-cov-html` usa `--open` (abre navegador; ruim para agente e CI).

Correção no §6.4.

### P2 — Makefile e ferramentas

#### 3.22 Modo local e modo CI

Cada comentário descreve dois comandos; o alvo executa um só. O padrão correto (o que você pediu) é:
recipe = comando local; comentário = comando de CI/pre-commit. O §6.1 formaliza.

#### 3.23 `.PHONY`

Faltam `next-typecheck` e `next-cov`. Há duas linhas `# help:` seguidas no topo. Lista completa no §6.5.

#### 3.24 Help

O gerador é um one-liner Python. Ele funciona, mas depende de uma linha `# help: exibe esta ajuda`
repetida 11 vezes; a deduplicação dessa linha é uma regra especial dentro do one-liner. O comentário
errado do `rust-test-doc` já foi corrigido. A proposta do §6.6 mantém o Python e tira a repetição;
`awk` está fora, porque o `make` do Windows roda em `cmd` e falha com `CreateProcess(NULL, awk ...)`.

#### 3.25 Mensagem de erro

`make: *** [Makefile:91: rust-test] Error 1` não diz qual comando falhou. Solução no §6.7:
`SHELL := bash`, `.SHELLFLAGS` com `-e -u -o pipefail`, e eco do comando antes de rodar.

#### 3.26 Cobertura do portal

`vitest.config.ts` inclui `lib/**` e `app/**`, que não existem, não define `thresholds`, e o CI nunca
roda `vitest`. Correção no §8.1.

#### 3.27 Playwright

Não instalado. Só aparece como peer opcional no `package-lock.json`. Não há `playwright.config`, nem
`tests/e2e/*.spec.ts`. Plano no §8.2.

---

## 4. Respostas técnicas

### 4.1 Como separar unitário de integração e rodar só integração

**Sem nextest**, use os seletores de alvo do Cargo:

```bash
# unitário: lib + bins
cargo test --workspace --lib --bins

# integração: só alvos de tests/ (o glob é aceito pelo Cargo)
cargo test --workspace --test '*'

# doctests
cargo test --workspace --doc
```

Verificado nesta máquina:

```
$ cargo test -p wyd-core --test '*' --no-run
Executable tests\classes.rs
Executable tests\skills_quests.rs
Executable tests\tick.rs

$ cargo test -p wyd-core --lib --bins --no-run
Executable unittests src\lib.rs
```

O primeiro comando não inclui o unitário da lib; o segundo não inclui os alvos de `tests/`. É a
separação real.

Por que `--tests` não serve: ele inclui lib e bins compilados como unittest. O nome engana.

**Com nextest**, o filtro por tipo de binário é explícito:

```bash
# unitário: lib + bins
cargo nextest run --workspace -E 'kind(lib) + kind(bin)'

# integração: só tests/
cargo nextest run --workspace -E 'kind(test)'

# doctests: nextest não roda; comando separado
cargo test --workspace --doc
```

`kind(test)` = "Integration tests, typically in the `tests/` directory". `kind(lib)` = "Unit tests
for regular crates, typically in the `src/` directory under `#[cfg(test)]`". `kind(bin)` = tests
dentro de `[[bin]]`.

Fontes:

- <https://nexte.st/docs/filtersets/reference/>
- <https://nexte.st/docs/running/> (doctests não suportados)

**Recomendação:** adotar `cargo nextest` para unitário e integração, e manter `cargo test --doc` para
doctests. O nextest roda cada teste em processo próprio, o que resolve o isolamento de variável de
ambiente e de global entre testes. O `cargo test` fica como fallback para quem não tem o binário.

### 4.2 Por que `--lib` ignora os bins e como incluir

O Cargo trata `lib` e cada `bin` como alvos separados. `--lib` seleciona um alvo só. Os testes
unitários de um bin vivem dentro do próprio bin, em `#[cfg(test)] mod tests`. Para rodá-los:

```bash
# só bins
cargo test --workspace --bins

# lib + bins (unitário completo)
cargo test --workspace --lib --bins
```

Condições para o teste do bin aparecer:

- o bin tem `#[cfg(test)]` com `#[test]`;
- o alvo não tem `test = false` no `Cargo.toml`;
- o bin compila no perfil de teste.

No nextest, `kind(bin)` cobre esses testes. `kind(lib) + kind(bin)` é o unitário completo.

### 4.3 Como incluir e melhorar doctests

1. **Rodar:** `cargo test --workspace --doc`. `--all-targets` não inclui doctests.
2. **Criar:** todo item público (`pub fn`, `pub struct`, `pub enum`) ganha um bloco de exemplo:

   ````rust
   /// Normaliza o e-mail antes do lookup.
   ///
   /// ```
   /// # use wyd_core::email::normalizar;
   /// assert_eq!(normalizar("  Foo@Bar.COM "), "foo@bar.com");
   /// ```
   pub fn normalizar(email: &str) -> String { /* ... */ }
   ````

3. **Escolher a marcação certa:**
   - `no_run` para exemplo que precisa de rede, disco ou banco, mas deve compilar.
   - `compile_fail` para exemplo que deve falhar (prova de API segura).
   - `should_panic` quando o contrato é panic.
   - `ignore` só com motivo escrito.
4. **Cobertura:** `cargo llvm-cov --workspace --all-targets --doctests`. Sem `--doctests`, o doctest
   não entra no relatório.
5. **CI:** um passo separado `cargo test --workspace --doc --locked`. O nextest não roda doctest.
6. **Meta inicial:** um doctest por função pública de `wyd-core` e `wyd-protocol` (as crates sem IO).
   Não é meta de 100%; é meta de exemplo útil.

---

## 5. Organização dos testes (item 9 — prioridade máxima)

### 5.1 Rust: regra de nível

| Nível | Onde mora | O que prova | Precisa de |
|---|---|---|---|
| Unitário | `src/**/tests.rs` ou `src/**/tests/` com `#[cfg(test)]` | unidade isolada, inclusive item privado | nada |
| Unidade de API pública | `tests/unidade/` | função pura exportada, sem IO | nada |
| Integração | `tests/integracao/` | dois ou mais módulos/crates | nada externo |
| Sistema | `tests/sistema/` | schema, repositório, migrations | PostgreSQL |
| Contrato | `tests/contrato/` | golden, schema, formato de API | arquivo de golden |
| E2E | `tests/e2e/` | processo/binário real | binário compilado |
| Carga | `tests/carga/` | throughput/latência | rede/processo, `#[ignore]` por padrão |

**Estrutura por crate:**

```
crates/<crate>/
├── src/
│   ├── lib.rs
│   └── <mod>/
│       ├── mod.rs
│       └── tests.rs              # unitário, #[cfg(test)] mod tests;
└── tests/
    ├── suporte/                  # não é alvo: helpers, fixtures, banco
    │   ├── mod.rs
    │   ├── banco.rs
    │   ├── espera.rs             # esperar_ate, sem sleep fixo
    │   └── fixtures/
    ├── unidade/
    │   ├── unidade.rs            # alvo único do nível
    │   ├── <assunto>.rs
    │   └── <assunto>/            # subassunto, se precisar
    │       └── <caso>.rs
    ├── integracao/
    │   ├── integracao.rs         # alvo único do nível
    │   └── <assunto>.rs
    ├── sistema/
    │   ├── sistema.rs            # alvo único do nível
    │   └── <assunto>.rs
    ├── contrato/
    │   ├── contrato.rs
    │   └── <assunto>.rs
    └── e2e/
        ├── e2e.rs
        └── <assunto>.rs
```

O alvo do nível declara os assuntos com `#[path] mod`, como `wyd-db` já faz:

```rust
// tests/sistema/sistema.rs
#[path = "../suporte/mod.rs"]
mod suporte;

#[path = "repo.rs"]
mod repo;

#[path = "seeds.rs"]
mod seeds;
```

`Cargo.toml` da crate:

```toml
[[test]]
name = "unidade"
path = "tests/unidade/unidade.rs"

[[test]]
name = "integracao"
path = "tests/integracao/integracao.rs"

[[test]]
name = "sistema"
path = "tests/sistema/sistema.rs"

[[test]]
name = "contrato"
path = "tests/contrato/contrato.rs"

[[test]]
name = "e2e"
path = "tests/e2e/e2e.rs"
```

Vantagens: 5 alvos por crate em vez de 12; pasta = nível; assunto = arquivo; `tests/suporte` não vira
alvo; o filtro `--test '*'` continua separando integração do unitário.

**Custo:** um alvo por nível compartilha processo. Com `cargo test`, os testes do mesmo alvo rodam
em threads; variável de ambiente global pode colidir. Com nextest, cada teste é um processo. Para os
alvos de banco, cada teste usa schema próprio (§7.2).

**Decisão recomendada (P):** consolidar em um alvo por nível; ver §11.1. A consolidação depende do
nextest (§11.2) para isolar os testes.

### 5.2 Portal: regra de nível

```
wyd-portal/
├── src/
│   └── <mod>/
│       └── <arquivo>.ts
└── tests/
    ├── suporte/                  # helpers, fixtures, banco, servidor
    │   ├── banco.ts
    │   ├── servidor.ts
    │   └── fixtures/
    ├── unidade/
    │   └── auth/
    │       └── identidade.test.ts
    ├── integracao/
    │   └── auth/
    │       └── cadastro.test.ts
    ├── componente/
    │   └── <componente>.test.tsx
    ├── contrato/
    │   └── auth/
    │       └── abuso.test.ts
    └── e2e/
        ├── fluxo-conta.spec.ts
        ├── fronteira-papel.spec.ts
        └── planejamento.spec.ts
```

Regra de nome: pasta = nível; arquivo = `<assunto>.test.ts` (Vitest) ou `<assunto>.spec.ts`
(Playwright); sem ID de issue; `kebab-case` em português.

**Decisão recomendada (P):** português nos artefatos de teste; ver §11.6. O código de produção não
muda em massa.

`vitest.config.ts` com projetos por pasta:

```ts
import { defineConfig } from "vitest/config";
import tsconfigPaths from "vite-tsconfig-paths";

export default defineConfig({
  plugins: [tsconfigPaths()],
  test: {
    projects: [
      { test: { name: "unidade", include: ["tests/unidade/**/*.test.ts"], environment: "node" } },
      { test: { name: "integracao", include: ["tests/integracao/**/*.test.ts"], environment: "node" } },
      { test: { name: "componente", include: ["tests/componente/**/*.test.tsx"], environment: "jsdom" } },
      { test: { name: "contrato", include: ["tests/contrato/**/*.test.ts"], environment: "node" } },
    ],
    coverage: {
      provider: "v8",
      include: ["src/**"],
      exclude: ["src/app/**/layout.tsx", "src/app/**/page.tsx"],
      thresholds: { lines: 85, functions: 80, branches: 80, statements: 85 },
    },
  },
});
```

Scripts:

```json
"test:unit": "vitest run tests/unidade",
"test:integration": "vitest run tests/integracao",
"test:component": "vitest run tests/componente",
"test:contract": "vitest run tests/contrato",
"test:cov": "vitest run --coverage",
"test:e2e": "playwright test",
"test": "npm run test:unit && npm run test:integration && npm run test:contract && npm run test:e2e"
```

Introduzir Vitest e Playwright é decisão registrada (`escrever-testes` §Next.js): este documento
propõe, o `plano-de-testes.md` do portal aceita. Ver §11.4 e §11.5.

### 5.3 Suporte compartilhado

**Código (Rust):** crate `test-support` no workspace, `publish = false`, dependências de teste
(`testcontainers`, `sqlx`, `reqwest`, `tokio`). Exporta:

- `banco::TestDb` — container ou URL externa, migrations aplicadas, schema por teste.
- `espera::esperar_ate` — polling com timeout, sem `sleep` fixo.
- `fixtures::carregar` — leitura de JSON/SQL por caminho relativo ao crate.
- `processo::Servidor` — sobe/derruba binário, escolhe porta livre, espera `/health`.

**Dado (fixtures):** `tests/suporte/fixtures/` no crate que usa. O que for compartilhado sobe para
`test-support/fixtures/`.

**Portal:** `tests/suporte/` com `banco.ts` (schema por teste), `servidor.ts` (sobe Next em porta
livre), `fixtures/` (JSON de conta, token, sessão).

### 5.4 Mapa de migração por crate

| Crate | Alvos hoje | Alvos novos | Observação |
|---|---|---|---|
| `wyd-admin` | 7 | `sistema` | Todos usam PG; `url_setup`/`url_runtime` vão para `tests/suporte/banco.rs` |
| `wyd-db` | 12 | `unidade`, `sistema`, `contrato` | Já tem a estrutura; só consolida os 12 em 3 alvos |
| `wyd-launcher` | 12 | `unidade`, `contrato`, `integracao` | `patch_1_0_0` sai; `serverlist_golden` vai para contrato |
| `wyd-server` | 10 | `integracao`, `sistema`, `e2e` | `processo` é o E2E; `delivery_pg` é sistema |
| `wyd-core` | 3 | `unidade` | API pública pura |
| `wyd-protocol` | 3 | `unidade`, `contrato`, `integracao` | `golden_pacotes` → contrato; `roundtrip` → integração |
| `wyd-sim` | 3 | `unidade`, `contrato` | `fixtures_sim` → unidade; `propriedade` → unidade |
| `wyd-bots` | 2 | `integracao`, `sistema` | Classificar pelo conteúdo |
| `wyd-net` | 2 | `integracao`, `carga` | `carga` fica `#[ignore]` |
| `wyd-launcher-ui` | 0 | — | Criar `tests/` quando houver teste de UI |

A classificação de `wyd-launcher`, `wyd-server` e `wyd-bots` precisa de leitura arquivo a arquivo no
passo 3. A regra é: abre PG → `sistema`; sobe processo → `e2e`; só compõe módulos → `integracao`; só
lê golden/schema → `contrato`; API pública pura → `unidade`.

### 5.5 Fase 3.2 executada no `wyd-db` (2026-12-11)

Os 12 alvos viraram **3**, um por nível, na primeira rodada; a §5.5.1 divide o nível `sistema` por
estado de banco, e o estado final é **6** alvos. Medido (`V`, 2026-12-11).

| Item | Antes | Depois |
|---|---|---|
| Alvos de teste | 12 blocos `[[test]]` | `unidade`, `sistema`, `contrato`; **nenhum** `[[test]]` |
| Agregadores | `tests/unidade/unidade.rs` e um arquivo por assunto | `tests/unidade.rs`, `tests/sistema.rs` e `tests/contrato.rs`, com `#[path] mod` para os assuntos |
| Descoberta | manifesto | Cargo descobre `tests/<nível>.rs`; bloco `[[test]]` deixa de ser necessário |

O agregador fica em `tests/<nível>.rs`, e não em `tests/<nível>/<nível>.rs` como o exemplo do §5.1
mostra. Motivo: no primeiro caminho o Cargo descobre o alvo sozinho, e o `[[test]]` que sobraria
apontaria só caminho — exatamente o que a fase pediu para remover.

**Medição, `make rust-test-integration`:**

| Medida | Antes (12 alvos) | Depois (3 alvos) |
|---|---|---|
| Binários de teste no workspace | 54 | **45** |
| Tempo do nextest | 20,37 s | 24,69 s |

Nenhum teste foi perdido: a soma dos alvos por nível no crate fecha o mesmo total de antes; a
contagem mora em §5.6. A divisão passa/falha de ambiente daquele dia mora em §5.6,
com a data — este log não repete o valor. As falhas continuam sendo `WYD_DB_TEST_URL` e
`WYD_ADMIN_TEST_URL` ausentes; a lista de nomes ganhou o prefixo do nível (`wyd-db::sistema …`).

**Gate ajustado:** `alvos.py` lia só `[[test]]` do manifesto e reprovava o crate sem bloco. Agora ele
lê também `tests/<nome>.rs`, como o Cargo faz. `test_alvos.py` ganhou
`test_alvo_por_nivel_sem_bloco_test`, com fixture sem `[[test]]`: 14 casos, todos verdes.

#### 5.5.1 Divisão por estado de banco (2026-12-11)

Um alvo `sistema` só não serve: `provision_pg` precisa de cluster **sem** papéis,
`reversibilidade_pg` de base **vazia** e `runner_pg` de URL com `wyd_migrator`. Rodar tudo num job só
troca dados entre os cenários. O nível ficou dividido por estado (`V`, 2026-12-11).

| Alvo | Assuntos | Estado de banco |
|---|---|---|
| `unidade` | camadas puras | nenhum |
| `contrato` | 4 contratos | nenhum |
| `sistema` | `sistema_pg`, `sistema_sessoes`, `sistema_requisitos`, `sistema_stack_caps` | base migrada com papéis |
| `reversibilidade` | `reversibilidade_pg` | base vazia |
| `runner` | `runner_pg` | `WYD_DB_TEST_URL` com `wyd_migrator` |
| `provision` | `provision_pg` | cluster sem papéis |

Medido: `cargo nextest list -p wyd-db` lista os seis alvos (`unidade`, `contrato`, `sistema`,
`reversibilidade`, `runner`, `provision`) e a soma fecha o mesmo total de antes. `make
rust-test-integration` → **48 binários** (eram 45 com 3 alvos), 24,65 s; contagens em §5.6.

**Citações migradas.** As 73 citações de comando viraram o nome do alvo novo: `--test sistema`,
`--test contrato`, `--test reversibilidade`, `--test runner`, `--test provision`. O CI ficou com um
job por alvo e estado no `pg`: `schema` (`sistema`), `reversibility` (`reversibilidade`), `runner`,
`provision` e `admin`. Os três jobs antigos `schema`, `sessoes` e `caps` viraram um: com um alvo só,
ele rodaria a mesma coisa três vezes.

**Gate:** `alvos`, `antiskip` e `capacidades` voltaram a verde. `capacidades.py` lia só `[[test]]`;
agora lê também `tests/<alvo>.rs`, como o `alvos.py`. A tabela de `specs/index.md` §2 foi reescrita
com os 6 alvos e o caminho relativo a `tests/`, e `capacidades.md` §7 passou a declarar 6 alvos e 3 na
matriz, com a frase de isenção para `unidade`, `provision` e `reversibilidade`.

**Ainda vermelho no gate, sem relação com esta fatia:** `layout` (13 desvios: `tasks.json` e
`launch.json` chamam alvos do `Makefile` antigo; `package.json` e `package-lock.json` soltos na raiz),
`provas` (skills citam `make test-gate`, `make gate-fast` e `make lint`) e `rotulos` (`.cargo/` em
`AREAS` sem pasta na árvore).

#### 5.5.2 Lote do `wyd-launcher` (2026-12-11)

O `wyd-launcher` tinha 12 alvos soltos em `tests/` e nenhum `[[test]]` no manifesto. A classificação
saiu do conteúdo de cada arquivo, pela regra do §5.4 (`V`, 2026-12-11).

| Alvo | Assuntos | Testes |
|---|---|---:|
| `unidade` | `rfc8785`, `ciclo-assinatura`, `wyt` | 10 |
| `contrato` | `schema`, `serverlist_golden`, `assinatura`, `manifesto` | 23 |
| `integracao` | `atualizacao`, `assinador`, `patch`, `serverlist_integracao` | 23 |

- `unidade`: só API pública, sem arquivo, rede nem processo.
- `contrato`: lê fixture, golden ou schema publicado.
- `integracao`: compõe módulos, usa disco temporário, socket local (`127.0.0.1`) ou processo filho.
- `patch_1_0_0.rs` apagado, como o §5.4 já previa: dependia da árvore ignorada `wyd-client/files/`, que
  a `LCLI-05` mantém fora da distribuição. Levou os seus 3 testes.

**Medição, `cargo nextest run -p wyd-launcher`:**

| Medida | Antes (12 alvos) | Depois (3 alvos) |
|---|---:|---:|
| Binários de teste | 14 | **5** |
| Testes executados | 126 | **123** |
| Passam | 126 | **123** |
| Tempo | 3,963 s | **3,770 s** |

A diferença de 3 é exatamente o `patch_1_0_0`; nenhum outro teste mudou de nome nem de conteúdo. Os 56
testes dos agregadores mais os 67 de `src/` dão 123. Os dois `include_*!` que liam `fixtures/`
(`manifesto.rs` e `serverlist_golden.rs`) passaram a usar `../fixtures/…`, porque o arquivo mudou de
pasta e o caminho é relativo ao arquivo.

**Citações migradas:** `.vscode/launch.json` (4 configurações, incluindo os 3 nomes antigos do
`wyd-db`), as páginas de `planejamento-0.1.0/wyd-launcher/`, `WYDCLI-F1.md`, `WYDLCH-F3.md`,
`estrategia-de-testes.md`, `componentes.md`, o ADR-LCH-0001 e a tabela do §5 de
`manifesto-e-patch.md` (a linha do `patch_1_0_0` agora diz que o alvo saiu).

#### 5.5.3 `tasks.json`, `launch.json` e os arquivos soltos da raiz (2026-12-11)

O `Makefile` passou a ter **19 alvos** (`help`, `rust-*` e `next-*`), sem `gate`, `gate-fast`,
`layout`, `test-gate`, `fmt`, `lint`, `test`, `db-up` nem `db-down`. O `.vscode/` ficou para trás e o
domínio `layout` acusava 11 desvios.

**`tasks.json`:** reescrito com 24 tasks. Cada uma chama um alvo que existe hoje, um
`cargo --manifest-path crates/${input:crate}/Cargo.toml` ou o `bash` do `db-schema-local.sh` — os três
formatos que o gate `ide` prova. Saíram as tasks dos alvos que não existem mais.

- `rust-test-e2e` ficou de fora: o alvo ainda tem `<app>` de exemplo e não executa nada.
- O picker ganhou `wyd-launcher-ui`, porque o `Makefile` novo não tem `UI_EXCLUIDA` e o gate exige
  que o picker seja igual aos crates de `crates/`.
- `launch.json` só precisou do mesmo picker e dos comentários: os 4 alvos `--test`
  (`sistema`, `runner`, `reversibilidade`, `contrato`) já existiam.

**`package.json` e `package-lock.json` da raiz:** não voltam. O `wyd-portal` é dono do manifesto e do
lock, tem `@playwright/test` e roda o E2E por `node tests/e2e/run.mjs`. Nada no repositório cita os
arquivos da raiz — o `grep` por `@playwright/test`, `npx playwright` e `package-lock` em `.vscode/`,
`wyd-ops/scripts/`, `.github/workflows/` e `.github/actions/` não achou nada.

**Medido:** `layout` verde (`V`, 2026-12-11). Continuam vermelhos `provas` (skills citam `make
test-gate`, `make gate-fast`, `make lint` e `make test`, que o `Makefile` novo não tem) e `rotulos`
(`.cargo/` em `AREAS`).

#### 5.6 Estrutura de `tests/` de todos os crates (2026-12-11)

O padrão ficou fechado em `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §3.1, com a
tabela de cada crate em §3.2. A regra é: **um alvo por nível**, `tests/<nível>.rs` como agregador e
`tests/<nível>/<assunto>.rs` por domínio. Nível com um assunto só não ganha pasta. Alvo extra só quando
há estado próprio (banco vazio, papel, cluster sem papéis, carga, processo).

O que estava incoerente e foi corrigido:

| Crate | Antes | Agora |
|---|---|---|
| `wyd-core` | 3 alvos de domínio (`classes`, `skills_quests`, `tick`) | `unidade` com 3 assuntos |
| `wyd-sim` | `contrato`, `fixtures_sim`, `propriedade` | `contrato` (`formulas`, `fixtures`) e `propriedade` |
| `wyd-protocol` | `[[test]]` com `golden/pacotes`, `hardening`, `integracao/roundtrip` e `common/` | `contrato` (`pacotes`, `limites`) e `integracao` (`roundtrip`); `comum/` |
| `wyd-server` | 10 alvos soltos por assunto | `contrato`, `integracao`, `sistema` e `e2e` |
| `wyd-db` | `runner_pg`, `provision_pg` e `reversibilidade_pg` na pasta `sistema/` | pasta do próprio alvo |
| `wyd-client/tools` | 1 alvo `start_duplicado` e **fora do workspace** | `integracao`; entrou em `members` |
| `wyd-admin` | 1 alvo | skeleton `contrato` e assunto `papel` criados |

O `make rust-lint` passou a usar `-- -D warnings` e o `make rust-test-e2e` deixou de ter `<app>`: roda
`cargo nextest run --workspace --all-features -E "binary(e2e)"`.

**Medição, `cargo nextest` por crate (`V`, 2026-12-11):**

| Crate | Antes (testes/binários) | Depois |
|---|---|---|
| `wyd-core` | 29 / 4 | 29 / 2 |
| `wyd-sim` | 33 / 4 | 33 / 3 |
| `wyd-protocol` | 79 / 4 | 79 / 3 |
| `wyd-server` | 91 / 14 | 91 / 8 |
| `wyd-db` | 228 / 9 | 228 / 9 |
| `wyd-admin` | 194 / 3 | 194 / 4 (skeleton `contrato`) |
| `wyd-captura` | não rodava | 33 / 2 |

Nenhum teste foi perdido; só mudou o binário em que ele roda.

**`make rust-*`:** `rust-fmt`, `rust-lint` (0 avisos), `rust-build`, `rust-test-unit`,
`rust-test-doc` e `rust-test-e2e` saem com 0; as contagens de cada alvo estão em §5.6. `rust-cov` e `rust-cov-html` gravam com
`--ignore-run-fail`.

**Integração sem banco (`V`, 2026-12-11).** O alvo não despeja mais uma parede de vermelhos de
ambiente sem explicação:
`make rust-test-integration` chama `wyd-ops/scripts/ci/testes-de-integracao.sh`, que lista a suíte
e separa o que fica fora dos alvos de banco do que está dentro deles; sem `WYD_DB_TEST_URL` e
`WYD_ADMIN_TEST_URL` não executa nada, sai com 2 e mostra o caminho local (`docker compose up -d db`,
`db-schema-local.sh`, os DSNs do `.env.example`). Com as duas DSNs, o script executa o `nextest`
completo e propaga o código de saída.

**Medição de 2026-12-11 — o único lugar do repositório onde estas contagens de teste moram:** 347 testes
em `kind(test)`, 192 fora dos alvos de banco, 155 dentro deles (146 reprovam sem DSN; 9 conferem arquivo
ou schema e passam). O script não copia esta linha: ele deriva total e divisão a cada execução, e a
metade que reprova só se sabe rodando, porque depende do código de cada teste, não do nome do alvo.
Quando a suíte mudar, atualize **só** este parágrafo, com a data nova. Nenhum teste foi filtrado,
desligado ou reclassificado; a regra “reprova, não pula” continua no código dos testes de banco.

Os mesmos 347, por crate, contam só os alvos de `tests/`; os `#[cfg(test)]` de `src/` entram na
execução de unidade, também nesta data:

| Crate | Testes em `tests/` |
|---|---|
| `wyd-admin` | 81 |
| `wyd-bots` | 6 |
| `wyd-captura` | 1 |
| `wyd-core` | 11 |
| `wyd-db` | 124 |
| `wyd-launcher` | 56 |
| `wyd-net` | 7 |
| `wyd-protocol` | 22 |
| `wyd-server` | 27 |
| `wyd-sim` | 12 |
| **total** | **347** |

`rust-test-unit` roda **532** testes de lib e bin, `rust-test-e2e` roda **3**, e `make test-gate` roda a
suíte Python do CLI — todas as contagens de teste do repositório vivem nesta seção, e nenhuma página
de planejamento repete o número: ela cita `ajustes-devops.md` §5.6.

**Fachada do `Makefile` (2026-12-11).** O `Makefile` perdeu alvos que `AGENTS.md` §9 e as skills
citam. Voltaram, com o comando real do CLI: `layout` (`gate check layout`), `gate-fast`
(`gate fast`), `gate` (`gate full`), `test-gate` (`pytest wyd-ops/tests -q`), `lint`
(`rust-lint` + `next-lint`), `test` (`rust-test-unit` + `rust-test-integration` + `rust-test-doc` +
`next-test`) e `rollback TAG=<sha>` (`pull` + `up --no-build` do serviço `docs`, sem construir).

**`provas` e `rotulos` verdes.** `rotulos` reprovava `.cargo/` em `AREAS` sem pasta na árvore: o
prefixo saiu de `pr.metadata` (a pasta não existe). `provas` reprovava `make gate-fast`, `gate`,
`layout`, `test-gate`, `lint`, `test` e `rollback` nas skills: os alvos voltaram ao `Makefile`. O
teste `test_repo_nao_tem_nome_solto_sem_alvo` foi recontado de `(59, 10, 2)` para `(53, 16, 2)` porque
`wyd-portal/AGENTS.md` entrou no repositório e agora é homônimo do `AGENTS.md` da raiz — a contagem
mudou de balde, a verificação não foi relaxada.

---

## 6. Makefile: o que já está e o que é proposta

### 6.0 Estado atual vs. proposta (medido em 2026-12-11)

Os alvos foram executados em sequência, na ordem da tabela, com `cargo 1.100.1` e `node 26.13.0`
(`V`, 2026-12-11). Legenda: **ok** = rodou e passou; **falha** = rodou e parou com erro;
**parcial** = roda, mas não entrega o nível; **falta** = só existe na proposta.

**Placar: 5 passam, 14 falham.**

| Alvo | Makefile atual | Medido | Proposta |
|---|---|---|---|
| `help` | `python -c ...`; 11 linhas `# help:` | **falha**: `Error 9009` (Python da Store neste shell); com `PYTHON=py`: 19 alvos, exit 0 | remover as `# help:` repetidas; gerador Python (§6.0.2) |
| `rust-fmt` | `cargo fmt --all` | **ok**; `--check` já limpo, nenhum arquivo mudou | — |
| `rust-lint` | `cargo clippy --workspace --all-targets` | **ok**, 2,98 s | — |
| `rust-build` | `cargo check --workspace --all-targets` | **ok**, 5,68 s | — |
| `rust-test-unit` | `cargo test --lib --workspace --bins -j 8` | **ok**: 500 testes, 0 falhas | nextest `kind(lib) + kind(bin)` |
| `rust-test-integration` | `cargo test --tests --workspace --all-targets` | **falha**: para em `wyd-db/provision_pg` (`WYD_DB_TEST_URL` ausente) | `--test '*' --all-features --no-fail-fast` (§6.0.2) |
| `rust-test-e2e` | `<app>`, `<app2>`, `--test e2e/**/*` | **falha**: `sh: app: No such file or directory` | nextest `binary(processo)` (§6.3) |
| `rust-test-doc` | `cargo test --workspace --doc` | **ok**; roda, mas 0 doctests no workspace | manter; comentário já correto |
| `rust-test` | não existe | **falta** | agrega unit + integration + doc + e2e |
| `rust-cov` | `cargo llvm-cov --workspace --lcov ...` | **falha**: para no mesmo `provision_pg`; não grava `target/lcov.info` | `--all-targets --doctests` (§6.4) |
| `rust-cov-html` | `cargo llvm-cov --workspace --html --output-path target/cov-html` | **falha** de imediato: `--output-path may not be used together with --html` | `--html --output-dir` (§6.0.2) |
| `next-fmt` | `npm --prefix wyd-portal run format` | **falha**: 834 arquivos, 2 erros de parse em `.next/` | `"root": true` (§6.0.2) |
| `next-lint` | `npm --prefix wyd-portal run lint` | **falha**: 31.069 warnings; diagnóstico em `.next/types/validator.ts` | `"root": true` (§6.0.2) |
| `next-typecheck` | `npm --prefix wyd-portal run typecheck` | **falha**: 85 erros TS (41 em `.next/types/`, 44 em `src/`); hoje **0**, exit 0 (§6.0.4) | corrigir os 44 de `src/`; tirar `.next` do `tsconfig` |
| `next-build` | `npm --prefix wyd-portal run build` | **falha**: `Failed to type check` | depende do typecheck; não medido de novo |
| `next-test-unit` | `npm run test:unit` → `tests/unit` | **falha**: pasta não existe | `tests/unidade` (passo 3) |
| `next-test-integration` | `test:integration` + `test:contrato:abuso` | **falha**: `tests/integration` não existe; a 2ª linha não roda | `tests/integracao` (passo 3) |
| `next-test-e2e` | `npm run test:e2e` → `run.mjs` | **falha**: `DATABASE_URL é obrigatória para o E2E` | Playwright + specs (§8.2) |
| `next-cov` | `npm run test:cov` | **falha**: Vitest pega `tests/contrato/abuso-auth-portal.test.mjs`: `No test suite found` | 85% linha; `.PHONY` (§8.1) |
| `next-test` | agrega unit + integration + e2e | **falha**: mesmo erro do `next-cov` | — |

**Passam (5):** `rust-fmt`, `rust-lint`, `rust-build`, `rust-test-unit` e `rust-test-doc`.

**Falham (14):** `help`, `rust-test-integration`, `rust-test-e2e`, `rust-cov`, `rust-cov-html`,
`next-fmt`, `next-lint`, `next-typecheck`, `next-build`, `next-test-unit`, `next-test-integration`,
`next-test-e2e`, `next-cov` e `next-test`.

**Falta:** `rust-test` (agregado) e as entradas de `.PHONY` para `next-typecheck` e `next-cov`.

**Seus ajustes recentes:** `rust-test-unit` ganhou `--bins` e perdeu o `-E`; agora roda e passa
(`V`, 2026-12-11). `rust-test` virou `rust-test-doc`, com `--doc` e comentário próprio; o alvo roda.
Os dois estão certos.

#### 6.0.1 Defeitos medidos que a proposta ainda não cobria

1. **`--test '*'` sozinho não roda neste workspace.** Os 7 alvos de `crates/wyd-admin` declaram
   `required-features = ["pg"]` (`Cargo.toml` 27–57). O Cargo recusa com
   `error: target 'auditoria' in package 'wyd-admin' requires the features: 'pg'`
   (`V`, 2026-12-11). Com `--all-features` o comando aceita: 54 alvos, nenhum unitário de lib ou bin
   (`V`, 2026-12-11). Receita: `cargo test --workspace --test '*' --all-features --no-fail-fast`.
2. **O cargo para no primeiro binário que falha.** Sem `--no-fail-fast`, `rust-test-integration` e
   `rust-cov` terminam em `wyd-db/provision_pg` e não executam `wyd-launcher`, `wyd-protocol`,
   `wyd-server`, `wyd-sim` nem `wyd-net` (`V`, 2026-12-11). O `--no-fail-fast` roda todos os alvos e
   soma as falhas no fim.
3. **`rust-cov-html` usa o seletor de saída errado.** `error: --output-path may not be used together
   with --html` (`V`, 2026-12-11), falha em menos de 1 s. Para HTML o `cargo llvm-cov` pede
   `--output-dir`; `--output-path` vale para `--lcov`, `--cobertura` e afins.
4. **O `biome.json` do portal era ignorado (`root: false`).** O Biome não usava o arquivo e aplicava o
   padrão, então `next-lint` lia `.next/types/validator.ts` (31.069 warnings) e `next-fmt` formatava
   834 arquivos, incluindo `.next/`, e parava com 2 erros de parse num chunk gerado
   (`V`, 2026-12-11). Com `"root": true` o arquivo vale e a exclusão `!**/.next` basta; o padrão
   `!**/.next/**` não é necessário e faz a regra `lint/suspicious/useBiomeIgnoreFolder` reclamar.
5. **O `tsconfig.json` inclui tipos gerados.** O `include` tem `.next/types/**/*.ts` e
   `.next/dev/types/**/*.ts`; 41 dos 85 erros de `next-typecheck` vêm de
   `.next/types/validator.ts` (`V`, 2026-12-11). Limpar `.next` e regenerar antes do typecheck, ou
   deixar o `next build` gerar os tipos, resolve essa parte.

**Lacuna da proposta:** `tests/componente` e o script `test:component` aparecem no §5.2, mas não há
alvo `next-test-component` no Makefile nem no §6.2. Fechar no passo 3.

#### 6.0.2 Correções já aplicadas nos arquivos

Feitas em 2026-12-11 (`V`). Não dependem da árvore de testes.

1. **`Makefile` — `rust-test-integration`**: `--test '*' --workspace --all-features --no-fail-fast`.
   Medido: 54 alvos, 39 ok, 15 falham por falta de banco; todos os crates rodam.
2. **`Makefile` — `rust-cov` e `rust-cov-html`**: ganharam `--all-features --no-fail-fast`;
   `rust-cov-html` usa `--html --output-dir target/cov-html`. O erro de flag sumiu. A execução ainda
   termina com falha por banco e não grava `target/cov-html/index.html`.
3. **`Makefile` — `help`**: voltou ao one-liner Python com `$(PYTHON)`. Medido: `PYTHON=py make help`
   lista 19 alvos, exit 0.
4. **`wyd-portal/biome.json`**: `"root": true`. A causa não era `!**/.next`: com `root: false` o Biome
   ignora o arquivo inteiro e usa o padrão. O padrão de exclusão ficou `!**/.next`, o canônico (a
   regra `lint/suspicious/useBiomeIgnoreFolder` recusa `!**/.next/**`).
5. **`wyd-portal/biome.json` — formato (80, escolhido pelo dono)**: `indentStyle: "tab"` está
   aplicado, porque o código usa tab. A largura ficou em **80**: o dono escolheu essa opção em
   2026-12-11. Custo das duas opções, medido (`V`, 2026-12-11):
   - **80, sem reescrever arquivo:** 0 arquivos de `src/` e `tests/` mudam. Só o `tsconfig.json` foi
     reformatado. `biome format .` passa nos 102 arquivos. Contrapartida: a largura nominal cai de 100
     para 80.
   - **100, com `next-fmt` uma vez:** 73 arquivos de `src/` e `tests/` são reescritos, com 1.967 linhas
     trocadas (983 removidas, 984 adicionadas). O formatador também junta numa linha o `include` do
     `tsconfig.json` e os dois arrays do `biome.json`. Não muda comportamento nem teste; o diff fica
     grande e esconde mudança real numa revisão.
   Medições de `biome format .`: 101 erros (space, 100) → 75 (tab, 100) → 1 (tab, 80) → **0**.
6. **`wyd-portal/tsconfig.json`**: `include` sem `.next/types/**/*.ts` e `.next/dev/types/**/*.ts`.
   Medido: `next-typecheck` caiu de 85 para 44 erros, nenhum em `.next/types/validator.ts`. Os 44
   restantes foram corrigidos no código; ver §6.0.4.

Com essas correções, `next-lint` não mostra mais nenhuma linha de `.next` e acusou 5 erros e 4 warnings
reais em `src/` e `tests/`. Os nove foram corrigidos no código (`V`, 2026-12-11): `npm --prefix
wyd-portal run lint` termina com exit 0, 0 erros e 0 warnings em 102 arquivos. O detalhe de cada um
está em §6.0.3.

#### 6.0.3 Os nove diagnósticos do `next-lint`

Medidos e corrigidos em 2026-12-11 (`V`). Nenhum virou `disable` no `biome.json`.

| Arquivo | Regra | Correção |
|---|---|---|
| `src/app/_components/form.tsx` | `complexity/useOptionalChain` | `value?.startsWith("/")` no lugar de `value && value.startsWith("/")` |
| `src/app/globals.css` (2) | `style/noDescendingSpecificity` | `.check input[type="checkbox"]` e `.hint a[href]`: a especificidade sobe para (0,2,1) e deixa de cair |
| `tests/e2e/fronteira-papel.mjs` | `complexity/useOptionalChain` | `if (!valor?.trim())` |
| `src/app/admin/_components/config.tsx` | `suspicious/noArrayIndexKey` | chave `${change.schema}.${change.table}:${change.key}` |
| `src/app/atlas/page.tsx` | `suspicious/noArrayIndexKey` | chave `teleport.id`; o `SELECT` do `atlas()` passou a devolver `'id', t.id` |
| `src/app/conta/[secao]/page.tsx` | `suspicious/noArrayIndexKey` | chave `${item.kind}-${item.version}-${item.granted_at.toISOString()}` |
| `src/app/personagem/[id]/page.tsx` | `suspicious/noArrayIndexKey` | chave `nome`; o índice continua no `value`, porque é o número do slot |
| `tests/e2e/planejamento.mjs` | `correctness/noUnusedVariables` | função `accountIdFor` removida, sem uso |

A chave do atlas não usa `to_map_id`+coordenadas: `uq_teleport_route_rota` permite duas rotas para o
mesmo destino, com `npc_id` diferente. `conteudo.ts` é o único consumidor desse JSON.

#### 6.0.4 Os 44 erros do `next-typecheck`

Corrigidos no código em 2026-12-11 (`V`). Quase todos vinham de `noUncheckedIndexedAccess`, que tipa
`rows[0]` e `split("/")[1]` como `T | undefined`. Nenhum `!` foi usado: `style/noNonNullAssertion` é
`warn` e voltaria como warning.

- `src/banco/db.ts` ganhou `firstRow<T>(rows)`: devolve a primeira linha ou lança `Error`. Ele cobre
  `inserted.rows[0].id`, `row = result.rows[0]` e `row = tx.rows[0]` em `auth.ts`, `admin.ts`,
  `carteira.ts`, `disputas.ts`, `anuncios.ts`, `avaliacoes.ts` e `leilao.ts`.
- `auth/totp.ts` lê o digest com `digest.readUInt8(i)` no lugar de `digest[i]`.
- `admin/[[...secao]]/page.tsx` guarda `secao[1]` e `path.split("/")[1]` antes de renderizar.
- `personagem/[id]/page.tsx` guarda o grupo de slot e usa `Slot ${slot}` quando o nome falta.
- `leilao.ts` ganhou `escrowRefOf()`, que substitui duas consultas iguais de `escrow_ref`.

Resultado: `npm --prefix wyd-portal run typecheck` termina com exit 0, sem erro (`V`, 2026-12-11). O
`tsconfig.json` tem `incremental: true`: numa execução logo depois de editar, o `tsc` repetiu um erro
na posição antiga do arquivo; apagar `wyd-portal/tsconfig.tsbuildinfo` e rodar de novo mostrou o
estado real (`V`, 2026-12-11).

#### 6.0.5 Fase 3.1 — pastas de teste do portal

Executada em 2026-12-11 (`V`). Nenhum arquivo `.test.*` foi criado: as pastas nascem vazias.

| Item | Antes | Depois |
|---|---|---|
| Pastas | `tests/unidade` não existia | criada com `.gitkeep` |
| `tests/integracao` | existia vazia, sem script válido | continua vazia, agora é o alvo do `test:integration` |
| `test:unit` | `vitest run tests/unit` | `vitest run tests/unidade --passWithNoTests` |
| `test:integration` | `vitest run tests/integration --fileParallelism=false` | `vitest run tests/integracao --fileParallelism=false --passWithNoTests` |
| `test:contrato:abuso` | `node tests/contrato/abuso-auth-portal.test.mjs` | `node tests/contrato/abuso-auth-portal.mjs` |
| `coverage.include` | `src/**`, `lib/**` e `app/**` | só `src/**`, que é onde o código mora |
| `next-test-integration` | parava no `test:integration` | roda `test:integration` e `test:contrato:abuso`, exit 0 |

Medições (`V`, 2026-12-11):

- `npm --prefix wyd-portal run test:unit` → `No test files found, exiting with code 0`.
- `npm --prefix wyd-portal run test:integration` → mesmo resultado, exit 0.
- `npm --prefix wyd-portal run test:contrato:abuso` → 4 testes, 4 passam, 0 falham.
- `make next-test-integration` → exit 0; as duas linhas do recipe rodam.
- `npm --prefix wyd-portal run format:check` → 102 arquivos, nenhuma correção.

**Por que `--passWithNoTests`.** Sem a flag, o Vitest sai com código de erro quando o filtro não acha
arquivo. Com a pasta vazia, todo alvo do `Makefile` falharia por falta de teste, não por defeito. A
flag muda só o caso de zero arquivos: nenhum teste deixa de rodar, e o alvo passa a valer quando o
primeiro teste chegar. O risco é esconder caminho errado; por isso os dois caminhos ficam fixos nos
scripts e a saída do Vitest mostra o `filter:` usado.

**Por que o nome `test:contrato:abuso` ficou.** O `.github/workflows/ci.yml` (linha 707) e o
`planejamento-0.1.0/wyd-portal/docs/planos/plano-de-testes.md` chamam esse nome. Renomear exigiria
mexer nos dois, fora do passo 3. O que mudou foi só o caminho do arquivo: sem o sufixo `.test.mjs` o
Vitest para de pegar um script de `node:test` no `npm test` (`No test suite found`).

#### 6.0.6 Nextest: instalação e linha de base

Medido em 2026-12-11 (`V`), com `cargo-nextest 0.9.152 (26ebeda79 2026-11-13)` sobre `cargo 1.100.1`.

- Instalação: `cargo install cargo-nextest --locked`, sem erro; o binário fica em `~/.cargo/bin`.
- Comando da linha de base: `cargo nextest run --workspace --all-features --no-fail-fast`.
- Resultado: a suíte inteira em **72 binários**, 0 ignorados, 42,27 s de execução; a contagem de
testes está em §5.6.
- As falhas são de ambiente, não de código: `wyd-admin` (falta `WYD_ADMIN_TEST_URL`, em
  `tests/auditoria.rs`), `wyd-db` (falta `WYD_DB_TEST_URL`) e `wyd-server` (`delivery_pg`). Sem banco,
  esses alvos não rodam. Quantos falham e quantos passam está em §5.6.
- Comparação com `cargo test --lib --workspace --bins`: o nextest inclui os testes de integração e
  os `#[test]` dentro de binários.

Consequência para a Fase 3.2 e 3.3: cada teste ganha processo próprio, então o `WYD_DB_TEST_*` global
não colide entre alvos. É o que o §11.2 exigia para consolidar por nível.

#### 6.0.7 Nextest nos alvos `rust-test-unit` e `rust-test-integration`

Aplicado em 2026-12-11 (`V`), com `cargo-nextest 0.9.152` sobre `cargo 1.100.1`.

| Alvo | Antes | Depois |
|---|---|---|
| `rust-test-unit` | `cargo test --lib --workspace --bins -j 8` | `cargo nextest run --workspace -E "kind(lib) + kind(bin)"` |
| `rust-test-integration` | `cargo test --test '*' --workspace --all-features --no-fail-fast` | `cargo nextest run --workspace --all-features --no-fail-fast -E "kind(test)"` |
| `rust-test-doc` | `cargo test --workspace --doc` | **sem mudança**: o nextest não roda doctest |

Medições (`V`, 2026-12-11):

- `make rust-test-unit` → **500 testes, 500 passam**, 0 ignorados, 38,30 s, exit 0.
- `make rust-test-integration` → **349 testes em 54 binários** (18 binários sem teste que casasse com o
  filtro), 20,37 s, exit 2. As falhas são as mesmas da linha de base (§6.0.6): falta `WYD_DB_TEST_URL` e
  `WYD_ADMIN_TEST_URL`; quantas são está em §5.6.
- `make rust-test-doc` → roda, 0 doctests, exit 0.
- Soma: a divisão por nível fecha o mesmo total da linha de base com `--workspace --all-features`
  (§6.0.6). Nenhum teste ficou de fora.
- O `-j 8` saiu: o nextest controla o paralelismo por `test-threads`, que vale o número de núcleos
  (8 nesta máquina).

**O que não mudou:** o CI (`.github/workflows/ci.yml`) continua com `cargo test`; trocar o workflow é
passo separado, com o dono. O `rust-cov` e o `rust-cov-html` passaram para `cargo llvm-cov nextest`
no mesmo dia; a medição está em §6.0.8.

**Efeito na consolidação (§11.1):** cada teste roda em processo próprio, então o `WYD_DB_TEST_*` global
deixa de colidir entre alvos. É a condição que o §11.2 pedia para juntar os alvos por nível.

#### 6.0.8 Cobertura com `cargo llvm-cov nextest`

Aplicado em 2026-12-11 (`V`), com `cargo-llvm-cov 0.9.1` e `cargo-nextest 0.9.152`. As duas receitas
usam `--all-features --ignore-run-fail`. O `--no-fail-fast` saiu: o `llvm-cov` o recusa junto com
`--ignore-run-fail` (`error: --ignore-run-fail may not be used together with --no-fail-fast`).

| Alvo | Antes | Depois |
|---|---|---|
| `rust-cov` | `cargo llvm-cov --workspace --lcov --output-path target/lcov.info --all-features --no-fail-fast` | `cargo llvm-cov nextest --workspace --lcov --output-path target/lcov.info --all-features --ignore-run-fail` |
| `rust-cov-html` | `cargo llvm-cov --workspace --html --output-dir target/cov-html --all-features --no-fail-fast` | `cargo llvm-cov nextest --workspace --html --output-dir target/cov-html --all-features --ignore-run-fail` |

Medições (`V`, 2026-12-11), sem banco de teste, com as falhas de ambiente de §5.6:

| Alvo | Saída do `make` | Runner | Artefato |
|---|---|---|---|
| `rust-cov`, sem `--ignore-run-fail` | exit 2 | nextest exit 100 | `target/lcov.info` **não existe** |
| `rust-cov`, com `--ignore-run-fail` | **exit 0** | nextest exit 100, suíte inteira | `target/lcov.info`, **902.461 bytes**, 158 `SF:` |
| `rust-cov-html`, sem `--ignore-run-fail` | exit 2 | nextest exit 100 | `target/cov-html/index.html` **não existe** |
| `rust-cov-html`, com `--ignore-run-fail` | **exit 0** | nextest exit 100, suíte inteira | `target/cov-html/html/index.html`, **64.374 bytes** |

**O que resolveu:** o `--ignore-run-fail` transforma a falha do teste em aviso. O `llvm-cov` continua
imprimindo `error: test run failed` e `exit code: 100` do nextest, escreve
`Finished report saved to target/lcov.info` e termina com exit 0. Nenhum teste deixa de rodar: a suíte
executam antes do relatório.

**Caminho do HTML:** sai em `target/cov-html/html/index.html`, um nível abaixo do `--output-dir`
informado. É o comportamento do `llvm-cov`, não `--output-dir` errado: ele cria a subpasta do formato
quando o diretório alvo já existe.

**O que a troca de runner mudou antes disso:** a execução passa pelo nextest, que roda a suíte inteira e
lista cada falha por nome e binário. O tempo total não foi medido com precisão nas duas pontas, então
não há afirmação de ganho.

O restante desta seção é a proposta. Ele não está no Makefile.

### 6.1 Padrão da proposta

```make
# rust-test-unit: test (skill: rust-test) — unitário de lib e bins
# Ambiente local: cargo nextest run --workspace -E 'kind(lib) + kind(bin)'
# Ambiente de CI/Precommit: cargo test --workspace --lib --bins --locked
rust-test-unit:
	$(CARGO) nextest run --workspace -E 'kind(lib) + kind(bin)'
```

Recipe = local. Comentário = CI/pre-commit. Sem `MODE=local|ci`; o modo é o comentário. O comentário
de CI mantém `cargo test` até o dono migrar o workflow (decisão 11.2).

### 6.2 Mapa da proposta

| Alvo | Local | CI/pre-commit (comentário) |
|---|---|---|
| `rust-fmt` | `cargo fmt --all` | `cargo fmt --all --check` |
| `rust-lint` | `cargo clippy --workspace --all-targets` | `... -- -D warnings` |
| `rust-build` | `cargo check --workspace --all-targets` | `cargo build --workspace --all-targets --locked` |
| `rust-test-unit` | `cargo nextest run --workspace -E 'kind(lib) + kind(bin)'` | `cargo test --workspace --lib --bins --locked` |
| `rust-test-integration` | `cargo nextest run --workspace -E 'kind(test)'` | `cargo test --workspace --test '*' --locked` |
| `rust-test-doc` | `cargo test --workspace --doc` | `... --locked` |
| `rust-test-e2e` | `cargo nextest run -p wyd-server -E 'binary(processo)' --no-capture` | `cargo test -p wyd-server --test processo --locked` |
| `rust-test` | `$(MAKE) --no-print-directory rust-test-unit rust-test-integration rust-test-doc rust-test-e2e` | idem |
| `rust-cov` | `cargo llvm-cov --workspace --all-targets --doctests` | `... --locked --summary-only` |
| `rust-cov-html` | `cargo llvm-cov --workspace --all-targets --doctests --html` | não usar no CI |
| `next-test-unit` | `npm run test:unit` | `npm run test:unit` |
| `next-test-integration` | `npm run test:integration` | `npm run test:integration` |
| `next-test-e2e` | `npm run test:e2e` | `npm run test:e2e` |
| `next-cov` | `npm run test:cov` | `npm run test:cov` |

`--test '*'` funciona: o Cargo aceita glob no seletor de alvo. Verificado no §4.1.

### 6.3 `rust-test-e2e` correto (proposta)

```make
# rust-test-e2e: test (skill: rust-test) — E2E de processo (sobe binário, HTTP real)
# Ambiente local: cargo nextest run -p wyd-server -E 'binary(processo)' --no-capture
# Ambiente de CI/Precommit: cargo test -p wyd-server --test processo --locked
rust-test-e2e:
	$(CARGO) nextest run -p wyd-server -E 'binary(processo)' --no-capture
```

Quando houver mais de um alvo E2E, troque `binary(processo)` por `binary(/^e2e_/)` no nextest (ou
`--test 'e2e_*'` no `cargo test`). O `processo.rs` escolhe porta livre
(`TcpListener::bind("127.0.0.1:0")`), então não precisa de `--test-threads=1` nem de `-j 1`.

### 6.4 Cobertura (proposta)

```make
# rust-cov: cov (skill: rust-test) — cobertura de linhas do workspace
# Ambiente local: cargo llvm-cov --workspace --all-targets --doctests
# Ambiente de CI/Precommit: cargo llvm-cov --workspace --all-targets --doctests --locked --summary-only
rust-cov:
	$(CARGO) llvm-cov --workspace --all-targets --doctests

# rust-cov-html: cov (skill: rust-test) — cobertura em HTML (não abre o navegador)
# Ambiente local: cargo llvm-cov --workspace --all-targets --doctests --html
# Ambiente de CI/Precommit: não usar
rust-cov-html:
	$(CARGO) llvm-cov --workspace --all-targets --doctests --html
```

Sem `--open`. Quem quiser abrir usa `make rust-cov-open` ou abre o arquivo. O piso de 85% continua no
CI (`--fail-under-lines 85` por crate), não no alvo local.

### 6.5 `.PHONY` (proposta)

```make
.PHONY: help \
	rust-fmt rust-lint rust-build \
	rust-test-unit rust-test-integration rust-test-doc rust-test-e2e rust-test \
	rust-cov rust-cov-html \
	next-fmt next-lint next-typecheck next-build \
	next-test-unit next-test-integration next-test-e2e next-test next-cov
```

### 6.6 Help sem repetição (proposta)

O gerador continua em Python. `awk` não serve no seu ambiente: o `make` do Windows chama
`CreateProcess` sem shell POSIX, e o alvo com `awk` termina em
`CreateProcess(NULL, awk ...) failed` / `make (e=2)` (`V`, 2026-12-11). O one-liner atual já funciona;
o defeito é a repetição.

Um comentário por alvo, sem repetir `# help:`. O gerador é o mesmo one-liner, sem a regra especial de
deduplicação:

```make
# help: exibe esta ajuda
help:
	@$(PYTHON) -c 'import re, sys; pat = re.compile(r"^#\s*([a-z][a-z0-9-]*):\s*(.+)$$"); [print(f"  {m.group(1):<24} {m.group(2)}") for f in sys.argv[1:] for line in open(f, encoding="utf-8") if (m := pat.match(line.rstrip("\r\n")))]' $(MAKEFILE_LIST)
```

Cada linha `# <alvo>: <descrição>` vira uma entrada com o nome do alvo, então não há lista paralela
para manter. Sem a regra especial, `# help:` aparece uma vez, porque o comentário existe uma vez.

**Medido:** `PYTHON=py make help` lista 19 alvos com exit 0 (`V`, 2026-12-11). Numa cópia do
Makefile sem as linhas repetidas, o one-liner acima, sem a regra de deduplicação, também lista 19
entradas, com `help` uma vez só (`V`, 2026-12-11). No Git Bash desta sessão o `PYTHON` padrão
(`python`) é o atalho da Store e falha com `Error 9009`; no seu shell o `make help` funciona.

**Aplicado no Makefile** (`V`, 2026-12-11): as 11 linhas `# help:` viraram uma, acima do alvo `help`;
as outras 10 (9 `# help: exibe esta ajuda` repetidas e a linha `exibe a lista de todos os comandos do
makefile`) foram removidas, junto com a regra de deduplicação. `PYTHON=py make help` lista 19 alvos,
com `help` uma vez.

### 6.7 Mensagem de erro (proposta)

No topo:

```make
SHELL := bash
.SHELLFLAGS := -eu -o pipefail -c
.DELETE_ON_ERROR:
```

Em cada recipe, eco do comando antes de rodar:

```make
rust-test-unit:
	@echo "→ cargo test --workspace --lib --bins"
	@$(CARGO) test --workspace --lib --bins
```

Resultado em falha:

```
→ cargo test --workspace --lib --bins
error: test failed ...
make: *** [Makefile:42: rust-test-unit] Error 1
```

A última linha antes do erro mostra o comando. Para recipes longos, um macro opcional:

```make
define rodar
	@echo "→ $(1)"
	@$(1) || { echo "✗ falhou: $(1)" >&2; exit 1; }
endef

rust-test:
	$(call rodar,$(MAKE) --no-print-directory rust-test-unit rust-test-integration rust-test-doc rust-test-e2e)
```

---

## 7. Banco, containers e paralelismo

### 7.1 Paralelismo

| Ponto | Hoje | Proposta |
|---|---|---|
| Build | `-j 4` fixo | Remover. Cargo usa todos os núcleos por padrão |
| Testes `cargo test` | threads por binário | `--test-threads` só quando o teste exigir; padrão do libtest |
| Testes nextest | não instalado | Padrão local; processo por teste e paralelismo padrão |
| Portal Vitest | `--fileParallelism=false` | Remover; schema por teste |
| E2E | 1 teste | Porta livre; pode rodar em paralelo |

`-j` é job de compilação, não de teste. Com 8 núcleos, `-j 4` atrasa o build e não serializa nada.

### 7.2 Testcontainers

**Dependências** (crate `test-support`):

```toml
[dev-dependencies]
testcontainers = "0.28"
testcontainers-modules = { version = "0.15", features = ["postgres"] }
```

**Decisão recomendada (P):** testcontainers é o padrão local; `WYD_DB_TEST_URL` é a exceção (CI e
quem já tem banco). Ver §11.3.

**Desenho:**

1. `TestDb::nova()`:
   - se `WYD_DB_TEST_URL` existe, usa a URL (CI com service container);
   - senão, sobe `postgres:17-alpine` com testcontainers;
   - aplica as migrations uma vez;
   - devolve a URL e um `Drop` que para o container.
2. Um container por processo de teste, compartilhado com `OnceLock`.
3. Isolamento por teste: `CREATE SCHEMA teste_<uuid>` e `SET search_path`. Barato e paralelo.
4. Se não houver Docker, falha com mensagem clara: "Docker não está rodando; use
   `WYD_DB_TEST_URL` ou inicie o Docker".
5. `WYD_DB_TEST_IMAGE` permite trocar a imagem sem editar código.

**`.env.example`:**

```dotenv
# Banco de teste (integração/sistema)
WYD_DB_TEST_URL=
WYD_DB_TEST_IMAGE=postgres:17-alpine
WYD_DB_TEST_USER=postgres
WYD_DB_TEST_DB=wyd
WYD_DB_TEST_PASSWORD=postgres

# Portal
PORTAL_BASE_URL=http://127.0.0.1:3100
```

**Vantagens:** teste local sem preparar banco; mesma imagem no CI; paralelo com schema. O `psql`
continua como oráculo do `wyd-db`, mas roda dentro do container do testcontainers.

**Custo:** Docker obrigatório no local; primeira execução baixa a imagem; Windows precisa de Docker
Desktop ligado.

### 7.3 Base de testes do portal (item 19)

Criar agora, evoluir depois:

| Nível | Arquivo inicial | O que prova |
|---|---|---|
| Unidade | `tests/unidade/auth/identidade.test.ts` | `normalizeEmail`, `sha256Hex` importados do código |
| Unidade | `tests/unidade/bff/validacao.test.ts` | schema Zod de cadastro/login |
| Integração | `tests/integracao/auth/cadastro.test.ts` | cadastro + login com banco (schema por teste) |
| Contrato | `tests/contrato/auth/abuso.test.ts` | índice único, `used_at`, hash de token |
| Componente | `tests/componente/formulario-login.test.tsx` | render + submit (Testing Library) |
| E2E | `tests/e2e/fluxo-conta.spec.ts` | cadastro → verificação → login (Playwright) |
| E2E | `tests/e2e/fronteira-papel.spec.ts` | membro não acessa admin |

Meta: cada nível com pelo menos um teste real, rodando no CI. O restante entra por issue.

---

## 8. Cobertura e Playwright

### 8.1 Cobertura do portal

- `vitest.config.ts`: `include: ["src/**"]`, `exclude` para `src/app/**/layout.tsx` e `page.tsx`.
- `thresholds`: linhas 85 (estratégia §6), funções 80, branches 80, statements 85. Subir funções e
  branches para 85 depois da primeira base. Decisão recomendada (P): ver §11.5.
- CI: job `portal-test` com `npm run test:unit`, `test:integration`, `test:contract` e
  `npm run test:cov`.
- Hoje o CI não roda Vitest. O job `portal` roda só `e2e-fronteira`.

### 8.2 Playwright

**Decisão recomendada (P):** migração incremental, fluxo por fluxo; ver §11.4.

1. Instalar: `npm i -D @playwright/test` e `npx playwright install --with-deps chromium`.
2. `playwright.config.ts`:

   ```ts
   import { defineConfig } from "@playwright/test";

   export default defineConfig({
     testDir: "tests/e2e",
     use: { baseURL: "http://127.0.0.1:3100" },
     webServer: {
       command: "npm run build && npm run start -- -p 3100",
       url: "http://127.0.0.1:3100",
       reuseExistingServer: !process.env.CI,
       timeout: 180_000,
     },
   });
   ```

3. Migração em três fases:
   - Fase 1: Playwright + 2 smoke specs (login, cadastro). CI roda.
   - Fase 2: migrar `planejamento.mjs` para `planejamento.spec.ts`, fluxo por fluxo.
   - Fase 3: migrar `fronteira-papel.mjs`; remover os scripts Node.
4. `run.mjs` fica como script de diagnóstico até a fase 2. `test:e2e` passa a ser `playwright test`.

---

## 9. O que está bom e deve ser preservado

- `unsafe_code = "forbid"` e `#![deny(missing_docs)]` nos crates.
- `--locked` no CI, matriz de fmt/clippy por crate, piso de cobertura por crate.
- `audit`, `deny`, `dependency-review` e `actionlint` no CI.
- `crates/wyd-db/tests/comum` (harness com oráculo `psql`) e `factory.rs` sem `sleep`.
- `crates/wyd-server/tests/e2e/processo.rs` como modelo de E2E de processo (porta livre, HTTP real,
  reinício).
- O molde de pastas do `deprecated/wyd-portal` (`unidade`, `integracao`, `contrato`, `e2e`,
  `componente`) como referência de estrutura, sem copiar código.

---

## 10. Fila priorizada

| # | Ação | Passo |
|---|---|---|
| 1 | Organizar Rust: pastas por nível, alvos por crate, `tests/suporte` | 3 |
| 2 | Organizar portal: pastas, Vitest, Playwright, suporte | 3 |
| 3 | Criar `test-support` (banco, espera, fixtures, processo) | 3 |
| 4 | Consolidar alvos e corrigir `.PHONY`, help, erros | 3 |
| 5 | Remover `patch_1_0_0`, `pub mod fixtures`, `contas.dev` da raiz | 3 |
| 6 | Substituir `sleep` por `esperar_ate` | 3 |
| 7 | Corrigir o teste de contrato do portal (extrair funções puras) | 3 |
| 8 | Rodar tudo e comparar com o plano | 5/6 |
| 9 | Atualizar `estrategia-de-testes.md` e `escrever-testes` com o runner e o piso do portal | 3 |

---

## 11. Decisões recomendadas

As seis pendências da revisão anterior. Cada uma traz a recomendação, o motivo, a alternativa
descartada e o impacto. Status: **proposta** — nenhuma vale antes da aprovação do dono
(`AGENTS.md` §5.8). A implementação fica para o passo 3.

### 11.1 Um alvo por nível, não por arquivo

**Recomendação (P):** um alvo por nível em cada crate (`unidade`, `integracao`, `sistema`,
`contrato`, `e2e`), com um arquivo-alvo que declara os assuntos por `#[path] mod`.

**Motivo:** o `wyd-db` já usa esse modelo e é o piloto do projeto (`V`, 2026-12-11). Ele reduz 54
alvos para cerca de 20 (`V`, 2026-12-11; §2.1), corta tempo de link e faz a pasta ser o nível. O filtro `--test '*'` continua
separando integração do unitário. O nextest (11.2) roda cada teste em processo próprio, o que elimina
o risco de estado global do alvo consolidado.

**Alternativa descartada:** um alvo por arquivo. Isola melhor no `cargo test`, mas mantém 54 alvos,
repetição de `[[test]]` e pasta sem significado de nível. O ganho de isolamento some com o nextest.

**Impacto:** `Cargo.toml` de 9 crates; `plano-de-testes.md` de cada sistema; `tests/suporte/` por
crate. O `wyd-launcher` hoje descobre alvos automaticamente, sem `[[test]]`; passa a declarar 5.

### 11.2 Nextest como runner padrão

**Estado (V, 2026-12-11):** adotado no `Makefile` para `rust-test-unit` e `rust-test-integration`
(§6.0.7), com `cargo-nextest 0.9.152`. O `rust-test-doc` continua em `cargo test --doc`. O CI ainda
roda `cargo test`.

**Recomendação (P):** `cargo nextest` para unitário e integração; `cargo test --doc` para doctests;
`cargo test` como fallback e no CI atual até o dono migrar o workflow.

**Motivo:** 850 funções de teste (`V`, 2026-12-11; §2.1) e testes de banco que compartilham
processo. O nextest roda cada
teste em processo próprio, com timeout e saída por teste. Isso é o que torna seguro o alvo consolidado
de 11.1 e o paralelismo de 11.3. O `cargo test` não tem timeout por teste nem isolamento de processo.
O nextest não roda doctest, então o passo separado é obrigatório.

**Alternativa descartada:** manter `cargo test` como padrão e o nextest como opcional. Evita instalar
um binário, mas mantém o risco de colisão de variável de ambiente e de global entre testes — o
anti-padrão que a estratégia §8 proíbe.

**Impacto:** `escrever-testes` e `estrategia-de-testes.md` §7/§9 citam `cargo test`; precisam citar o
runner. `rust-toolchain.toml` não instala o binário; o setup do dev e o CI precisam de
`cargo install cargo-nextest --locked` ou `taiki-e/install-action`. O CI atual continua com
`cargo test` até a migração manual.

### 11.3 Testcontainers como padrão local

**Recomendação (P):** testcontainers por padrão no local; `WYD_DB_TEST_URL` é a exceção (CI com
service container e quem já tem um PostgreSQL).

**Motivo:** o teste local hoje exige `WYD_DB_TEST_URL` ou `WYD_DB_TEST_CONTAINER`; sem um dos dois, o
alvo falha (`V`, 2026-12-11). O testcontainers sobe a mesma imagem do CI, aplica as migrations e
descarta no fim, o que atende à estratégia §5 (“ambiente efêmero por execução”). O schema por teste
(`CREATE SCHEMA`) permite paralelismo sem ordem entre testes.

**Alternativa descartada:** variável de ambiente como padrão. É mais rápido quando o banco já está de
pé, mas depende de preparo manual e diverge entre máquinas; o CI continua coberto pela exceção.

**Impacto:** crate `test-support` com `testcontainers 0.28` e `testcontainers-modules 0.15`; Docker
obrigatório no local; `.env.example` com as variáveis; o harness de `wyd-db` que usa `psql` passa a
executar `psql` dentro do container do testcontainers (o `id` está disponível).

### 11.4 Playwright com migração incremental

**Recomendação (P):** manter `planejamento.mjs` como referência e migrar fluxo por fluxo para
`tests/e2e/*.spec.ts`, com Playwright rodando os dois na transição; remover o script Node quando a
paridade fechar.

**Motivo:** o script tem 1934 linhas e cobre F1–F11 com casos de borda medidos (`V`, 2026-12-11).
Reescrever do zero perde esse conhecimento e para a cobertura durante a obra. A migração incremental
mantém o CI verde e permite comparar o comportamento antigo com o novo. A estratégia §11.3 já
recomenda Playwright para portal e cliente.

**Alternativa descartada:** reescrever do zero e apagar o script. Mais limpo no fim, mas arrisca
perder caso de borda e deixa o portal sem E2E por semanas.

**Impacto:** `package.json` (`@playwright/test`, `test:e2e`), `playwright.config.ts`,
`tests/e2e/`; `run.mjs` fica como diagnóstico até a fase 2. A introdução de Vitest/Playwright é
decisão registrada (`escrever-testes` §Next.js), então o `plano-de-testes.md` do portal precisa
aceitá-la.

### 11.5 Cobertura do portal em 85% de linha

**Recomendação (P):** aplicar o piso de 85% de linha da estratégia §6 ao portal, com `include:
["src/**"]` e `exclude` explícito para `src/app/**/page.tsx` e `layout.tsx` (cobertos por E2E, não
por Vitest). Funções e branches começam em 80% e sobem para 85% depois da primeira base.

**Motivo:** o número é do documento dono (`estrategia-de-testes.md` §6: “cobertura mínima de 85% por
sistema”). O 80/80/70/80 que eu propus antes contradiz o dono. O portal tem 19 páginas e 22 rotas
(`V`, `AGENTS.md` §4, 2026-12-04); as páginas do app router não são boas candidatas a teste de
unidade, então a exclusão precisa ser declarada, não implícita.

**Alternativa descartada:** começar em 80% e subir depois. Seria mais fácil, mas cria um segundo
limiar e obriga a mudar a estratégia; o dono já fixou 85%.

**Impacto:** `vitest.config.ts`; `plano-de-testes.md` do portal; job `portal-test` no CI. O recorte
(`src/**` sem `app/**/page.tsx` e `layout.tsx`) precisa estar escrito no relatório, como o `wyd-db`
faz.

### 11.6 Português nos artefatos de teste

**Recomendação (P):** pasta, arquivo, alvo e nome de teste em português (`sistema.rs`,
`identidade.test.ts`); identificador de código de produção não muda em massa.

**Motivo:** o `wyd-db` já usa `unidade`, `sistema`, `contrato`; a documentação e as regras são em
português; o time escreve em português. Misturar `patch.rs` com `ciclo-assinatura.rs` no mesmo crate
(`V`, 2026-12-11) é o defeito que a organização precisa corrigir. Renomear `src/` inteiro é mudança
de código sem ganho de prova e com diff enorme.

**Alternativa descartada:** inglês em tudo. Alinharia com a sintaxe da linguagem, mas exigiria traduzir
349 nomes de teste (`V`, 2026-12-11; §2.1) e vários módulos, e criaria uma terceira convenção no meio
da migração.

**Impacto:** `tests/` de 9 crates; `tests/` do portal; um parágrafo de convenção no
`plano-de-testes.md` de cada sistema (ou na página de estrutura). Nomes de código existentes ficam
como estão; nome novo de código segue o idioma do arquivo em que entra.

---

## 12. Limitações desta análise

- Não rodei a suíte Rust completa. Os números vêm de `grep` e de `cargo metadata`.
- Não rodei o E2E do portal nem os testes com PostgreSQL.
- Não medi tempo de execução de nenhum alvo.
- Não auditei o conteúdo de todos os 349 testes. Os casos citados são amostras verificadas.
- A classificação de `wyd-launcher`, `wyd-server` e `wyd-bots` por nível precisa de leitura arquivo a
  arquivo no passo 3.
- O `deprecated/` foi lido como referência de estrutura, nunca como fonte de regra.
