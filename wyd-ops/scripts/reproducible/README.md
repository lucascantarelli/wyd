# Builds reproduzíveis do launcher (item 8)

Script: `build-launcher-twice.sh` — **ferramenta de medição, não gate de CI**.

Compila `wyd-launcher-ui` duas vezes em release (`strip`, `panic = abort`, `codegen-units = 1`,
`lto = true`, com `SOURCE_DATE_EPOCH=0` e `--remap-path-prefix=/=/` de `.cargo/config.toml`),
limpa os artefatos de release entre as duas builds e compara o SHA-256. Sai com 0 só quando os
hashes são iguais; sai com 1 também quando `cargo clean -p --release` não remove o executável,
porque aí a segunda build não prova nada.

## Como rodar

```bash
bash wyd-ops/scripts/reproducible/build-launcher-twice.sh
```

## Estado medido (2026-12-09)

O build do launcher **não é reproduzível byte a byte**. Duas builds seguidas no mesmo `target/`
em Windows produzem executáveis de 7 438 336 bytes que diferem em **24 bytes**:

- `0x108`, o `TimeDateStamp` do COFF, que é derivado do conteúdo e por isso muda com o resto;
- ~22 bytes perto de `0x6CDB35`, com passo de 28 bytes entre os grupos — o padrão da tabela de
  assets que o `tauri-build` embute.

Cada build custa ~4 min 50 s com as dependências quentes. Por esse custo e por não haver build
determinística, a prova saiu do CI em 2026-12-09 (decisão do dono): o job `launcher / repro` do
`code-stable.yml` foi removido. A medição fica registrada em `devops/index.md` §12.1.

## O que a prova nunca provou

Até 2026-12-09 o script rodava no PR `launcher / windows-latest` e comparava `cargo clean -p
wyd-launcher-ui` (sem `--release`, que limpa só `target/debug`) com uma build seguinte que
terminava em 0,41 s sem recompilar: os dois hashes batiam por construção.
