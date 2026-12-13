//! Decisão pura entre aplicar, nada fazer ou parar por drift.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/migrate/migration/plan.md`.

use crate::migracao::serie::aplicada::MigracaoAplicada;
use crate::migracao::serie::conjunto::ConjuntoMigracoes;
use crate::migracao::serie::versao::Versao;
use std::collections::HashMap;

/// O que o runner deve fazer.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plano {
    /// Disco e ledger coincidem; nada a fazer.
    UpToDate,
    /// Pendentes, em ordem crescente.
    Apply(Vec<Versao>),
    /// Todos os achados, em ordem crescente de versão.
    Desvio(Vec<Desvio>),
}

/// Uma divergência entre disco e ledger.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desvio {
    /// Versão afetada pela divergência.
    pub version: Versao,
    /// Causa da divergência.
    pub kind: TipoDesvio,
}

/// As três causas de drift.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoDesvio {
    /// O conteúdo do arquivo mudou depois de aplicado.
    SomaVerificacao,
    /// O slug do arquivo mudou depois de aplicado.
    Slug,
    /// O ledger tem uma versão que não existe mais no disco.
    MissingFile,
}

/// Compara a série do disco com as linhas aplicadas.
#[must_use]
pub fn plan(set: &ConjuntoMigracoes, applied: &[MigracaoAplicada]) -> Plano {
    let por_versao: HashMap<Versao, &MigracaoAplicada> = applied
        .iter()
        .map(|migration| (migration.version, migration))
        .collect();
    let mut pendentes = Vec::new();
    let mut findings = Vec::new();

    for entry in set.iter() {
        match por_versao.get(&entry.raw.version) {
            None => pendentes.push(entry.raw.version),
            Some(aplicada) if aplicada.checksum != entry.checksum => {
                findings.push(Desvio {
                    version: entry.raw.version,
                    kind: TipoDesvio::SomaVerificacao,
                });
            }
            Some(aplicada) if aplicada.slug != entry.raw.slug => {
                findings.push(Desvio {
                    version: entry.raw.version,
                    kind: TipoDesvio::Slug,
                });
            }
            Some(_) => {}
        }
    }

    for aplicada in applied {
        if set.get(aplicada.version).is_none() {
            findings.push(Desvio {
                version: aplicada.version,
                kind: TipoDesvio::MissingFile,
            });
        }
    }

    findings.sort_by_key(|drift| drift.version);
    if !findings.is_empty() {
        Plano::Desvio(findings)
    } else if !pendentes.is_empty() {
        Plano::Apply(pendentes)
    } else {
        Plano::UpToDate
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migracao::serie::conjunto::ConjuntoMigracoes;
    use crate::migracao::serie::soma_verificacao::SomaVerificacao;
    use crate::migracao::serie::versao::{Slug, Versao};

    fn set() -> ConjuntoMigracoes {
        let sql = "-- migrate:up\nSELECT 1;\n-- migrate:down\nSELECT 2;\n";
        ConjuntoMigracoes::build(vec![
            ("0001_first".into(), sql.into()),
            ("0002_second".into(), sql.into()),
            ("0003_third".into(), sql.into()),
        ])
        .expect("set")
    }

    fn applied(version: u32, slug: &str, content: &[u8]) -> MigracaoAplicada {
        MigracaoAplicada {
            version: Versao::new(version).expect("version"),
            slug: Slug::new(slug).expect("slug"),
            checksum: SomaVerificacao::of(content),
        }
    }

    const SQL: &[u8] = b"-- migrate:up\nSELECT 1;\n-- migrate:down\nSELECT 2;\n";

    #[test]
    fn empty_ledger_applies_all() {
        assert_eq!(
            plan(&set(), &[]),
            Plano::Apply(vec![
                Versao::new(1).expect("1"),
                Versao::new(2).expect("2"),
                Versao::new(3).expect("3")
            ])
        );
    }

    #[test]
    fn full_ledger_is_up_to_date() {
        let applied = vec![
            applied(1, "first", SQL),
            applied(2, "second", SQL),
            applied(3, "third", SQL),
        ];
        assert_eq!(plan(&set(), &applied), Plano::UpToDate);
    }

    #[test]
    fn partial_applies_only_missing() {
        let applied = vec![applied(1, "first", SQL), applied(3, "third", SQL)];
        assert_eq!(
            plan(&set(), &applied),
            Plano::Apply(vec![Versao::new(2).expect("2")])
        );
    }

    #[test]
    fn checksum_slug_and_missing_file_are_all_reported() {
        let applied = vec![
            applied(1, "renamed", SQL),
            applied(2, "second", b"outro"),
            applied(4, "quarta", b"x"),
        ];
        match plan(&set(), &applied) {
            Plano::Desvio(findings) => {
                assert_eq!(findings.len(), 3);
                assert_eq!(findings[0].kind, TipoDesvio::Slug);
                assert_eq!(findings[1].kind, TipoDesvio::SomaVerificacao);
                assert_eq!(findings[2].kind, TipoDesvio::MissingFile);
            }
            outro => panic!("esperava Desvio; veio {outro:?}"),
        }
    }
}
