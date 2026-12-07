# Builds reproduzíveis do launcher (item 8)

Script: `build-launcher-twice.sh`

Compila `wyd-launcher-ui` duas vezes em ambiente determinístico (`SOURCE_DATE_EPOCH=0`,
`RUSTFLAGS=--remap-path-prefix=/=/`, profile `release` com `strip`, `panic=abort`,
`codegen-units=1`, `lto=true`) e compara o SHA-256. Sai com 0 apenas se os dois
hashes forem idênticos.

## Como rodar

```bash
wyd-ops/scripts/reproducible/build-launcher-twice.sh
```

## Artefatos assinados

O launcher embute a chave pública de manifesto (`WYD_MANIFEST_PUBLIC_KEY`) em
compile-time e o CI confere que ela está no binário. A assinatura do manifesto
é verificada pelo próprio launcher em runtime; o hash reproduzível acima prova
que o binário publicado é o que o commit gerou.
EOF
