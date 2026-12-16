//! Leitura e gravação do `Config.bin` — fachada do caso de uso com adaptador local.
//!
//! O modelo, a tabela de modos e a validação de faixa moram em
//! [`crate::modelo::configuracao`]; o caso de uso mora em
//! [`crate::aplicacao::preparar_configuracao`] e recebe a porta
//! [`crate::porta::arquivo::Arquivo`]. Esta fachada mantém as assinaturas históricas [`ler`],
//! [`ler_ou_padrao`] e [`salvar`] com o adaptador [`ArquivoLocal`].

use std::path::Path;

use crate::adaptador::arquivo::ArquivoLocal;
use crate::aplicacao::preparar_configuracao as caso;

pub use crate::aplicacao::preparar_configuracao::{Gravacao, FILE_NAME};
pub use crate::modelo::configuracao::{
    ConfigError, ConfigJogo, ModoVideo, MODOS, TAMANHO, VERSAO_PADRAO,
};

/// Lê `<dir>/Config.bin`.
pub fn ler(dir: &Path) -> Result<ConfigJogo, ConfigError> {
    caso::ler(dir, &ArquivoLocal)
}

/// Lê a config do jogo ou devolve a padrão quando o arquivo ainda não existe.
///
/// A janela abre com alguma configuração mesmo em instalação nova; o motivo do fallback volta
/// junto para aparecer no rodapé.
pub fn ler_ou_padrao(dir: &Path) -> (ConfigJogo, Option<String>) {
    caso::ler_ou_padrao(dir, &ArquivoLocal)
}

/// Grava `<dir>/Config.bin` de forma atômica, com `.bak` do anterior.
///
/// Conteúdo idêntico não é reescrito (`changed = false`); troca de valor guarda o arquivo
/// anterior em `Config.bin.bak`, como o resto do launcher faz.
///
/// Não revalida faixas: quem protege a gravação são os `definir_*` (a janela não escolhe valor
/// fora da faixa), e revalidar aqui recusaria salvar a configuração de um jogador que veio do
/// cliente com valor que o cliente aplica.
pub fn salvar(dir: &Path, cfg: &ConfigJogo) -> Result<Gravacao, ConfigError> {
    caso::salvar(dir, cfg, &ArquivoLocal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelo::configuracao::REAL;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn tmpdir(tag: &str) -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "wyd-config-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("tmp");
        dir
    }

    #[test]
    fn ler_sem_arquivo_devolve_padrao_com_motivo() {
        let dir = tmpdir("sem-arquivo");
        let (cfg, motivo) = ler_ou_padrao(&dir);
        assert_eq!(cfg, ConfigJogo::padrao());
        assert!(motivo.unwrap_or_default().contains("ainda não existe"));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn salvar_grava_e_nao_reescreve_igual() {
        let dir = tmpdir("salvar");
        let mut cfg = ConfigJogo::parse(&REAL).expect("real");
        cfg.definir_som(70).expect("som");

        let primeiro = salvar(&dir, &cfg).expect("grava");
        assert!(primeiro.changed);
        assert!(
            primeiro.backup.is_none(),
            "primeira escrita não tem anterior"
        );
        assert_eq!(ler(&dir).expect("lê"), cfg);

        let segundo = salvar(&dir, &cfg).expect("regrava");
        assert!(!segundo.changed, "conteúdo idêntico não é reescrito");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn salvar_guarda_backup_do_anterior() {
        let dir = tmpdir("backup");
        let original = ConfigJogo::parse(&REAL).expect("real");
        salvar(&dir, &original).expect("grava original");

        let mut novo = original;
        novo.definir_som(5).expect("som");
        let gravacao = salvar(&dir, &novo).expect("troca");

        let backup = gravacao.backup.expect("backup criado");
        assert_eq!(fs::read(backup).expect("lê bak"), REAL.to_vec());
        assert_eq!(ler(&dir).expect("lê"), novo);
        assert!(
            !dir.join(format!("{FILE_NAME}.tmp")).exists(),
            "tmp não sobra"
        );
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn arquivo_ilegivel_nao_vira_panico() {
        let dir = tmpdir("lixo");
        fs::write(dir.join(FILE_NAME), [0xff, 0x00, 0x01]).expect("escreve");
        let (cfg, motivo) = ler_ou_padrao(&dir);
        assert_eq!(cfg, ConfigJogo::padrao());
        assert!(motivo.unwrap_or_default().contains("recusado"));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn config_fora_da_faixa_da_ui_e_lida_e_preservada() {
        // O cliente aplica som e música sem recorte (`0x54a365`/`0x54a378`) e só recorta o
        // brilho; um arquivo com 150/255 não pode ser recusado nem reescrito com outro valor.
        let mut bytes = REAL;
        bytes[6] = 0x96; // Config[2] = 150
        bytes[7] = 0x00;
        bytes[12] = 0xff; // Config[5] = 255
        bytes[13] = 0x00;
        let cfg = ConfigJogo::parse(&bytes).expect("arquivo do cliente é aceito");
        assert_eq!(cfg.valores()[2], 150);
        assert_eq!(cfg.som(), 100, "a janela mostra a faixa que ela oferece");
        assert_eq!(cfg.brilho(), 100);
        assert_eq!(cfg.to_bytes(), bytes.to_vec(), "byte a byte preservado");

        let dir = tmpdir("fora-da-faixa");
        let gravacao = salvar(&dir, &cfg).expect("salva o que veio do cliente");
        assert!(gravacao.changed);
        assert_eq!(fs::read(dir.join(FILE_NAME)).expect("lê"), bytes.to_vec());
        fs::remove_dir_all(&dir).ok();
    }
}
