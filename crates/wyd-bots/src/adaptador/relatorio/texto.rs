//! Formato texto dos relatórios de QA e de jogo (`B4`/`B5`).
//!
//! O relatório só entrega dados; este adaptador fixa o texto determinístico e o
//! hash FNV-1a do próprio texto, sem payload nem PII.

use std::fmt::Write as _;

use wyd_sim::hash::fnv1a;

use crate::reporting::{RelatorioLogin, RelatorioMovimento, RelatorioQa};

/// Texto determinístico do relatório de QA.
#[must_use]
pub fn formatar(relatorio: &RelatorioQa) -> String {
    let mut out = String::new();
    for passo in &relatorio.passos {
        let _ = writeln!(
            out,
            "rota={};esperado={};obtido={};latencia_ms={}",
            passo.rota,
            passo.esperado,
            passo
                .obtido
                .map_or_else(|| "erro".to_string(), |status| status.to_string()),
            passo.latencia_ms
        );
    }
    if let Some(falha) = &relatorio.falha {
        let _ = writeln!(out, "falha={falha}");
    }
    out
}

/// Hash FNV-1a do texto do relatório.
#[must_use]
pub fn hash(relatorio: &RelatorioQa) -> u64 {
    fnv1a(formatar(relatorio).as_bytes())
}

/// Texto determinístico do relatório de login, sem credencial.
#[must_use]
pub fn formatar_login(relatorio: &RelatorioLogin) -> String {
    let mut out = format!(
        "login;esperado={};obtido={};latencia_ms={}\n",
        if relatorio.esperado_aceito {
            "aceito"
        } else {
            "recusado"
        },
        relatorio
            .obtido_aceito
            .map_or("erro", |aceito| if aceito { "aceito" } else { "recusado" }),
        relatorio.latencia_ms
    );
    if let Some(falha) = &relatorio.falha {
        let _ = writeln!(out, "falha={falha}");
    }
    out
}

/// Texto determinístico do relatório de movimento, sem credencial.
#[must_use]
pub fn formatar_movimento(relatorio: &RelatorioMovimento) -> String {
    let pos = |valor: Option<i16>| {
        valor
            .map(|numero| numero.to_string())
            .unwrap_or_else(|| String::from("-"))
    };
    let tick = relatorio
        .tick
        .map(|numero| numero.to_string())
        .unwrap_or_else(|| String::from("-"));
    let mut out = format!(
        "movimento;esperado={};obtido={};tick={tick};pos_x={};pos_y={};latencia_ms={}\n",
        if relatorio.esperado_concluido {
            "concluido"
        } else {
            "recusado"
        },
        relatorio.obtido_concluido.map_or("erro", |concluido| {
            if concluido {
                "concluido"
            } else {
                "recusado"
            }
        }),
        pos(relatorio.pos_x),
        pos(relatorio.pos_y),
        relatorio.latencia_ms
    );
    if let Some(falha) = &relatorio.falha {
        let _ = writeln!(out, "falha={falha}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelo::passo::PassoQa;

    #[test]
    fn texto_e_hash_sao_estaveis() {
        let relatorio = RelatorioQa {
            passos: vec![PassoQa {
                rota: "/health".to_string(),
                esperado: 200,
                obtido: Some(200),
                latencia_ms: 3,
            }],
            falha: None,
        };
        assert_eq!(
            formatar(&relatorio),
            "rota=/health;esperado=200;obtido=200;latencia_ms=3\n"
        );
        assert_eq!(hash(&relatorio), fnv1a(formatar(&relatorio).as_bytes()));
    }

    #[test]
    fn relatorio_de_jogo_tem_formato_fixo_sem_credencial() {
        let login = RelatorioLogin {
            esperado_aceito: true,
            obtido_aceito: Some(true),
            latencia_ms: 4,
            falha: None,
        };
        assert_eq!(
            formatar_login(&login),
            "login;esperado=aceito;obtido=aceito;latencia_ms=4\n"
        );
        let movimento = RelatorioMovimento {
            esperado_concluido: true,
            obtido_concluido: Some(true),
            tick: Some(77),
            pos_x: Some(9),
            pos_y: Some(8),
            latencia_ms: 5,
            falha: None,
        };
        assert_eq!(
            formatar_movimento(&movimento),
            "movimento;esperado=concluido;obtido=concluido;tick=77;pos_x=9;pos_y=8;latencia_ms=5\n"
        );
    }
}
