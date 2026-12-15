> Pergunta: "como o `wyd-ops` prova CI, imagem, ambiente e deploy sem inventar métrica?"
> Público: QA e desenvolvedor do `wyd-ops`
> Dono: equipe do `wyd-ops`
> Base: `AGENTS.md` §8; `wyd-ops/docs/index.md`; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-15

**Estado:** vigente.

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | scripts de notificação e verificação de documentação | saída dos scripts e build estrito | funções puras; `node --test` e `make doc-build` |
| Contrato | `.github/actions/` e workflows | permissões, pinos e chamada dos checks | leitura e revisão do diff |
| Integração | ambiente efêmero | smoke de Compose e banco | ambiente efêmero |
| Sistema | GitHub Pages e imagem publicada | healthcheck HTTP e rollback | imagem publicada |
| E2E | — | — | — |
| Propriedade | — | — | — |

## O que cada teste precisa provar

1. **CI:** workflow verde em PR; permissões mínimas; pin por SHA.
2. **Imagem:** build reproduzível; sem segredo.
3. **Ambiente:** up/down; seed aplicado; sem estado global.
4. **Monitoramento:** métricas presentes; log sem payload/PII.
5. **Segredos:** varredura de segredo no repo.
6. **Deploy:** deploy em staging; rollback validado.
7. **Verificação:** `make doc-build` verde.

## Isolamento

- Testes em ambiente efêmero por execução.
- Proibido `sleep` como sincronização.
- Cobertura mínima de 85% onde houver suíte medida.

## Comandos

```bash
make doc-build
node --test wyd-ops/scripts/notificacao/*.mjs  # quando houver teste do script
```

## CI, cobertura e monitoramento

- **CI:** `.github/workflows/ci.yml` valida Compose e o job `gate-docs` roda a verificação documental; o deploy continua manual e fora do CI até a implementação de F3/F4 e a aplicação de `OPS-04`.
- **Cobertura:** é de verificação e de artefato: pipeline, imagem, ambiente, monitoramento, segredo e rollback precisam de execução registrada; não há percentual de linha sem crate.
- **Monitoramento:** status da verificação, build da imagem, deploy, `ready` do servidor, Prometheus/Loki e alertas do baseline. A página `baseline-seguranca-monitoramento-deploy.md` é o dono dos limiares e do que ainda não foi executado.
- **Critério verificável:** o comando de teste e a verificação de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

CI, imagem, ambiente, monitoramento, segredos e deploy verdes; verificação verde; `RF-OPS` numerados; nenhuma lacuna de organização aberta. O dashboard existe e o registro de lacunas vive em `docs/lacunas.md`.
