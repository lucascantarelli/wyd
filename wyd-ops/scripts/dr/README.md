# Drill de backup/restore (DR)

Script: `drill-backup-restore.sh`

O drill prova, de ponta a ponta, que um banco PostgreSQL pode ser copiado com
`pg_dump` e restaurado com `psql`, voltando com os mesmos dados.

## Como rodar

```bash
wyd-ops/scripts/dr/drill-backup-restore.sh
```

Sai com código 0 apenas se backup + restore + verificação passarem.

## O que o drill faz

1. Sobe um Postgres 16 efêmero em Docker.
2. Cria a tabela `dr_check` com 3 linhas.
3. Faz backup com `pg_dump` (formato texto).
4. Derruba e recria o banco.
5. Restaura a partir do backup.
6. Confere que as 3 linhas voltaram.

## Limitações

- O drill usa dados sintéticos; não exercita o schema real nem as migrations.
- RPO/RTO de produção dependem do fornecedor e da rotina de backup real, que
  permanecem pendentes (ver `Q-RET-7`).
- Requer Docker no PATH.
EOF
