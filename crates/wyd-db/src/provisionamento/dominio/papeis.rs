//! Estado desejado dos papéis e do schema `public`.
//!
//! Página dona: `planejamento-0.1.0/wyd-db/src/provision/spec.md` §2 e §4.
//! Nada aqui lê ambiente, arquivo ou relógio.

use std::fmt::Write as _;

/// Um papel de cluster, com a membership **direta** que ele precisa ter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EspecificacaoPapel {
    /// Nome do papel, sempre prefixado por `wyd_`.
    pub name: &'static str,
    /// `true` emite `LOGIN`; `false`, `NOLOGIN`.
    pub login: bool,
    /// Membership direta, um nível, sem repetição.
    pub member_of: &'static [&'static str],
}

/// Os seis papéis da série 0.1.0, na ordem de emissão do SQL.
pub const PAPEIS: &[EspecificacaoPapel] = &[
    EspecificacaoPapel {
        name: "wyd_owner",
        login: false,
        member_of: &[],
    },
    EspecificacaoPapel {
        name: "wyd_migrator",
        login: true,
        member_of: &["wyd_owner"],
    },
    EspecificacaoPapel {
        name: "wyd_game",
        login: true,
        member_of: &[],
    },
    EspecificacaoPapel {
        name: "wyd_portal",
        login: true,
        member_of: &[],
    },
    EspecificacaoPapel {
        name: "wyd_admin",
        login: true,
        member_of: &[],
    },
    EspecificacaoPapel {
        name: "wyd_read",
        login: true,
        member_of: &[],
    },
];

/// Nome do papel que possui os schemas.
pub const PAPEL_DONO: &str = "wyd_owner";

/// Nome do papel que aplica a série — o único aceito pelo preflight do runner.
pub const PAPEL_MIGRADOR: &str = "wyd_migrator";

const _: () = assert!(PAPEIS.len() == 6);

/// Membership direta esperada, como pares `(dono, membro)`.
pub fn vinculos() -> impl Iterator<Item = (&'static str, &'static str)> {
    PAPEIS
        .iter()
        .flat_map(|role| role.member_of.iter().map(move |owner| (*owner, role.name)))
}

/// Renderiza o conteúdo completo de `db/roles.sql`. Determinístico: mesma
/// entrada, mesmo `String`.
#[must_use]
pub fn gerar() -> String {
    let mut out = String::new();
    out.push_str("-- db/roles.sql — GERADO por `wyd-db provision render`. Não editar à mão.\n");
    out.push_str("-- Papéis do cluster e o schema `public` deste banco: uma vez por banco, reexecutar é no-op. Não é migration.\n");
    out.push_str("DO $$\nBEGIN\n");
    for role in PAPEIS {
        let _ = writeln!(
            out,
            "  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = '{}') THEN",
            role.name
        );
        let attribute = if role.login { "LOGIN" } else { "NOLOGIN" };
        let _ = writeln!(out, "    CREATE ROLE {} {};", role.name, attribute);
        out.push_str("  END IF;\n");
    }
    out.push_str("END $$;\n\n");
    out.push_str("-- membership separada: `IN ROLE` só vale na criação do papel\n");
    for (owner, member) in vinculos() {
        let _ = writeln!(out, "GRANT {owner} TO {member};");
    }
    out.push_str("\n-- `public` existe com o banco, antes da série, e é onde o runner cria o ledger: o estado dele é de\n");
    out.push_str("-- ambiente, não de migration. `PUBLIC` não escreve em `public`; `wyd_migrator` atravessa e cria ali.\n");
    out.push_str("REVOKE CREATE ON SCHEMA public FROM PUBLIC;\n");
    out.push_str("GRANT USAGE, CREATE ON SCHEMA public TO wyd_migrator;\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn texto() -> String {
        gerar()
    }

    #[test]
    fn spec_table_is_consistent() {
        assert_eq!(PAPEIS.len(), 6);
        let mut nomes = HashSet::new();
        for role in PAPEIS {
            assert!(role.name.starts_with("wyd_"), "prefixo: {}", role.name);
            assert!(nomes.insert(role.name), "nome repetido: {}", role.name);
            assert!(!role.member_of.contains(&role.name), "auto-membership");
            assert!(role.member_of.len() <= 1, "membership de um nível");
            for dono in role.member_of {
                assert!(
                    PAPEIS.iter().any(|outro| outro.name == *dono),
                    "dono inexistente: {dono}"
                );
            }
        }
        let nologin = PAPEIS.iter().filter(|role| !role.login).count();
        assert_eq!(nologin, 1, "só wyd_owner é NOLOGIN");
        assert_eq!(PAPEL_DONO, "wyd_owner");
    }

    #[test]
    fn render_is_stable() {
        assert_eq!(texto(), texto());
        assert!(!texto().contains('\r'));
        assert!(texto().ends_with('\n'));
    }

    #[test]
    fn render_matches_golden() {
        let golden = include_str!("../../../tests/golden/roles.sql");
        assert_eq!(texto(), golden);
    }

    #[test]
    fn render_emits_no_forbidden_sql() {
        let minusculo = texto().to_lowercase();
        for proibido in [
            "password",
            "alter role",
            "drop role",
            "drop owned",
            "insert into",
            "update ",
            "delete from",
            "truncate",
        ] {
            assert!(
                !minusculo.contains(proibido),
                "gerar não pode emitir {proibido}"
            );
        }
    }

    #[test]
    fn every_role_is_guarded_and_created() {
        let sql = texto();
        for role in PAPEIS {
            let guarda = format!("rolname = '{}'", role.name);
            let criacao = format!("CREATE ROLE {} ", role.name);
            assert_eq!(sql.matches(&guarda).count(), 1, "guarda de {}", role.name);
            assert_eq!(sql.matches(&criacao).count(), 1, "criação de {}", role.name);
        }
    }

    #[test]
    fn migrator_is_member_of_owner() {
        assert!(vinculos().any(|(dono, membro)| dono == PAPEL_DONO && membro == PAPEL_MIGRADOR));
        assert!(texto().contains("GRANT wyd_owner TO wyd_migrator;"));
    }
}
