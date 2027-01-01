#![cfg(feature = "pg")]

//! Processo real do `wyd-server` + PostgreSQL 17 + cliente CPSock via TCP.
//!
//! Prova o caminho de produção completo que o teste de biblioteca não cobria: sobe o binário
//! com `WYD_DB_URL_GAME`, conecta um cliente TCP, faz o login CPSock, seleciona o personagem,
//! confere a linha em `game.session`, o release com `released_reason = 'disconnect'` e o
//! checkpoint de posição/versão ao fechar o socket, e refaz o login na mesma conta para provar
//! que a sessão nova recupera o estado persistido. Também prova que banco indisponível e gravação
//! recusada fecham a conexão sem publicar `CNFAccountLogin`. A sincronização usa as linhas de log
//! do processo e o socket, sem `sleep`.
//!
//! Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, retorna sem rodar; o comando com PostgreSQL
//! descartável é o que prova o fluxo.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use sqlx::PgPool;
use wyd_protocol::payload::{
    Action, CNFAccountLogin, CNFCharacterLogin, CreateMob, DBCNFServerChange, WirePayload,
};
use wyd_protocol::PROTOCOL_VERSION;

use super::login_comum::{
    abrir_pool, campo_da_linha, enviar_login_e_ler_ate_fechar, frame_action, frame_login_token,
    frame_whisper, ler_entrada_em_cena, ler_resposta, runtime, selecionar_personagem,
    sessao_por_conta, trocar_e_manter, trocar_frame_e_manter, url_setup, url_wyd_game, SENHA,
};
use super::sessao_pg::{limpar, posicao_personagem, semear, Cenario};

/// Serializa os testes que leem ou alteram `game.server_channel` do canal 2.
pub(super) static CANAL_DOIS: Mutex<()> = Mutex::new(());

pub(super) struct PastaTemporaria(PathBuf);

impl Drop for PastaTemporaria {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) fn preparar_contas(login: &str) -> (PastaTemporaria, PathBuf) {
    let dir = std::env::temp_dir().join(format!("wyd-sessao-proc-{}-{login}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp");
    let contas = dir.join("contas.dev");
    let hash = wyd_server::adaptador::saida::arquivo::hash_de_senha(SENHA).expect("hash");
    std::fs::write(&contas, format!("{login}:{hash}\n")).expect("contas");
    (PastaTemporaria(dir), contas)
}

pub(super) struct Processo {
    filho: Child,
    linhas: Receiver<String>,
    stderr: Arc<Mutex<String>>,
    pub(super) login: String,
    pub(super) health: String,
    leitor_stdout: Option<JoinHandle<()>>,
    leitor_stderr: Option<JoinHandle<()>>,
}

impl Processo {
    fn subir(contas: &Path, dsn: &str) -> Self {
        Self::subir_com(
            contas,
            dsn,
            1,
            None,
            "login,game,metrics,-control,-delivery",
        )
    }

    pub(super) fn subir_com(
        contas: &Path,
        dsn: &str,
        canal: i16,
        chave: Option<&str>,
        features: &str,
    ) -> Self {
        let mut comando = Command::new(env!("CARGO_BIN_EXE_wyd-server"));
        comando
            .env("WYD_SERVER_GROUP_ID", "1")
            .env("WYD_SERVER_CHANNEL", canal.to_string())
            .env("WYD_SERVER_HEALTH_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_METRICS_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_GAME_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_CPSOCK_BIND", "127.0.0.1:0")
            .env("WYD_SERVER_ACCOUNTS", contas)
            .env("WYD_SERVER_FEATURES", features)
            .env("WYD_DB_URL_GAME", dsn)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(chave) = chave {
            comando.env("WYD_SERVER_CROSSOVER_KEY", chave);
        }
        let mut filho = comando.spawn().expect("sobe o wyd-server");
        let stdout = filho.stdout.take().expect("stdout");
        let stderr = filho.stderr.take().expect("stderr");
        let (tx, rx) = mpsc::channel::<String>();
        let leitor_stdout = std::thread::spawn(move || {
            for linha in BufReader::new(stdout).lines() {
                let Ok(linha) = linha else { break };
                if tx.send(linha).is_err() {
                    // Drena o pipe até o processo encerrar.
                }
            }
        });
        let buffer_stderr = Arc::new(Mutex::new(String::new()));
        let buffer_clone = Arc::clone(&buffer_stderr);
        let leitor_stderr = std::thread::spawn(move || {
            let mut leitor = BufReader::new(stderr);
            let mut linha = String::new();
            loop {
                linha.clear();
                match leitor.read_line(&mut linha) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        if let Ok(mut texto) = buffer_clone.lock() {
                            texto.push_str(&linha);
                        }
                    }
                }
            }
        });
        let mut processo = Self {
            filho,
            linhas: rx,
            stderr: buffer_stderr,
            login: String::new(),
            health: String::new(),
            leitor_stdout: Some(leitor_stdout),
            leitor_stderr: Some(leitor_stderr),
        };
        let (health, login) = processo.esperar_enderecos();
        processo.health = health;
        processo.login = login;
        processo
    }

    fn stderr(&self) -> String {
        self.stderr
            .lock()
            .map(|texto| texto.clone())
            .unwrap_or_default()
    }

    fn esperar_enderecos(&self) -> (String, String) {
        let prazo = Instant::now() + Duration::from_secs(20);
        let mut health = None;
        let mut login = None;
        loop {
            let restante = prazo
                .checked_duration_since(Instant::now())
                .unwrap_or_else(|| panic!("processo não anunciou endereços em 20 s"));
            match self.linhas.recv_timeout(restante) {
                Ok(linha) if linha.contains("event=start") => {
                    health = Some(campo_da_linha(&linha, "bind="));
                }
                Ok(linha) if linha.contains("result=listening") => {
                    login = Some(campo_da_linha(&linha, "bind="));
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => panic!(
                    "processo não anunciou endereços em 20 s; stderr: {}",
                    self.stderr()
                ),
                Err(RecvTimeoutError::Disconnected) => panic!(
                    "processo encerrou antes dos endereços; stderr: {}",
                    self.stderr()
                ),
            }
            if let (Some(health), Some(login)) = (&health, &login) {
                return (health.clone(), login.clone());
            }
        }
    }

    pub(super) fn esperar_linha(&self, alvo: &str) -> String {
        let prazo = Instant::now() + Duration::from_secs(20);
        loop {
            let restante = prazo
                .checked_duration_since(Instant::now())
                .unwrap_or_else(|| panic!("processo não emitiu '{alvo}' em 20 s"));
            match self.linhas.recv_timeout(restante) {
                Ok(linha) if linha.contains(alvo) => return linha,
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => panic!(
                    "processo não emitiu '{alvo}' em 20 s; stderr: {}",
                    self.stderr()
                ),
                Err(RecvTimeoutError::Disconnected) => panic!(
                    "processo encerrou antes de '{alvo}'; stderr: {}",
                    self.stderr()
                ),
            }
        }
    }

    /// Espera o log `result=aceito` da conexão; ele sai quando `atender` retorna, depois do release.
    pub(super) fn esperar_aceite(&self, login: &str) -> String {
        self.esperar_linha(&format!("result=aceito account={login}"))
    }
}

impl Drop for Processo {
    fn drop(&mut self) {
        let _ = self.filho.kill();
        let _ = self.filho.wait();
        if let Some(leitor) = self.leitor_stdout.take() {
            let _ = leitor.join();
        }
        if let Some(leitor) = self.leitor_stderr.take() {
            let _ = leitor.join();
        }
    }
}

fn http_get(endereco: &str, rota: &str) -> String {
    let prazo = Instant::now() + Duration::from_secs(20);
    loop {
        if let Ok(mut conexao) = TcpStream::connect(endereco) {
            conexao
                .set_read_timeout(Some(Duration::from_secs(10)))
                .expect("timeout HTTP");
            conexao
                .write_all(
                    format!("GET {rota} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                        .as_bytes(),
                )
                .expect("envia HTTP");
            let mut resposta = String::new();
            conexao.read_to_string(&mut resposta).expect("lê HTTP");
            return resposta;
        }
        assert!(
            Instant::now() < prazo,
            "HTTP não abriu em {endereco} em 20 s"
        );
        std::thread::yield_now();
    }
}

pub(super) type LinhaSessaoCanal = (i64, i16, bool, Option<String>, Option<i64>);

pub(super) async fn sessoes_da_conta(pool: &PgPool, account_id: i64) -> Vec<LinhaSessaoCanal> {
    sqlx::query_as(
        "SELECT id, channel, released_at IS NOT NULL, released_reason, character_id
           FROM game.session WHERE account_id = $1 ORDER BY id",
    )
    .bind(account_id)
    .fetch_all(pool)
    .await
    .expect("sessões da conta")
}

pub(super) async fn sessoes_vivas(pool: &PgPool, account_id: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM game.session WHERE account_id = $1 AND released_at IS NULL",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .expect("contagem de sessões vivas")
}

/// Consome os `CreateMob` dos NPCs revelados na entrada em cena.
fn drenar_npcs_da_vista(
    runtime: &tokio::runtime::Runtime,
    setup: &PgPool,
    stream: &mut TcpStream,
    posicao: (i16, i16),
) {
    let total: i64 = runtime.block_on(async {
        sqlx::query_scalar(
            "SELECT count(*) FROM content.npc_definition
              WHERE enabled AND map_id = 0
                AND abs(pos_x::int - $1::int) <= 16 AND abs(pos_y::int - $2::int) <= 16",
        )
        .bind(posicao.0)
        .bind(posicao.1)
        .fetch_one(setup)
        .await
        .expect("NPCs na vista da seleção")
    });
    for _ in 0..total {
        let mob = ler_resposta(stream);
        assert_eq!(
            mob.opcode,
            CreateMob::OPCODE.wire(),
            "CreateMob de NPC na seleção"
        );
        assert_eq!(mob.pacote.len(), CreateMob::WIRE_LEN);
    }
}

fn conferir_sessao(
    runtime: &tokio::runtime::Runtime,
    setup: &PgPool,
    cenario: &Cenario,
    momento: &str,
    esperado: (bool, Option<&str>, Option<i64>),
) -> i64 {
    let (id, _, _, _, _, released, motivo, personagem) =
        runtime.block_on(sessao_por_conta(setup, cenario.account_id));
    assert_eq!(released, esperado.0, "release em {momento}");
    assert_eq!(motivo.as_deref(), esperado.1, "motivo em {momento}");
    assert_eq!(personagem, esperado.2, "personagem em {momento}");
    id
}

fn conferir_conta_e_personagem(
    runtime: &tokio::runtime::Runtime,
    setup: &PgPool,
    cenario: &Cenario,
) {
    let (login, personagem) = runtime.block_on(async {
        let login: String = sqlx::query_scalar(
            "SELECT login FROM game.account WHERE id = $1 AND status = 'active'",
        )
        .bind(cenario.account_id)
        .fetch_one(setup)
        .await
        .expect("conta ativa");
        let personagem: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM game.character
              WHERE id = $1 AND account_id = $2 AND deleted_at IS NULL",
        )
        .bind(cenario.character_id)
        .bind(cenario.account_id)
        .fetch_optional(setup)
        .await
        .expect("personagem da conta");
        (login, personagem)
    });
    assert_eq!(login, cenario.login);
    assert_eq!(personagem, Some(cenario.character_id));
}

pub(super) async fn semear_estado_personagem(pool: &PgPool, character_id: i64) {
    sqlx::query(
        "UPDATE game.character
            SET level = 42, exp = 123456, coin = 7890, magic = 321,
                learned_skill_mask = 123456, score_bonus = 11, special_bonus = 22,
                skill_bonus = 42, critical = 7, save_mana = 9,
                recall_x = 11, recall_y = 22, pos_x = 321, pos_y = 654, version = 0
          WHERE id = $1",
    )
    .bind(character_id)
    .execute(pool)
    .await
    .expect("estado base do personagem");
    sqlx::query(
        "INSERT INTO game.character_status
            (character_id, hp, mp, hp_max, mp_max, pvp_points, regen_hp, regen_mp,
             resist_fire, resist_ice, resist_thunder, resist_magic)
         VALUES ($1, 150, 80, 200, 100, 5, 2, 3, 4, 5, 6, 7)
         ON CONFLICT (character_id) DO UPDATE
            SET hp = EXCLUDED.hp, mp = EXCLUDED.mp, hp_max = EXCLUDED.hp_max,
                mp_max = EXCLUDED.mp_max, pvp_points = EXCLUDED.pvp_points,
                regen_hp = EXCLUDED.regen_hp, regen_mp = EXCLUDED.regen_mp,
                resist_fire = EXCLUDED.resist_fire, resist_ice = EXCLUDED.resist_ice,
                resist_thunder = EXCLUDED.resist_thunder, resist_magic = EXCLUDED.resist_magic",
    )
    .bind(character_id)
    .execute(pool)
    .await
    .expect("status do personagem");
    sqlx::query(
        "INSERT INTO game.character_scores
            (character_id, base_ac, base_damage, base_attack_run, base_direction,
             base_chaos_rate, base_str, base_int, base_dex, base_con,
             current_ac, current_damage, current_attack_run, current_direction,
             current_chaos_rate, current_str, current_int, current_dex, current_con)
         VALUES ($1, 10, 20, 4, 2, 3, 4, 5, 6, 7, 11, 21, 4, 2, 3, 4, 5, 6, 7)
         ON CONFLICT (character_id) DO UPDATE
            SET base_ac = EXCLUDED.base_ac, base_damage = EXCLUDED.base_damage,
                base_attack_run = EXCLUDED.base_attack_run,
                base_direction = EXCLUDED.base_direction,
                base_chaos_rate = EXCLUDED.base_chaos_rate,
                base_str = EXCLUDED.base_str, base_int = EXCLUDED.base_int,
                base_dex = EXCLUDED.base_dex, base_con = EXCLUDED.base_con,
                current_ac = EXCLUDED.current_ac, current_damage = EXCLUDED.current_damage,
                current_attack_run = EXCLUDED.current_attack_run,
                current_direction = EXCLUDED.current_direction,
                current_chaos_rate = EXCLUDED.current_chaos_rate,
                current_str = EXCLUDED.current_str, current_int = EXCLUDED.current_int,
                current_dex = EXCLUDED.current_dex, current_con = EXCLUDED.current_con",
    )
    .bind(character_id)
    .execute(pool)
    .await
    .expect("atributos do personagem");
    sqlx::query(
        "INSERT INTO game.character_item
            (character_id, slot, item_index, qty, flags, refine, ancient, gem_effect, gem_value)
         VALUES ($1, 0, 1001, 3, 0, 2, false, 0, 0),
                ($1, 16, 2002, 5, 0, 0, false, 0, 0)
         ON CONFLICT (character_id, slot) DO UPDATE
            SET item_index = EXCLUDED.item_index, qty = EXCLUDED.qty,
                flags = EXCLUDED.flags, refine = EXCLUDED.refine,
                ancient = EXCLUDED.ancient, gem_effect = EXCLUDED.gem_effect,
                gem_value = EXCLUDED.gem_value",
    )
    .bind(character_id)
    .execute(pool)
    .await
    .expect("inventário do personagem");
    sqlx::query(
        "INSERT INTO game.character_skill (character_id, skill_index, mastery)
         VALUES ($1, 5, 10)
         ON CONFLICT (character_id, skill_index) DO UPDATE SET mastery = EXCLUDED.mastery",
    )
    .bind(character_id)
    .execute(pool)
    .await
    .expect("habilidade do personagem");
}

pub(super) async fn estado_personagem_json(pool: &PgPool, character_id: i64) -> String {
    sqlx::query_scalar(
        "SELECT jsonb_build_object(
            'character', (SELECT to_jsonb(c) FROM (
                SELECT level, exp, coin, magic, learned_skill_mask, score_bonus,
                       special_bonus, skill_bonus, critical, save_mana,
                       recall_x, recall_y, pos_x, pos_y
                  FROM game.character WHERE id = $1) c),
            'status', (SELECT to_jsonb(s) FROM (
                SELECT hp, mp, hp_max, mp_max, pvp_points, regen_hp, regen_mp,
                       resist_fire, resist_ice, resist_thunder, resist_magic
                  FROM game.character_status WHERE character_id = $1) s),
            'scores', (SELECT to_jsonb(sc) FROM (
                SELECT * FROM game.character_scores WHERE character_id = $1) sc),
            'items', (SELECT jsonb_agg(to_jsonb(i) ORDER BY slot) FROM (
                SELECT slot, item_index, qty, flags, refine, ancient, gem_effect, gem_value
                  FROM game.character_item WHERE character_id = $1) i),
            'skills', (SELECT jsonb_agg(to_jsonb(k) ORDER BY skill_index) FROM (
                SELECT skill_index, mastery FROM game.character_skill
                 WHERE character_id = $1) k)
         )::text",
    )
    .bind(character_id)
    .fetch_one(pool)
    .await
    .expect("estado persistido do personagem")
}

pub(super) fn conferir_estado_no_fio(cnf: &CNFCharacterLogin, mob: &CreateMob, login: &str) {
    assert_eq!(cnf.slot, 0);
    assert_eq!(&cnf.mob.mob_name[..login.len()], login.as_bytes());
    assert_eq!(cnf.mob.mob_name[12], 75);
    assert_eq!((cnf.pos_x, cnf.pos_y), (321, 654));
    assert_eq!(cnf.mob.coin, 7890);
    assert_eq!(cnf.mob.exp, 123456);
    assert_eq!(cnf.mob.learned_skill, 123456);
    assert_eq!(cnf.mob.magic, 321);
    assert_eq!(cnf.mob.score_bonus, 11);
    assert_eq!(cnf.mob.special_bonus, 22);
    assert_eq!(cnf.mob.skill_bonus, 42);
    assert_eq!(cnf.mob.critical, 7);
    assert_eq!(cnf.mob.save_mana, 9);
    assert_eq!(cnf.mob.regen_hp, 2);
    assert_eq!(cnf.mob.regen_mp, 3);
    assert_eq!(cnf.mob.resist, [4, 5, 6, 7]);
    assert_eq!(cnf.mob.base_score.level, 41);
    assert_eq!(cnf.mob.base_score.ac, 10);
    assert_eq!(cnf.mob.base_score.damage, 20);
    assert_eq!(cnf.mob.base_score.strength, 4);
    assert_eq!(cnf.mob.base_score.intelligence, 5);
    assert_eq!(cnf.mob.base_score.dexterity, 6);
    assert_eq!(cnf.mob.base_score.constitution, 7);
    // A seleção recalcula `BASE_GetCurrentScore` sem gravar no banco: classe 0,
    // nível 42, base_con 7 e nenhum efeito de equipamento dão AC 10, dano 20,
    // MaxHp 416 e MaxMp 178; o persistido (`11`/`200`/`100`) fica intacto.
    assert_eq!(cnf.mob.current_score.ac, 10);
    assert_eq!(cnf.mob.current_score.damage, 20);
    assert_eq!(cnf.mob.current_score.max_hp, 416);
    assert_eq!(cnf.mob.current_score.max_mp, 178);
    assert_eq!(cnf.mob.current_score.strength, 4);
    assert_eq!(cnf.mob.equip[0].index, 1001);
    assert_eq!(cnf.mob.equip[0].effect[0], [61, 3]);
    assert_eq!(cnf.mob.equip[0].effect[1], [43, 2]);
    assert_eq!(cnf.mob.carry[0].index, 2002);
    assert_eq!(mob.mob_id, cnf.client_id);
    assert_eq!(&mob.mob_name[..login.len()], login.as_bytes());
    assert_eq!(mob.mob_name[12], 75);
    assert_eq!((mob.pos_x, mob.pos_y), (321, 654));
    assert_eq!(mob.level, 41);
    assert_eq!(mob.ac, 10);
    assert_eq!(mob.damage, 20);
    assert_eq!(mob.hp, 150);
    assert_eq!(mob.mp, 80);
    assert_eq!(mob.max_hp, 416);
    assert_eq!(mob.max_mp, 178);
    assert_eq!(mob.strength, 4);
    assert_eq!(mob.intelligence, 5);
    assert_eq!(mob.dexterity, 6);
    assert_eq!(mob.constitution, 7);
    assert_eq!(mob.equip[0], 1001);
}

#[test]
fn processo_real_persiste_sessao_e_libera_com_disconnect() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: sessao_processo_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let processo = Processo::subir(&contas, &url_wyd_game(&base));
    let ready = http_get(&processo.health, "/ready");
    assert!(ready.starts_with("HTTP/1.1 200 OK"), "{ready}");
    assert!(ready.ends_with("{\"pronto\":true}"), "{ready}");

    let (aceito, stream) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(
        aceito.opcode,
        CNFAccountLogin::OPCODE.wire(),
        "login real deve emitir CNFAccountLogin"
    );
    assert_eq!(aceito.pacote.len(), CNFAccountLogin::WIRE_LEN);

    let (id, account_id, group_id, channel, client_version, released, motivo, character_id) =
        runtime.block_on(sessao_por_conta(&setup, cenario.account_id));
    assert_eq!(account_id, cenario.account_id);
    assert_eq!(
        (group_id, channel, client_version),
        (1, 1, i32::from(PROTOCOL_VERSION))
    );
    assert!(!released, "sessão recém-aberta está viva");
    assert!(motivo.is_none());
    assert!(
        character_id.is_none(),
        "passo 0 não escolhe personagem no fio"
    );
    conferir_conta_e_personagem(&runtime, &setup, &cenario);

    drop(stream);
    processo.esperar_aceite(&cenario.login);
    let (id_final, _, _, _, _, released, motivo, _) =
        runtime.block_on(sessao_por_conta(&setup, cenario.account_id));
    assert_eq!(id_final, id);
    assert!(released, "release grava released_at");
    assert_eq!(motivo.as_deref(), Some("disconnect"));
    drop(processo);
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn processo_real_recupera_sessao_checkpoint_e_posicao_no_relogin() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: sessao_processo_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character
                SET pos_x = 321, pos_y = 654, recall_x = 11, recall_y = 22, version = 4
              WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(&setup)
        .await
        .expect("posição persistida inicial do personagem");
    });
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let processo = Processo::subir(&contas, &url_wyd_game(&base));
    let ready = http_get(&processo.health, "/ready");
    assert!(ready.starts_with("HTTP/1.1 200 OK"), "{ready}");
    assert!(ready.ends_with("{\"pronto\":true}"), "{ready}");

    let (aceito, mut stream) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    let id1 = conferir_sessao(&runtime, &setup, &cenario, "login", (false, None, None));
    let (cnf_cena, create) = selecionar_personagem(&mut stream, 0);
    assert_eq!(
        (cnf_cena.pos_x, cnf_cena.pos_y),
        (321, 654),
        "CNFCharacterLogin usa a posição persistida no banco"
    );
    assert_eq!(cnf_cena.slot, 0);
    assert_eq!((create.pos_x, create.pos_y), (321, 654));
    let id_sel = conferir_sessao(
        &runtime,
        &setup,
        &cenario,
        "seleção",
        (false, None, Some(cenario.character_id)),
    );
    assert_eq!(id_sel, id1, "seleção mantém a sessão");

    drop(stream);
    processo.esperar_aceite(&cenario.login);
    let id_release = conferir_sessao(
        &runtime,
        &setup,
        &cenario,
        "release",
        (true, Some("disconnect"), Some(cenario.character_id)),
    );
    assert_eq!(id_release, id1, "release mantém a sessão");
    assert_eq!(
        posicao_personagem(&runtime, &setup, cenario.character_id),
        (Some(321), Some(654), 5),
        "release grava checkpoint de posição e incrementa a versão"
    );

    let (aceito2, mut stream2) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(aceito2.opcode, CNFAccountLogin::OPCODE.wire());
    let id2 = conferir_sessao(&runtime, &setup, &cenario, "relogin", (false, None, None));
    assert_ne!(id2, id1, "relogin abre nova sessão");
    let sessoes = runtime.block_on(sessoes_da_conta(&setup, cenario.account_id));
    assert_eq!(
        sessoes.len(),
        2,
        "histórico conserva a sessão liberada e a nova"
    );
    assert_eq!(sessoes[0].0, id1);
    assert!(sessoes[0].2, "sessão anterior fica liberada");
    assert_eq!(sessoes[1].0, id2);
    assert!(!sessoes[1].2, "sessão do relogin fica viva");
    let (cnf2, create2) = selecionar_personagem(&mut stream2, 0);
    assert_eq!(
        (cnf2.pos_x, cnf2.pos_y),
        (321, 654),
        "relogin recupera a posição persistida pelo checkpoint"
    );
    assert_eq!((create2.pos_x, create2.pos_y), (321, 654));
    let id_sel2 = conferir_sessao(
        &runtime,
        &setup,
        &cenario,
        "seleção no relogin",
        (false, None, Some(cenario.character_id)),
    );
    assert_eq!(id_sel2, id2, "seleção no relogin mantém a sessão");

    drop(stream2);
    processo.esperar_aceite(&cenario.login);
    conferir_sessao(
        &runtime,
        &setup,
        &cenario,
        "release final",
        (true, Some("disconnect"), Some(cenario.character_id)),
    );
    assert_eq!(
        posicao_personagem(&runtime, &setup, cenario.character_id),
        (Some(321), Some(654), 6),
        "segundo release grava checkpoint e evolui a versão"
    );
    drop(processo);
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn processo_real_action_para_noatum_nao_persiste_noatum_como_ultima_cidade() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: sessao_processo_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character
                SET pos_x = 1097, pos_y = 1730, recall_x = 11, recall_y = 22,
                    last_city = NULL, version = 4
              WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(&setup)
        .await
        .expect("posição inicial fora da cidade 4");
    });
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let processo = Processo::subir(&contas, &url_wyd_game(&base));
    let ready = http_get(&processo.health, "/ready");
    assert!(ready.starts_with("HTTP/1.1 200 OK"), "{ready}");
    assert!(ready.ends_with("{\"pronto\":true}"), "{ready}");

    let (aceito, mut stream) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    let id1 = conferir_sessao(&runtime, &setup, &cenario, "login", (false, None, None));
    let (cnf_cena, create) = selecionar_personagem(&mut stream, 0);
    assert_eq!(
        (cnf_cena.pos_x, cnf_cena.pos_y),
        (1097, 1730),
        "sem última cidade, o login usa a posição salva fora da cidade"
    );
    assert_eq!((create.pos_x, create.pos_y), (1097, 1730));
    drenar_npcs_da_vista(&runtime, &setup, &mut stream, (1097, 1730));
    let id_sel = conferir_sessao(
        &runtime,
        &setup,
        &cenario,
        "seleção",
        (false, None, Some(cenario.character_id)),
    );
    assert_eq!(id_sel, id1, "seleção mantém a sessão");

    stream
        .write_all(&frame_action(
            cnf_cena.pos_x,
            cnf_cena.pos_y,
            1020,
            1730,
            77,
        ))
        .expect("Action para a cidade 4");
    let passo = ler_resposta(&mut stream);
    assert_eq!(
        passo.opcode,
        Action::OPCODE.wire(),
        "passo deve responder Action"
    );
    assert_eq!(passo.pacote.len(), Action::WIRE_LEN);
    let passo = Action::decode_checked(&passo.pacote).expect("Action de resposta");
    assert_eq!(
        (passo.pos_x, passo.pos_y),
        (1093, 1730),
        "Action em direção à cidade 4"
    );
    assert_eq!((passo.target_x, passo.target_y), (1093, 1730));
    assert_eq!(
        passo.speed, 4,
        "passo limitado ao attack_run 4 do personagem"
    );

    drop(stream);
    processo.esperar_aceite(&cenario.login);
    conferir_sessao(
        &runtime,
        &setup,
        &cenario,
        "release",
        (true, Some("disconnect"), Some(cenario.character_id)),
    );
    let apos_release: (Option<i16>, Option<i16>, Option<i16>, i64) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y, last_city, version FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("posição e última cidade após o release")
    });
    assert_eq!(
        apos_release,
        (Some(1093), Some(1730), None, 5),
        "release persiste a posição do Action sem gravar Noatum como última cidade"
    );

    let (aceito2, mut stream2) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(aceito2.opcode, CNFAccountLogin::OPCODE.wire());
    let id2 = conferir_sessao(&runtime, &setup, &cenario, "relogin", (false, None, None));
    assert_ne!(id2, id1, "relogin abre nova sessão");
    let (cnf2, create2) = selecionar_personagem(&mut stream2, 0);
    assert_eq!(
        (cnf2.pos_x, cnf2.pos_y),
        (1093, 1730),
        "relogin sem cidade de nascimento usa a posição salva, não o spawn de Noatum"
    );
    assert_eq!((create2.pos_x, create2.pos_y), (1093, 1730));
    drenar_npcs_da_vista(&runtime, &setup, &mut stream2, (1093, 1730));
    conferir_sessao(
        &runtime,
        &setup,
        &cenario,
        "seleção no relogin",
        (false, None, Some(cenario.character_id)),
    );

    drop(stream2);
    processo.esperar_aceite(&cenario.login);
    conferir_sessao(
        &runtime,
        &setup,
        &cenario,
        "release final",
        (true, Some("disconnect"), Some(cenario.character_id)),
    );
    let apos_relogin: (Option<i16>, Option<i16>, Option<i16>, i64) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y, last_city, version FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("posição e última cidade após o relogin")
    });
    assert_eq!(
        apos_relogin,
        (Some(1093), Some(1730), None, 6),
        "release do relogin mantém a posição salva e last_city nulo"
    );
    drop(processo);
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn processo_real_recupera_ultima_cidade_persistida_no_relogin() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: sessao_processo_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    runtime.block_on(async {
        sqlx::query(
            "UPDATE game.character
                SET pos_x = 2104, pos_y = 2080, recall_x = 11, recall_y = 22,
                    last_city = 3, version = 4
              WHERE id = $1",
        )
        .bind(cenario.character_id)
        .execute(&setup)
        .await
        .expect("posição e última cidade iniciais do personagem");
    });
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let processo = Processo::subir(&contas, &url_wyd_game(&base));
    let ready = http_get(&processo.health, "/ready");
    assert!(ready.starts_with("HTTP/1.1 200 OK"), "{ready}");
    assert!(ready.ends_with("{\"pronto\":true}"), "{ready}");

    let (aceito, mut stream) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    let id1 = conferir_sessao(&runtime, &setup, &cenario, "login", (false, None, None));
    let (cnf_cena, create) = selecionar_personagem(&mut stream, 0);
    assert_eq!(
        (cnf_cena.pos_x, cnf_cena.pos_y),
        (3652, 3122),
        "CNFCharacterLogin usa o spawn da última cidade de nascimento (Nippleheim)"
    );
    assert_eq!((create.pos_x, create.pos_y), (3652, 3122));
    drenar_npcs_da_vista(&runtime, &setup, &mut stream, (3652, 3122));
    let id_sel = conferir_sessao(
        &runtime,
        &setup,
        &cenario,
        "seleção",
        (false, None, Some(cenario.character_id)),
    );
    assert_eq!(id_sel, id1, "seleção mantém a sessão");

    drop(stream);
    processo.esperar_aceite(&cenario.login);
    conferir_sessao(
        &runtime,
        &setup,
        &cenario,
        "release",
        (true, Some("disconnect"), Some(cenario.character_id)),
    );
    let apos_release: (Option<i16>, Option<i16>, Option<i16>, i64) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y, last_city, version FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("posição e última cidade após o release")
    });
    assert_eq!(
        apos_release,
        (Some(3652), Some(3122), Some(3), 5),
        "release preserva a última cidade e grava a posição do spawn"
    );

    let (aceito2, mut stream2) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(aceito2.opcode, CNFAccountLogin::OPCODE.wire());
    let id2 = conferir_sessao(&runtime, &setup, &cenario, "relogin", (false, None, None));
    assert_ne!(id2, id1, "relogin abre nova sessão");
    let (cnf2, create2) = selecionar_personagem(&mut stream2, 0);
    assert_eq!(
        (cnf2.pos_x, cnf2.pos_y),
        (3652, 3122),
        "relogin reaplica o spawn da última cidade persistida"
    );
    assert_eq!((create2.pos_x, create2.pos_y), (3652, 3122));
    drenar_npcs_da_vista(&runtime, &setup, &mut stream2, (3652, 3122));
    conferir_sessao(
        &runtime,
        &setup,
        &cenario,
        "seleção no relogin",
        (false, None, Some(cenario.character_id)),
    );

    drop(stream2);
    processo.esperar_aceite(&cenario.login);
    conferir_sessao(
        &runtime,
        &setup,
        &cenario,
        "release final",
        (true, Some("disconnect"), Some(cenario.character_id)),
    );
    let apos_relogin: (Option<i16>, Option<i16>, Option<i16>, i64) = runtime.block_on(async {
        sqlx::query_as("SELECT pos_x, pos_y, last_city, version FROM game.character WHERE id = $1")
            .bind(cenario.character_id)
            .fetch_one(&setup)
            .await
            .expect("posição e última cidade após o relogin")
    });
    assert_eq!(
        apos_relogin,
        (Some(3652), Some(3122), Some(3), 6),
        "relogin mantém a última cidade e evolui a versão no release"
    );
    drop(processo);
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn processo_real_com_gravacao_recusada_nao_publica_cnf() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: sessao_processo_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let processo = Processo::subir(&contas, &url_wyd_game(&base));

    let (aceito, stream) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    let resposta = enviar_login_e_ler_ate_fechar(&processo.login, &cenario.login, SENHA);
    assert!(
        resposta.is_empty(),
        "gravação recusada não pode publicar CNF ({} byte(s))",
        resposta.len()
    );
    let linha = processo.esperar_linha("result=encerrada motivo=persistência de sessão");
    assert!(linha.contains("persistência de sessão"), "{linha}");
    assert_eq!(
        runtime.block_on(sessoes_vivas(&setup, cenario.account_id)),
        1
    );

    drop(stream);
    processo.esperar_aceite(&cenario.login);
    let (_, _, _, _, _, released, motivo, _) =
        runtime.block_on(sessao_por_conta(&setup, cenario.account_id));
    assert!(released);
    assert_eq!(motivo.as_deref(), Some("disconnect"));
    drop(processo);
    runtime.block_on(limpar(&setup, &cenario));
}

#[test]
fn processo_real_troca_de_canal_reloga_no_canal_2_com_mesmo_personagem() {
    let _guard = CANAL_DOIS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: troca de canal não executada");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&setup));
    runtime.block_on(semear_estado_personagem(&setup, cenario.character_id));
    let estado_inicial = runtime.block_on(estado_personagem_json(&setup, cenario.character_id));
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let dsn = url_wyd_game(&base);
    let chave = "chave-e2e-da-troca";
    let features = "login,metrics,-game,-control,-delivery";
    let processo1 = Processo::subir_com(&contas, &dsn, 1, Some(chave), features);
    let processo2 = Processo::subir_com(&contas, &dsn, 2, Some(chave), features);

    let (aceito, mut stream1) = trocar_e_manter(&processo1.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    processo1.esperar_linha("result=canal papel=normal source=banco");
    let (cnf1, mob1) = selecionar_personagem(&mut stream1, 0);
    conferir_estado_no_fio(&cnf1, &mob1, &cenario.login);
    processo1.esperar_linha("result=em_cena");

    stream1
        .write_all(&frame_whisper("srv", "2"))
        .expect("comando /srv");
    let resposta = ler_resposta(&mut stream1);
    assert_eq!(resposta.opcode, DBCNFServerChange::OPCODE.wire());
    let change = DBCNFServerChange::decode_checked(&resposta.pacote).expect("ServerChange");
    assert_eq!(change.account_name_bytes(), cenario.login.as_bytes());
    let token_ida = String::from_utf8(change.enc_bytes().to_vec()).expect("token utf8");
    assert!(token_ida.starts_with("*2 2 0 "));
    let mut sonda = [0u8; 1];
    assert_eq!(stream1.read(&mut sonda).expect("fim da origem"), 0);
    processo1.esperar_aceite(&cenario.login);

    let sessoes = runtime.block_on(sessoes_da_conta(&setup, cenario.account_id));
    assert_eq!(sessoes.len(), 1);
    assert_eq!(sessoes[0].1, 1);
    assert!(sessoes[0].2);
    assert_eq!(sessoes[0].3.as_deref(), Some("disconnect"));
    assert_eq!(sessoes[0].4, Some(cenario.character_id));
    assert_eq!(
        posicao_personagem(&runtime, &setup, cenario.character_id),
        (Some(321), Some(654), 1),
        "release da origem grava a posição salva"
    );
    assert_eq!(
        runtime.block_on(estado_personagem_json(&setup, cenario.character_id)),
        estado_inicial,
        "1→2 preserva atributos, inventário e progressão"
    );

    let (aceito2, mut stream2) = trocar_frame_e_manter(
        &processo2.login,
        frame_login_token(&cenario.login, &token_ida),
    );
    assert_eq!(aceito2.opcode, CNFAccountLogin::OPCODE.wire());
    processo2.esperar_linha("result=canal papel=verde source=banco");
    let (cnf2, mob2) = ler_entrada_em_cena(&mut stream2);
    conferir_estado_no_fio(&cnf2, &mob2, &cenario.login);
    processo2.esperar_linha("result=em_cena");

    let sessoes = runtime.block_on(sessoes_da_conta(&setup, cenario.account_id));
    assert_eq!(sessoes.len(), 2);
    assert_eq!(sessoes[1].1, 2);
    assert!(!sessoes[1].2);
    assert_eq!(sessoes[1].4, Some(cenario.character_id));
    assert_eq!(
        runtime.block_on(sessoes_vivas(&setup, cenario.account_id)),
        1,
        "só a sessão do canal 2 está viva"
    );
    assert_eq!(
        posicao_personagem(&runtime, &setup, cenario.character_id),
        (Some(321), Some(654), 1),
        "troca mantém a posição salva do personagem"
    );

    stream2
        .write_all(&frame_whisper("srv", "1"))
        .expect("comando /srv de volta");
    let resposta = ler_resposta(&mut stream2);
    assert_eq!(resposta.opcode, DBCNFServerChange::OPCODE.wire());
    let change = DBCNFServerChange::decode_checked(&resposta.pacote).expect("ServerChange volta");
    assert_eq!(change.account_name_bytes(), cenario.login.as_bytes());
    let token_volta = String::from_utf8(change.enc_bytes().to_vec()).expect("token volta utf8");
    assert!(token_volta.starts_with("*1 1 0 "));
    assert_eq!(stream2.read(&mut sonda).expect("fim do destino"), 0);
    processo2.esperar_aceite(&cenario.login);

    let sessoes = runtime.block_on(sessoes_da_conta(&setup, cenario.account_id));
    assert_eq!(sessoes.len(), 2);
    assert_eq!(sessoes[1].1, 2);
    assert!(sessoes[1].2);
    assert_eq!(sessoes[1].3.as_deref(), Some("disconnect"));
    assert_eq!(sessoes[1].4, Some(cenario.character_id));
    assert_eq!(
        runtime.block_on(sessoes_vivas(&setup, cenario.account_id)),
        0,
        "2→1 não deixa sessão órfã no canal 2"
    );
    assert_eq!(
        posicao_personagem(&runtime, &setup, cenario.character_id),
        (Some(321), Some(654), 2),
        "release do canal 2 grava checkpoint e evolui a versão"
    );

    let (aceito3, mut stream1b) = trocar_frame_e_manter(
        &processo1.login,
        frame_login_token(&cenario.login, &token_volta),
    );
    assert_eq!(aceito3.opcode, CNFAccountLogin::OPCODE.wire());
    processo1.esperar_linha("result=canal papel=normal source=banco");
    let (cnf3, mob3) = ler_entrada_em_cena(&mut stream1b);
    conferir_estado_no_fio(&cnf3, &mob3, &cenario.login);
    processo1.esperar_linha("result=em_cena");

    let sessoes = runtime.block_on(sessoes_da_conta(&setup, cenario.account_id));
    assert_eq!(sessoes.len(), 3);
    assert_eq!(sessoes[2].1, 1);
    assert!(!sessoes[2].2);
    assert_eq!(sessoes[2].4, Some(cenario.character_id));
    assert_eq!(
        runtime.block_on(sessoes_vivas(&setup, cenario.account_id)),
        1,
        "só a sessão do canal 1 está viva"
    );
    let personagens: i64 = runtime.block_on(async {
        sqlx::query_scalar(
            "SELECT count(*) FROM game.character WHERE account_id = $1 AND deleted_at IS NULL",
        )
        .bind(cenario.account_id)
        .fetch_one(&setup)
        .await
        .expect("personagens da conta")
    });
    assert_eq!(personagens, 1, "troca não duplica o personagem");
    assert_eq!(
        runtime.block_on(estado_personagem_json(&setup, cenario.character_id)),
        estado_inicial,
        "2→1 preserva atributos, inventário e progressão"
    );

    drop(stream1b);
    processo1.esperar_aceite(&cenario.login);
    let (_, _, _, _, _, released, motivo, personagem) =
        runtime.block_on(sessao_por_conta(&setup, cenario.account_id));
    assert!(released);
    assert_eq!(motivo.as_deref(), Some("disconnect"));
    assert_eq!(personagem, Some(cenario.character_id));
    assert_eq!(
        posicao_personagem(&runtime, &setup, cenario.character_id),
        (Some(321), Some(654), 3),
        "release final grava checkpoint e evolui a versão"
    );
    drop(processo1);
    drop(processo2);
    runtime.block_on(limpar(&setup, &cenario));
}
