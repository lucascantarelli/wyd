#![cfg(feature = "pg")]

//! Respawn (`Restart`) contra PostgreSQL real: o `SaveCharacterHp` do renascimento passa pela
//! transação do `wyd-db` com papel `wyd_game`, grava HP 2 e incrementa `game.character.version`.
//! O caso incerto força uma falha no `COMMIT` com gatilho diferido no PostgreSQL e prova que o
//! handler devolve `CommitUncertain`, fecha a conexão sem quadros e não reenvia a gravação.
//!
//! Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, os testes retornam sem rodar. O comando com
//! PostgreSQL descartável é o que prova o caminho real.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::Duration;

use sqlx::PgPool;
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{
    Attack, CNFCharacterLogin, CreateMob, PKInfo, RemoveMob, Restart, SetHpMp, TargetDamage,
    UpdateEtc, UpdateScore, WirePayload,
};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;

use super::login_comum::{
    abrir_pool, ler_resposta, runtime, selecionar_personagem, trocar_e_manter, url_setup,
    url_wyd_game, SENHA,
};
use super::sessao_pg::{limpar, semear, Cenario};
use super::sessao_processo_pg::{semear_estado_personagem, Processo};

struct Pasta(PathBuf);

impl Drop for Pasta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn preparar_contas(logins: [&str; 2]) -> (Pasta, PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "wyd-restart-pg-{}-{}",
        std::process::id(),
        logins[0]
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp");
    let contas = dir.join("contas.dev");
    let hash = wyd_server::adaptador::saida::arquivo::hash_de_senha(SENHA).expect("hash");
    let texto = format!("{}:{hash}\n{}:{hash}\n", logins[0], logins[1]);
    std::fs::write(&contas, texto).expect("contas");
    (Pasta(dir), contas)
}

struct Combate {
    atacante: Cenario,
    alvo: Cenario,
}

async fn preparar_combate(pool: &PgPool) -> Combate {
    let atacante = semear(pool).await;
    let alvo = semear(pool).await;
    semear_estado_personagem(pool, atacante.character_id).await;
    semear_estado_personagem(pool, alvo.character_id).await;
    // `skill_bonus` das fixtures é o derivado sem skills aprendidas; a skill 5 semeada
    // por `semear_estado_personagem` teria custo no catálogo e causaria sync na seleção.
    sqlx::query("DELETE FROM game.character_skill WHERE character_id IN ($1, $2)")
        .bind(atacante.character_id)
        .bind(alvo.character_id)
        .execute(pool)
        .await
        .expect("sem skills aprendidas no combate");
    for (cenario, x, level, hp, hp_max, mp, damage) in [
        (
            &atacante, 2300_i16, 33_i32, 31_100_i32, 31_100_i32, 10_050_i32, 50_i32,
        ),
        (&alvo, 2302, 34, 10, 31_100, 10_050, 0),
    ] {
        sqlx::query(
            "UPDATE game.character
                SET pos_x = $2, pos_y = 2300, recall_x = $2, recall_y = 2300,
                    last_city = NULL, level = $3, exp = 0, coin = 0, critical = 0,
                    learned_skill_mask = 0, skill_bonus = ($3 - 1) * 3, version = 0
              WHERE id = $1",
        )
        .bind(cenario.character_id)
        .bind(x)
        .bind(level)
        .execute(pool)
        .await
        .expect("personagem de combate");
        sqlx::query(
            "UPDATE game.character_status
                SET hp = $2, mp = $3, hp_max = $4, mp_max = $3
              WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .bind(hp)
        .bind(mp)
        .bind(hp_max)
        .execute(pool)
        .await
        .expect("status de combate");
        sqlx::query(
            "UPDATE game.character_scores
                SET base_ac = 0, current_ac = 0, base_damage = $2, current_damage = $2,
                    base_dex = 0, current_dex = 0
              WHERE character_id = $1",
        )
        .bind(cenario.character_id)
        .bind(damage)
        .execute(pool)
        .await
        .expect("scores de combate");
    }
    Combate { atacante, alvo }
}

fn frame_attack_one(alvo: i32, tick: u32) -> Vec<u8> {
    let ataque = Attack::<1> {
        unk_1: [0; 4],
        current_hp: 0,
        unk_2: [0; 4],
        current_exp: 0,
        unk_0: 0,
        pos_x: 0,
        pos_y: 0,
        target_x: 0,
        target_y: 0,
        attacker_id: 0,
        progress: 0,
        motion: 0,
        skill_parm: 0,
        double_critical: 0,
        flag_local: 0,
        rsv: 0,
        current_mp: 0,
        skill_index: 0,
        req_mp: 0,
        dam: [TargetDamage {
            target_id: alvo,
            damage: 0,
        }],
    };
    let mut frame = vec![0u8; Attack::<1>::WIRE_LEN];
    ataque.encode_into(&mut frame).expect("corpo AttackOne");
    Header {
        size: Attack::<1>::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::AttackOne.wire(),
        id: 1,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho AttackOne");
    encode_in_place(&mut frame, 0).expect("ofuscação AttackOne");
    frame
}

fn frame_restart(tick: u32) -> Vec<u8> {
    let mut frame = vec![0u8; Restart::WIRE_LEN];
    Restart.encode_into(&mut frame).expect("corpo Restart");
    Header {
        size: Restart::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::Restart.wire(),
        id: 329,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho Restart");
    encode_in_place(&mut frame, 0).expect("ofuscação Restart");
    frame
}

fn ler_resposta_esperada(stream: &mut TcpStream, esperado: u16, rotulo: &str) -> Vec<u8> {
    let resposta = ler_resposta(stream);
    assert_eq!(resposta.opcode, esperado, "{rotulo}");
    resposta.pacote
}

fn drenar_create_e_pk(stream: &mut TcpStream, mob_id: u16) {
    let pacote = ler_resposta_esperada(stream, CreateMob::OPCODE.wire(), "CreateMob da cena");
    assert_eq!(pacote.len(), CreateMob::WIRE_LEN);
    let mob = CreateMob::decode_checked(&pacote).expect("CreateMob");
    assert_eq!(mob.mob_id, mob_id, "id do mob na cena");
    let pacote = ler_resposta_esperada(stream, PKInfo::OPCODE.wire(), "PKInfo da cena");
    assert_eq!(
        Header::decode(&pacote).expect("cabeçalho PKInfo").id,
        mob_id
    );
    assert_eq!(
        PKInfo::decode_checked(&pacote).expect("PKInfo").parm,
        PKInfo::NORMAL
    );
}

fn estado_personagem(
    runtime: &tokio::runtime::Runtime,
    setup: &PgPool,
    character_id: i64,
) -> (i32, i64) {
    runtime.block_on(async {
        sqlx::query_as(
            "SELECT s.hp, c.version
               FROM game.character_status s
               JOIN game.character c ON c.id = s.character_id
              WHERE s.character_id = $1",
        )
        .bind(character_id)
        .fetch_one(setup)
        .await
        .expect("hp e versão do personagem")
    })
}

fn selecionar_dois(
    atacante: &mut TcpStream,
    alvo: &mut TcpStream,
) -> (CNFCharacterLogin, CNFCharacterLogin) {
    let (cnf_atacante, _) = selecionar_personagem(atacante, 0);
    let (cnf_alvo, _) = selecionar_personagem(alvo, 0);
    drenar_create_e_pk(atacante, cnf_alvo.client_id);
    drenar_create_e_pk(alvo, cnf_atacante.client_id);
    (cnf_atacante, cnf_alvo)
}

fn atacar_e_morrer(atacante: &mut TcpStream, alvo: &mut TcpStream, alvo_id: u16) -> RemoveMob {
    atacante
        .write_all(&frame_attack_one(i32::from(alvo_id), 501))
        .expect("AttackOne");
    let pacote = ler_resposta_esperada(alvo, RemoveMob::OPCODE.wire(), "ack de morte");
    assert_eq!(pacote.len(), RemoveMob::WIRE_LEN);
    assert_eq!(
        Header::decode(&pacote).expect("cabeçalho RemoveMob").id,
        alvo_id
    );
    let remove = RemoveMob::decode_checked(&pacote).expect("RemoveMob");
    assert_eq!(remove.remove_type, RemoveMob::DEATH);
    remove
}

fn conferir_renascimento(alvo: &mut TcpStream, alvo_id: u16) -> UpdateEtc {
    alvo.write_all(&frame_restart(91)).expect("Restart");

    let pacote = ler_resposta_esperada(alvo, UpdateScore::OPCODE.wire(), "UpdateScore");
    assert_eq!(pacote.len(), UpdateScore::WIRE_LEN);
    let cabecalho = Header::decode(&pacote).expect("cabeçalho UpdateScore");
    assert_eq!(cabecalho.key_word, 0);
    assert_eq!(cabecalho.id, alvo_id, "client_id no UpdateScore");
    let score = UpdateScore::decode_checked(&pacote).expect("UpdateScore");
    assert_eq!(
        (score.hp, score.curr_hp),
        (2, 2),
        "HP restaurado no UpdateScore"
    );

    let pacote = ler_resposta_esperada(alvo, SetHpMp::OPCODE.wire(), "SetHpMp");
    assert_eq!(pacote.len(), SetHpMp::WIRE_LEN);
    let hpmp = SetHpMp::decode_checked(&pacote).expect("SetHpMp");
    assert_eq!(hpmp.hp, 2, "HP restaurado no SetHpMp");

    let pacote = ler_resposta_esperada(alvo, PKInfo::OPCODE.wire(), "PKInfo do renascido");
    assert_eq!(
        Header::decode(&pacote).expect("cabeçalho PKInfo").id,
        alvo_id
    );
    assert_eq!(
        PKInfo::decode_checked(&pacote).expect("PKInfo").parm,
        PKInfo::NORMAL
    );

    let pacote = loop {
        let resposta = ler_resposta(alvo);
        match resposta.opcode {
            opcode if opcode == Opcode::Action.wire() => break resposta.pacote,
            opcode if opcode == CreateMob::OPCODE.wire() => {
                let criado =
                    CreateMob::decode_checked(&resposta.pacote).expect("CreateMob revelado");
                if criado.mob_id < wyd_server::dominio::npc::MAX_USER {
                    let pk = ler_resposta_esperada(alvo, PKInfo::OPCODE.wire(), "PKInfo revelado");
                    assert_eq!(
                        Header::decode(&pk).expect("cabeçalho PKInfo revelado").id,
                        criado.mob_id,
                        "PKInfo revelado acompanha o mob"
                    );
                }
            }
            opcode if opcode == PKInfo::OPCODE.wire() => {}
            outro => panic!("quadro inesperado antes do Action: {outro:#x}"),
        }
    };
    let cabecalho = Header::decode(&pacote).expect("cabeçalho Action");
    assert_eq!(cabecalho.id, alvo_id);
    let action = wyd_protocol::payload::Action::decode_checked(&pacote).expect("Action");
    assert_eq!((action.effect, action.speed), (1, 2));

    let pacote = ler_resposta_esperada(alvo, UpdateEtc::OPCODE.wire(), "UpdateEtc");
    assert_eq!(pacote.len(), UpdateEtc::WIRE_LEN);
    assert_eq!(
        Header::decode(&pacote).expect("cabeçalho UpdateEtc").id,
        alvo_id
    );
    UpdateEtc::decode_checked(&pacote).expect("UpdateEtc")
}

#[test]
fn restart_persiste_hp_2_pelo_save_character_hp_no_postgres_real() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: restart_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let combate = runtime.block_on(preparar_combate(&setup));
    let (pasta, contas) = preparar_contas([&combate.atacante.login, &combate.alvo.login]);
    let processo = Processo::subir_com(
        &contas,
        &url_wyd_game(&base),
        1,
        None,
        "login,game,metrics,-control,-delivery",
    );

    let (_a, mut atacante) = trocar_e_manter(&processo.login, &combate.atacante.login, SENHA);
    let (_b, mut alvo) = trocar_e_manter(&processo.login, &combate.alvo.login, SENHA);
    let (_, cnf_alvo) = selecionar_dois(&mut atacante, &mut alvo);
    atacar_e_morrer(&mut atacante, &mut alvo, cnf_alvo.client_id);
    assert_eq!(
        estado_personagem(&runtime, &setup, combate.alvo.character_id),
        (0, 1),
        "HP 0 persistido pelo SaveCharacterHp do ataque antes do ack"
    );

    conferir_renascimento(&mut alvo, cnf_alvo.client_id);
    assert_eq!(
        estado_personagem(&runtime, &setup, combate.alvo.character_id),
        (2, 2),
        "Restart grava HP 2 via SaveCharacterHp e incrementa a versão"
    );
    drop((atacante, alvo, processo, pasta));
    runtime.block_on(limpar(&setup, &combate.atacante));
    runtime.block_on(limpar(&setup, &combate.alvo));
}

#[test]
fn restart_carrega_cp_do_character_chaos_no_postgres_real_e_aplica_penalidade() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: restart_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let combate = runtime.block_on(preparar_combate(&setup));
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.character_chaos WHERE character_id IN ($1, $2)")
            .bind(combate.atacante.character_id)
            .bind(combate.alvo.character_id)
            .execute(&setup)
            .await
            .expect("limpar chaos das fixtures");
        sqlx::query(
            "UPDATE game.character
                SET pos_x = $2, pos_y = 2300, recall_x = $2, recall_y = 2300,
                    last_city = NULL, level = $3, exp = $4, skill_bonus = 96, version = 0
              WHERE id = $1",
        )
        .bind(combate.atacante.character_id)
        .bind(2300_i16)
        .bind(33_i32)
        .bind(0_i64)
        .execute(&setup)
        .await
        .expect("atacante no campo");
        sqlx::query(
            "UPDATE game.character
                SET pos_x = $2, pos_y = 2300, recall_x = $2, recall_y = 2300,
                    last_city = NULL, level = 36, exp = 200000, skill_bonus = 105, version = 0
              WHERE id = $1",
        )
        .bind(combate.alvo.character_id)
        .bind(2302_i16)
        .execute(&setup)
        .await
        .expect("alvo no campo");
        sqlx::query(
            "INSERT INTO game.character_chaos (character_id, cp, cur_kill, tot_kill)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(combate.alvo.character_id)
        .bind(-55_i16)
        .bind(3_i16)
        .bind(9_i32)
        .execute(&setup)
        .await
        .expect("cp e streaks persistidos do alvo");
        let sem_chaos: i64 =
            sqlx::query_scalar("SELECT count(*) FROM game.character_chaos WHERE character_id = $1")
                .bind(combate.atacante.character_id)
                .fetch_one(&setup)
                .await
                .expect("contagem de chaos do atacante");
        assert_eq!(
            sem_chaos, 0,
            "o atacante fica sem linha para provar o LEFT JOIN"
        );
    });
    let (pasta, contas) = preparar_contas([&combate.atacante.login, &combate.alvo.login]);
    let processo = Processo::subir_com(
        &contas,
        &url_wyd_game(&base),
        1,
        None,
        "login,game,metrics,-control,-delivery",
    );

    let (_a, mut atacante) = trocar_e_manter(&processo.login, &combate.atacante.login, SENHA);
    let (_b, mut alvo) = trocar_e_manter(&processo.login, &combate.alvo.login, SENHA);
    let (cnf_atacante, cnf_alvo) = selecionar_dois(&mut atacante, &mut alvo);
    assert_eq!(
        cnf_atacante.mob.mob_name[12], 75,
        "sem linha em character_chaos o LEFT JOIN devolve cp 0 e PKPoint neutro 75"
    );
    assert_eq!(
        cnf_alvo.mob.mob_name[12], 20,
        "cp -55 do character_chaos vira PKPoint 20 no resumo e no fio"
    );
    assert_eq!(
        cnf_alvo.mob.mob_name[13], 3,
        "CurKill persistido no MobName[13]"
    );
    assert_eq!(
        u16::from_le_bytes([cnf_alvo.mob.mob_name[14], cnf_alvo.mob.mob_name[15]]),
        9,
        "TotKill persistido no MobName[14..15]"
    );

    atacar_e_morrer(&mut atacante, &mut alvo, cnf_alvo.client_id);
    let etc = conferir_renascimento(&mut alvo, cnf_alvo.client_id);
    assert_eq!(
        etc.exp, 199_603,
        "nível 36 no campo com cp -55 (PKPoint 20) perde 397, não os 661 do neutro"
    );
    let (exp, cp, cur, tot): (i64, i16, i16, i32) = runtime.block_on(async {
        sqlx::query_as(
            "SELECT c.exp, ch.cp, ch.cur_kill, ch.tot_kill
               FROM game.character c
               JOIN game.character_chaos ch ON ch.character_id = c.id
              WHERE c.id = $1",
        )
        .bind(combate.alvo.character_id)
        .fetch_one(&setup)
        .await
        .expect("exp, cp e streaks da vítima")
    });
    assert_eq!(
        (exp, cp, cur, tot),
        (199_603, -54, 0, 9),
        "vítima recupera 1 de CP, zera CurKill e mantém TotKill; penalidade usa o cp anterior"
    );
    let (cp, cur, tot): (i16, i16, i32) = runtime.block_on(async {
        sqlx::query_as(
            "SELECT cp, cur_kill, tot_kill FROM game.character_chaos WHERE character_id = $1",
        )
        .bind(combate.atacante.character_id)
        .fetch_one(&setup)
        .await
        .expect("chaos do assassino")
    });
    assert_eq!(
        (cp, cur, tot),
        (-2, 1, 1),
        "assassino sem linha ganha cp -2, CurKill 1 e TotKill 1 no campo"
    );

    drop((atacante, alvo, processo, pasta));
    runtime.block_on(limpar(&setup, &combate.atacante));
    runtime.block_on(limpar(&setup, &combate.alvo));
}

struct FalhaDeCommit<'a> {
    runtime: &'a tokio::runtime::Runtime,
    setup: PgPool,
}

impl Drop for FalhaDeCommit<'_> {
    fn drop(&mut self) {
        self.runtime.block_on(remover_falha_de_commit(&self.setup));
    }
}

fn instalar_falha_de_commit<'a>(
    runtime: &'a tokio::runtime::Runtime,
    setup: &PgPool,
    character_id: i64,
) -> FalhaDeCommit<'a> {
    runtime.block_on(async {
        remover_falha_de_commit(setup).await;
        sqlx::query("CREATE SEQUENCE public.restart_commit_tentativas")
            .execute(setup)
            .await
            .expect("sequência de tentativas");
        sqlx::query(
            "CREATE TABLE public.restart_falha_commit_alvo (character_id BIGINT PRIMARY KEY)",
        )
        .execute(setup)
        .await
        .expect("tabela do alvo do gatilho");
        sqlx::query("INSERT INTO public.restart_falha_commit_alvo (character_id) VALUES ($1)")
            .bind(character_id)
            .execute(setup)
            .await
            .expect("alvo do gatilho");
        sqlx::query(
            "CREATE FUNCTION public.restart_falha_commit() RETURNS trigger
             LANGUAGE plpgsql AS $$
             BEGIN
               IF EXISTS (
                 SELECT 1 FROM public.restart_falha_commit_alvo
                  WHERE character_id = NEW.character_id
               ) THEN
                 PERFORM nextval('public.restart_commit_tentativas');
                 RAISE EXCEPTION 'falha simulada no commit do restart';
               END IF;
               RETURN NEW;
             END $$
             ",
        )
        .execute(setup)
        .await
        .expect("função do gatilho");
        sqlx::query(
            "CREATE CONSTRAINT TRIGGER trg_restart_falha_commit
             AFTER UPDATE ON game.character_status
             DEFERRABLE INITIALLY DEFERRED
             FOR EACH ROW
             WHEN (NEW.hp = 2)
             EXECUTE FUNCTION public.restart_falha_commit()",
        )
        .execute(setup)
        .await
        .expect("gatilho diferido");
    });
    FalhaDeCommit {
        runtime,
        setup: setup.clone(),
    }
}

async fn remover_falha_de_commit(pool: &PgPool) {
    sqlx::query("DROP TRIGGER IF EXISTS trg_restart_falha_commit ON game.character_status")
        .execute(pool)
        .await
        .expect("remover gatilho");
    sqlx::query("DROP FUNCTION IF EXISTS public.restart_falha_commit()")
        .execute(pool)
        .await
        .expect("remover função");
    sqlx::query("DROP TABLE IF EXISTS public.restart_falha_commit_alvo")
        .execute(pool)
        .await
        .expect("remover tabela do alvo");
    sqlx::query("DROP SEQUENCE IF EXISTS public.restart_commit_tentativas")
        .execute(pool)
        .await
        .expect("remover sequência");
}

#[test]
fn restart_com_commit_incerto_fecha_conexao_sem_reenviar_hp_2() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: restart_pg não executado");
        return;
    };
    let runtime = runtime();
    let setup = abrir_pool(&runtime, &base);
    let combate = runtime.block_on(preparar_combate(&setup));
    let (pasta, contas) = preparar_contas([&combate.atacante.login, &combate.alvo.login]);
    let processo = Processo::subir_com(
        &contas,
        &url_wyd_game(&base),
        1,
        None,
        "login,game,metrics,-control,-delivery",
    );

    let (_a, mut atacante) = trocar_e_manter(&processo.login, &combate.atacante.login, SENHA);
    let (_b, mut alvo) = trocar_e_manter(&processo.login, &combate.alvo.login, SENHA);
    let (_, cnf_alvo) = selecionar_dois(&mut atacante, &mut alvo);
    atacar_e_morrer(&mut atacante, &mut alvo, cnf_alvo.client_id);
    assert_eq!(
        estado_personagem(&runtime, &setup, combate.alvo.character_id),
        (0, 1),
        "HP 0 persistido antes do Restart incerto"
    );
    let falha = instalar_falha_de_commit(&runtime, &setup, combate.alvo.character_id);

    alvo.write_all(&frame_restart(92)).expect("Restart");
    alvo.set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout do EOF");
    let mut byte = [0u8; 1];
    let lidos = alvo.read(&mut byte).expect("EOF do servidor");
    assert_eq!(
        lidos, 0,
        "CommitUncertain do Restart fecha a conexão sem responder quadros"
    );

    let recusa = processo.esperar_linha("result=restart_hp_recusado");
    assert!(recusa.contains("erro=CommitUncertain"), "{recusa}");
    let encerrada =
        processo.esperar_linha("result=encerrada motivo=persistência de sessão: restart incerto");
    assert!(encerrada.contains("CommitUncertain"), "{encerrada}");
    let (hp_depois, _versao_depois) =
        estado_personagem(&runtime, &setup, combate.alvo.character_id);
    assert_eq!(
        hp_depois, 0,
        "o COMMIT recusado desfaz o HP 2; a versão avança pelo checkpoint do release"
    );
    let tentativas: i64 = runtime.block_on(async {
        sqlx::query_scalar("SELECT last_value FROM public.restart_commit_tentativas")
            .fetch_one(&setup)
            .await
            .expect("tentativas de commit")
    });
    assert_eq!(
        tentativas, 1,
        "CommitUncertain não reenvia a gravação do HP 2"
    );

    drop(falha);
    drop((atacante, alvo, processo, pasta));
    runtime.block_on(limpar(&setup, &combate.atacante));
    runtime.block_on(limpar(&setup, &combate.alvo));
}
