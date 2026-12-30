//! Estado da janela sem WebView (`U1`/`U2`).
//!
//! Exercita a conversão do estado devolvido por `wyd_launcher::api` para os DTOs da página
//! e as transições explícitas de `EstadoDaTela` sem abrir Tauri. Cobre o caminho válido
//! (configuração salva reflete no estado), o inválido (arquivo recusado não vira padrão e
//! gera aviso) e as transições recusadas.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use wyd_launcher::api::{EntradaConfig, EXE_PADRAO};
use wyd_launcher_ui::api_local;
use wyd_launcher_ui::estado::{
    estado_dto, ConfigDto, EstadoDaTela, EstadoDto, IntegridadeDto, TransicaoInvalida,
};

const CONFIG_BASE: [u8; 30] = [
    0xe1, 0x1d, 0x07, 0x00, 0x02, 0x00, 0x14, 0x00, 0x14, 0x00, 0xff, 0xff, 0x31, 0x00, 0x02, 0x00,
    0x01, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
];

fn gravar_config(dir: &Path) {
    fs::write(dir.join("Config.bin"), CONFIG_BASE).expect("Config.bin");
}

fn tmpdir(tag: &str) -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "wyd-ui-estado-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("tmp");
    dir
}

fn entrada_teste() -> EntradaConfig {
    EntradaConfig {
        modo_video: 9,
        som: 10,
        musica: 20,
        brilho: 30,
        janela: false,
        dxt: true,
        cursor: 1,
        camera_giratoria: true,
    }
}

fn dto_teste() -> EstadoDto {
    EstadoDto {
        pasta: "/jogo".to_string(),
        executavel: EXE_PADRAO.to_string(),
        executavel_presente: true,
        config: Some(ConfigDto {
            modo_video: 9,
            resolucao: "1280×1024".to_string(),
            som: 10,
            musica: 20,
            brilho: 30,
            janela: false,
            dxt: true,
            cursor: 1,
            camera_giratoria: true,
        }),
        modos: Vec::new(),
        integridade: IntegridadeDto {
            estado: "ausente".to_string(),
            detalhe: "sem manifesto local: nada a conferir".to_string(),
            arquivos: 0,
        },
        avisos: Vec::new(),
        canais: Vec::new(),
    }
}

fn tela_pronta(dto: EstadoDto) -> EstadoDaTela {
    let mut tela = EstadoDaTela::carregando("/jogo", EXE_PADRAO);
    tela.concluir(dto).expect("concluir tela de teste");
    tela
}

#[test]
fn carregando_vira_pronta_ao_concluir() {
    let dto = dto_teste();
    let mut tela = EstadoDaTela::carregando("/jogo", EXE_PADRAO);

    assert!(tela.esta_carregando());
    assert_eq!(tela.dir(), Path::new("/jogo"));
    assert_eq!(tela.exe(), EXE_PADRAO);
    assert_eq!(tela.estado(), None);

    tela.concluir(dto.clone()).expect("concluir");

    assert!(!tela.esta_carregando());
    assert_eq!(tela.dir(), Path::new("/jogo"));
    assert_eq!(tela.exe(), EXE_PADRAO);
    assert_eq!(tela.estado(), Some(&dto));
}

#[test]
fn concluir_fora_de_carregamento_e_recusado_sem_perder_estado() {
    let dto = dto_teste();
    let mut tela = tela_pronta(dto.clone());

    let erro = tela.concluir(dto_teste()).expect_err("duas conclusões");

    assert_eq!(erro, TransicaoInvalida::ConcluirForaDeCarregamento);
    assert!(!tela.esta_carregando());
    assert_eq!(tela.estado(), Some(&dto));
}

#[test]
fn recarregar_pronta_volta_a_carregando_e_conclui_de_novo() {
    let mut tela = tela_pronta(dto_teste());

    tela.recarregar().expect("recarregar");
    assert!(tela.esta_carregando());
    assert_eq!(tela.dir(), Path::new("/jogo"));
    assert_eq!(tela.exe(), EXE_PADRAO);
    assert_eq!(tela.estado(), None);

    let atualizado = dto_teste();
    tela.concluir(atualizado.clone()).expect("concluir de novo");
    assert_eq!(tela.estado(), Some(&atualizado));
}

#[test]
fn recarregar_durante_carga_e_recusado() {
    let mut tela = EstadoDaTela::carregando("/jogo", EXE_PADRAO);

    assert_eq!(
        tela.recarregar(),
        Err(TransicaoInvalida::RecarregarCarregando)
    );
    assert!(tela.esta_carregando());
    assert_eq!(tela.dir(), Path::new("/jogo"));
}

#[test]
fn trocar_pasta_pronta_preserva_exe_e_volta_a_carregar() {
    let mut tela = tela_pronta(dto_teste());

    tela.trocar_pasta("/novo").expect("trocar pasta");

    assert!(tela.esta_carregando());
    assert_eq!(tela.dir(), Path::new("/novo"));
    assert_eq!(tela.exe(), EXE_PADRAO);
    assert_eq!(tela.estado(), None);

    let mut dto = dto_teste();
    dto.pasta = "/novo".to_string();
    tela.concluir(dto.clone()).expect("concluir novo");
    assert_eq!(tela.estado(), Some(&dto));
}

#[test]
fn trocar_pasta_durante_carga_e_recusado() {
    let mut tela = EstadoDaTela::carregando("/jogo", EXE_PADRAO);

    assert_eq!(
        tela.trocar_pasta("/novo"),
        Err(TransicaoInvalida::TrocarPastaCarregando)
    );
    assert!(tela.esta_carregando());
    assert_eq!(tela.dir(), Path::new("/jogo"));
}

#[test]
fn transicao_invalida_tem_mensagem_estavel() {
    assert!(TransicaoInvalida::ConcluirForaDeCarregamento
        .to_string()
        .contains("não há carregamento"));
    assert!(TransicaoInvalida::RecarregarCarregando
        .to_string()
        .contains("já está carregando"));
    assert!(TransicaoInvalida::TrocarPastaCarregando
        .to_string()
        .contains("trocar a pasta"));
}

#[test]
fn fluxo_real_recarrega_apos_salvar_e_troca_pasta() {
    let dir = tmpdir("fluxo");
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    let mut tela = EstadoDaTela::carregando(&dir, EXE_PADRAO);
    let inicial = estado_dto(api_local().estado(tela.dir(), tela.exe()));
    tela.concluir(inicial).expect("estado inicial");
    assert!(
        tela.estado().expect("pronta").config.is_none(),
        "sem Config.bin não há configuração inventada"
    );

    gravar_config(&dir);
    api_local()
        .salvar(&dir, &entrada_teste())
        .expect("salvar no núcleo");
    tela.recarregar().expect("recarregar após salvar");
    let apos_salvar = estado_dto(api_local().estado(tela.dir(), tela.exe()));
    tela.concluir(apos_salvar).expect("estado após salvar");
    assert_eq!(
        tela.estado()
            .expect("pronta")
            .config
            .as_ref()
            .expect("config")
            .modo_video,
        9
    );
    assert!(tela.estado().expect("pronta").executavel_presente);

    let outro = tmpdir("fluxo-outro");
    tela.trocar_pasta(&outro).expect("trocar pasta real");
    assert!(tela.esta_carregando());
    let apos_troca = estado_dto(api_local().estado(tela.dir(), tela.exe()));
    tela.concluir(apos_troca).expect("estado após troca");
    assert_eq!(
        tela.estado().expect("pronta").pasta,
        outro.display().to_string()
    );
    assert!(!tela.estado().expect("pronta").executavel_presente);

    fs::remove_dir_all(&dir).ok();
    fs::remove_dir_all(&outro).ok();
}

#[test]
fn pasta_nova_mapeia_padrao_aviso_e_integridade_ausente() {
    let dir = tmpdir("novo");
    let estado = estado_dto(api_local().estado(&dir, EXE_PADRAO));

    assert_eq!(estado.pasta, dir.display().to_string());
    assert_eq!(estado.executavel, EXE_PADRAO);
    assert!(!estado.executavel_presente);
    assert_eq!(estado.modos.len(), 11);
    assert_eq!(estado.modos[0].indice, 1);
    assert_eq!(estado.integridade.estado, "ausente");
    assert_eq!(estado.integridade.arquivos, 0);
    assert!(
        estado.config.is_none(),
        "o launcher não traz configuração padrão do cliente"
    );
    assert!(
        estado
            .avisos
            .iter()
            .any(|aviso| aviso.contains("Config.bin")),
        "avisos: {:?}",
        estado.avisos
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn estado_valido_reflete_configuracao_salva_e_executavel() {
    let dir = tmpdir("valido");
    gravar_config(&dir);
    fs::write(dir.join(EXE_PADRAO), b"exe falso").expect("exe");
    api_local()
        .salvar(&dir, &entrada_teste())
        .expect("salvar no núcleo");

    let estado = estado_dto(api_local().estado(&dir, EXE_PADRAO));

    assert!(estado.executavel_presente);
    assert!(estado.avisos.is_empty(), "avisos: {:?}", estado.avisos);
    let config = estado.config.expect("config lida");
    assert_eq!(config.modo_video, 9);
    assert_eq!(config.resolucao, "1280×1024");
    assert_eq!((config.som, config.musica, config.brilho), (10, 20, 30));
    assert!(!config.janela);
    assert!(config.dxt);
    assert_eq!(config.cursor, 1);
    assert!(config.camera_giratoria);
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn estado_invalido_recusa_sem_fallback_com_aviso() {
    let dir = tmpdir("invalido");
    fs::write(dir.join("Config.bin"), b"curto").expect("config inválida");

    let estado = estado_dto(api_local().estado(&dir, EXE_PADRAO));

    assert!(estado.config.is_none(), "arquivo inválido não vira padrão");
    assert!(
        estado
            .avisos
            .iter()
            .any(|aviso| aviso.contains("Config.bin recusado")),
        "avisos: {:?}",
        estado.avisos
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn integridade_mapeia_situacao_e_detalhe_sem_duplicar_em_avisos() {
    let dir = tmpdir("legado");
    fs::write(dir.join("manifest.txt"), b"legado").expect("manifest.txt");

    let estado = estado_dto(api_local().estado(&dir, EXE_PADRAO));

    assert!(
        estado.integridade.detalhe.contains("formato legado"),
        "detalhe: {}",
        estado.integridade.detalhe
    );
    assert!(
        !estado
            .avisos
            .iter()
            .any(|aviso| aviso.contains("formato legado")),
        "avisos repetem a integridade: {:?}",
        estado.avisos
    );
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn dto_serializa_os_campos_que_a_pagina_le() {
    let dir = tmpdir("serializa");
    gravar_config(&dir);
    let estado = estado_dto(api_local().estado(&dir, EXE_PADRAO));
    let json = serde_json::to_value(&estado).expect("serializar estado");

    assert_eq!(json["executavel"], EXE_PADRAO);
    assert_eq!(json["config"]["modo_video"], 7);
    assert_eq!(json["integridade"]["estado"], "ausente");
    assert!(json["modos"]
        .as_array()
        .is_some_and(|modos| modos.len() == 11));
    assert!(json["avisos"].as_array().is_some());
    assert!(json["canais"].as_array().is_some());
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn estado_exibe_canais_gravados_na_pasta_do_cliente() {
    let dir = tmpdir("canais");
    let bin = wyd_launcher::serverlist::build(&[wyd_launcher::serverlist::Entrada {
        grupo: 1,
        canal: 1,
        endereco: "127.0.0.1".to_string(),
    }])
    .expect("serverlist");
    let sn = wyd_launcher::serverlist::build_sn(
        &[1],
        None,
        &[(1, "WYD".to_string())].into_iter().collect(),
    )
    .expect("sn");
    fs::write(dir.join("serverlist.bin"), bin).expect("bin");
    fs::write(dir.join("sn.bin"), sn).expect("sn");

    let estado = estado_dto(api_local().estado(&dir, EXE_PADRAO));

    assert_eq!(estado.canais.len(), 1);
    assert_eq!(estado.canais[0].grupo, 1);
    assert_eq!(estado.canais[0].canal, 1);
    assert_eq!(estado.canais[0].endereco, "127.0.0.1");
    assert_eq!(estado.canais[0].servidor, "WYD");
    fs::remove_dir_all(&dir).ok();
}
