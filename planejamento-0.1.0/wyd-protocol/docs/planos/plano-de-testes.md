> Pergunta: "como o `wyd-protocol` prova o layout do fio sem inventar byte?"
> Público: QA e desenvolvedor do `wyd-protocol`
> Dono: equipe do wyd-protocol
> Base: `AGENTS.md` §8; `wyd-protocol-0.1.0.md` §6.8, §8, §9; `wyd-admin/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-18

**Estado:** aceito (2026-12-15); alvos executáveis remedidos em 2026-12-18 (`V`) após as fases `P3`,
`P4` e `P5`, o gerador versionado `LPRT-16` e o rename `error.rs` → `erro.rs`; o plano `P0`–`P5` está concluído. A captura real continua
pendente como evidência operacional; o gerador tem comando, entrada versionada e teste de diff.

## Pirâmide e alvos planejados

| Nível | Alvo planejado | O que prova | Dado |
|---|---|---|---|
| Unitário | `src/**` (`#[cfg(test)]`) | offsets, enquadramento, checksum, transformação e taxonomia | funções puras, sem I/O |
| Contrato | `tests/contrato.rs` (`pacotes`, `limites`, `gerado`) | golden byte-exato sintético, limites do codec e integridade das tabelas | fixtures sintéticas e bytes em memória |
| Qualidade | `tests/qualidade.rs` (`guardas`) | IO/dependências e teto de 300 | leitura do próprio crate |
| Integração | `tests/integracao.rs` (`roundtrip`) | pacote → fio → pacote com os 28 payloads | bytes sintéticos |
| Propriedade | `tests/propriedade.rs` | `Size` válido ida/volta, inválido com erro tipado e bytes aleatórios sem panic | PRNG xorshift determinístico |
| Sistema/E2E | `crates/wyd-server/tests/e2e/login_do_binario.rs` (consumidor) | bytes do crate no binário real do servidor | processo + socket TCP |

A `P5` (2026-12-17) separou o alvo `propriedade` (`tests/propriedade.rs`) e o assunto `guardas` do
contrato; o gerador versionado (`LPRT-16`, 2026-12-17) acrescentou o teste de diff em `gerado` e a
dispensa restrita da pureza em `guardas`; em 2026-12-18 a guarda `modulo_de_erro_usa_nome_em_portugues` fechou o rename `error.rs` → `erro.rs`; `tests/golden/` tem 21 goldens de captura anonimizados consumidos por `contrato::goldens`, e `pacotes` cobre fixtures sintéticas.

E2E do protocolo é Rust, coerente com `AGENTS.md` §8: quem tem navegador é o portal.

## Alvos implementados (`V`, 2026-12-18)

| Alvo | Arquivo | Testes | O que prova hoje |
|---|---|---:|---|
| lib | `src/**/*.rs` (`#[cfg(test)]`) | 68 | header, limites, enquadramento, escrita de quadro, transformação (`codec::ofuscacao`), payloads em português (inclui `CNFAccountLogin`/`SelChar`/`CNFCharacterLogin`/`StructMob`/`CharacterLoginFail`/`MessageWhisper`/`DBCNFServerChange`), taxonomia, catálogo e tamanho/valores congelados de `gerado` |
| `contrato` (assunto `pacotes`) | `tests/contrato/pacotes.rs` | 11 | fixtures sintéticas de login, ação, personagem (`character_login.json`, 20 B) e header; checksum e truncamento recusados; `modulos_em_portugues_preservam_os_bytes_das_fixtures` prova os mesmos bytes após a `P3` |
| `contrato` (assunto `limites`) | `tests/contrato/limites.rs` | 10 | sem panic em prefixo/tamanho, `split_frame_exact`, `inspect_exact`, `decode_checked`, string fixa, política de checksum, 256 `KeyWord`, contrato de erro dos 28 payloads (inclui header-only `CharacterLoginFail` com truncamento e tamanho divergente) e `Size`/truncamento do codec |
| `contrato` (assunto `gerado`) | `tests/contrato/gerado.rs` | 5 | digest FNV-1a dos 198 opcodes e de `KEY_TABLE`, pasta `src/gerado/` isolada com `mod.rs`/`opcodes.rs`/`palavras.rs`, ausência das pastas antigas, metadados de gerador/versão/comando, diff zerado de `wyd-protocol-gerar --verificar` contra `entrada/7662/`, reprovação de tabela divergente e de uso/entrada inválida do comando |
| `contrato` (assunto `guardas`) | `tests/qualidade/guardas.rs` + `guardas/regras.rs` | 8 | varredura real de `src/`: 26 termos de IO/rede/processo/ambiente e dependência de produção; dispensa restrita a `src/bin/gerar/` e teto de 300 em `src/` com `src/gerado/` dispensado (prova sintética 300 aceito, 301/302 reprovados, ordem determinística); nome em português do módulo de erro (`src/erro.rs`, sem `src/error.rs`) |
| `integracao` (assunto `roundtrip`) | `tests/integracao/roundtrip.rs` | 6 | composição do pacote, 28 payloads no fio, checksum estrito e opcode/tamanho inválidos (`payload::comercio::MAX_SHOPLIST`, `modulos_em_portugues_sobrevivem_ao_fio` e `tabelas_geradas_em_gerado_alimentam_o_fio` após a `P3`/`P4`) |
| `propriedade` | `tests/propriedade.rs` | 3 | `Size` válido em ida/volta (128 casos + bordas 12/8192), inválido com erro tipado em todas as fronteiras e bytes aleatórios sem panic; xorshift determinístico |
| **Total** |  | **111** | `cargo test --manifest-path crates/wyd-protocol/Cargo.toml --locked` |

Os fixtures de `tests/fixtures/cliente/` são sintéticos e versionados; `captura-handshake.json` está
vazio (`"conexoes": []`) e não é prova de `LPRT-03`. O catálogo de captura tem 21 goldens em 3 de 5 famílias
(`goldens/catalogo.md` §1), a partir de 29 sessões com segunda leitura `concorda`; 10 sessões seguem sem `concorda`.

## O que cada teste precisa provar

1. **Nenhum byte afirmado sem prova:** toda afirmação de layout aponta para golden `G-<familia>-<nn>` ou captura datada.
2. **Nenhum panic em decode:** fuzz de decode não panica em nenhum input até o limite.
3. **Checksum divergente é recusado:** sem modo tolerante (`LPRT-02`).
4. **Frame no limite:** `Size = 8192` aceito, acima recusado com erro tipado (`LPRT-07`).
5. **Opcode desconhecido:** devolve `UnknownType`, não queda (`LPRT-08`).
6. **Roundtrip:** encode(decode(x)) == x para todo frame válido.
7. **Gerador reprodutível:** saída determinística, diff verificado por `wyd-protocol-gerar --verificar` e reprovado em `tests/contrato/gerado.rs` (`LPRT-16`, implementado em 2026-12-17).

A `P5` cobre o que é verificável sem captura: o roundtrip dos 28 layouts, a propriedade/fuzz de
tamanho e as guardas de IO e de 300 linhas. O gerador versionado (`LPRT-16`) cobre a reprodução e o
diff das tabelas a partir de `entrada/7662/`; a paridade byte-exata com o cliente 7662 tem 21 goldens
aceitos em `tests/golden/`, com B/C e origem da `KeyWord` ainda pendentes. Nenhum dado foi inventado.

## Isolamento

- Testes Rust com `cargo test`; um banco/contêiner não é necessário para o codec (puro).
- Fixtures por factory de bytes; nenhum id mágico.
- Proibido `sleep` como sincronização.
- Nenhum estado global entre testes; nenhum `#[ignore]` sem issue dona.
- Cobertura mínima de 85% por capacidade, não por linha (`LPRT-15`); código gerado fica fora da métrica de linha.

## Comandos

```bash
cargo test --manifest-path crates/wyd-protocol/Cargo.toml --locked
cargo test --manifest-path crates/wyd-protocol/Cargo.toml --all-targets
cargo clippy --manifest-path crates/wyd-protocol/Cargo.toml --all-targets -- -D warnings
cargo run --manifest-path crates/wyd-protocol/Cargo.toml --bin wyd-protocol-gerar -- --verificar
cargo test -p wyd-server --test e2e login_do_binario
cargo llvm-cov --manifest-path crates/wyd-protocol/Cargo.toml --ignore-filename-regex 'gerado' --fail-under-lines 85
```

O alvo de 85% vem de `estrategia-de-testes.md` §6 e é medido na verificação do sistema; cobertura de linha não substitui os sete comportamentos acima.

## CI, cobertura e monitoramento

- **CI:** o job `esqueleto` de `.github/workflows/ci.yml` roda, para cada crate da matriz, `cargo fmt --check`, `clippy --all-targets -- -D warnings` e `cargo test --locked` (action `testes-rust`); o `cargo deny check` roda no job `audit e deny`.
- **Cobertura:** o alvo é 85% por capacidade, medido na verificação do sistema; nenhum job mede cobertura deste crate — o job `coverage-db` cobre `wyd-db` com PostgreSQL 17 e piso de 85% de linha (desde 2026-12-07) e o `cobertura` cobre `wyd-launcher` com o mesmo piso (medido em 2026-11-29). Cobertura de linha não substitui os comportamentos listados acima; `#[ignore]` exige issue dona e prazo.
- **Monitoramento:** Diff de golden, diff da tabela congelada e falha de roundtrip. O crate é puro e não expõe runtime; a prova é o job de CI e o catálogo de goldens, não uma métrica de servidor.
- **Critério verificável:** o comando de teste e a verificação de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de golden, roundtrip e fuzz verdes; nenhuma página de `wire/` ou `payloads/` reprovada; nenhuma lacuna de escopo aberta; total do catálogo publicado com fonte e data. `LPRT-03` e `LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro (implementação e e2e reais); a `P5` fechou roundtrip/propriedade/guardas e o gerador versionado `LPRT-16` fechou o diff/reprodução em 2026-12-17; as capturas reais do `WYD.exe` (A1 completa em 2026-12-21) foram executadas em 2026-12-20/21, mas o aceite/golden segue pendente de segunda leitura independente e anonimização, sem dados inventados.
