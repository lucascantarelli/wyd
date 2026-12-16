> Pergunta: "como o `wyd-protocol` prova o layout do fio sem inventar byte?"
> Público: QA e desenvolvedor do `wyd-protocol`
> Dono: equipe do wyd-protocol
> Base: `AGENTS.md` §8; `wyd-protocol-0.1.0.md` §6.8, §8, §9; `wyd-admin/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-16

**Estado:** aceito (2026-12-15); alvos executáveis remedidos em 2026-12-16 (`V`) com os payloads de
seleção/entrada em cena. A captura real continua pendente como evidência operacional.

## Pirâmide e alvos planejados

| Nível | Alvo planejado | O que prova | Dado |
|---|---|---|---|
| Unitário | `src/**` (`#[cfg(test)]`) | offsets, enquadramento, checksum, transformação e taxonomia | funções puras, sem I/O |
| Contrato | `tests/contrato.rs` (`pacotes`, `limites`) | golden byte-exato por família e limites do codec | `tests/fixtures/cliente/*.json` |
| Integração | `tests/integracao.rs` (`roundtrip`) | pacote → fio → pacote com os 26 payloads | bytes sintéticos |
| Sistema, E2E, Propriedade | (n/a) | quem põe o pacote no fio é `wyd-net` | — |

Fechado em 2026-12-11: dois alvos. O antigo `tests/golden/` virou assunto `pacotes` do contrato, e
`hardening_codec` virou assunto `limites` — os dois provam contrato, não nível diferente.

E2E do protocolo é Rust, coerente com `AGENTS.md` §8: quem tem navegador é o portal.

## Alvos implementados (`V`, 2026-12-16)

| Alvo | Arquivo | Testes | O que prova hoje |
|---|---|---:|---|
| lib | `src/**/*.rs` (`#[cfg(test)]`) | 64 | header, limites, enquadramento, escrita de quadro, transformação, payloads (inclui `CNFAccountLogin`/`SelChar`/`CNFCharacterLogin`/`StructMob`/`CharacterLoginFail`), taxonomia e catálogo |
| `contrato` (assunto `pacotes`) | `tests/contrato/pacotes.rs` | 10 | fixtures sintéticas de login, ação, personagem (`character_login.json`, 20 B) e header; checksum e truncamento recusados |
| `contrato` (assunto `limites`) | `tests/contrato/limites.rs` | 10 | sem panic em prefixo/tamanho, `split_frame_exact`, `inspect_exact`, `decode_checked`, string fixa, política de checksum, 256 `KeyWord`, contrato de erro dos 26 payloads (inclui header-only `CharacterLoginFail` com truncamento e tamanho divergente) e `Size`/truncamento do codec |
| `integracao` (assunto `roundtrip`) | `tests/integracao/roundtrip.rs` | 4 | composição do pacote, 26 payloads no fio, checksum estrito e opcode/tamanho inválidos |
| **Total** |  | **88** | `cargo test --manifest-path crates/wyd-protocol/Cargo.toml --locked` |

Os fixtures de `tests/fixtures/cliente/` são sintéticos e versionados; `captura-handshake.json` está
vazio (`"conexoes": []`) e não é prova de `LPRT-03`. O catálogo de captura continua em 0 de 5 famílias
(`goldens/catalogo.md` §1).

## O que cada teste precisa provar

1. **Nenhum byte afirmado sem prova:** toda afirmação de layout aponta para golden `G-<familia>-<nn>` ou captura datada.
2. **Nenhum panic em decode:** fuzz de decode não panica em nenhum input até o limite.
3. **Checksum divergente é recusado:** sem modo tolerante (`LPRT-02`).
4. **Frame no limite:** `Size = 8192` aceito, acima recusado com erro tipado (`LPRT-07`).
5. **Opcode desconhecido:** devolve `UnknownType`, não queda (`LPRT-08`).
6. **Roundtrip:** encode(decode(x)) == x para todo frame válido.
7. **Gerador reprodutível:** saída determinística, diff no CI (`LPRT-16`).

## Isolamento

- Testes Rust com `cargo test`; um banco/contêiner não é necessário para o codec (puro).
- Fixtures por factory de bytes; nenhum id mágico.
- Proibido `sleep` como sincronização.
- Nenhum estado global entre testes; nenhum `#[ignore]` sem issue dona.
- Cobertura mínima de 85% por capacidade, não por linha (`LPRT-15`); código gerado fica fora da métrica de linha.

## Comandos

```bash
cargo test --manifest-path crates/wyd-protocol/Cargo.toml --locked
cargo clippy --manifest-path crates/wyd-protocol/Cargo.toml --all-targets -- -D warnings
cargo llvm-cov --manifest-path crates/wyd-protocol/Cargo.toml --fail-under-lines 85
```

O alvo de 85% vem de `estrategia-de-testes.md` §6 e é medido na verificação do sistema; cobertura de linha não substitui os sete comportamentos acima.

## CI, cobertura e monitoramento

- **CI:** o job `esqueleto` de `.github/workflows/ci.yml` roda, para cada crate da matriz, `cargo fmt --check`, `clippy --all-targets -- -D warnings` e `cargo test --locked` (action `testes-rust`); o `cargo deny check` roda no job `audit e deny`.
- **Cobertura:** o alvo é 85% por capacidade, medido na verificação do sistema; nenhum job mede cobertura deste crate — o job `coverage-db` cobre `wyd-db` com PostgreSQL 17 e piso de 85% de linha (desde 2026-12-07) e o `cobertura` cobre `wyd-launcher` com o mesmo piso (medido em 2026-11-29). Cobertura de linha não substitui os comportamentos listados acima; `#[ignore]` exige issue dona e prazo.
- **Monitoramento:** Diff de golden, diff da tabela congelada e falha de roundtrip. O crate é puro e não expõe runtime; a prova é o job de CI e o catálogo de goldens, não uma métrica de servidor.
- **Critério verificável:** o comando de teste e a verificação de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de golden, roundtrip e fuzz verdes; nenhuma página de `wire/` ou `payloads/` reprovada; nenhuma lacuna de escopo aberta; total do catálogo publicado com fonte e data. `LPRT-03` e `LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro (implementação e e2e reais); a captura real do `WYD.exe` segue evidência operacional pendente para golden.
