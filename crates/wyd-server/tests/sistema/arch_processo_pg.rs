#![cfg(feature = "pg")]

//! Processo real Mortal→Arch via CPSock/NPC + PostgreSQL 17.
//!
//! Sobe o binário `wyd-server`, faz login/seleção TCP e envia `_MSG_Quest`
//! (`confirm=0` fala/oferta; `confirm=1` conclui/cria) nos NPCs Oráculo e Rei
//! inseridos como fixture no mapa 0. Confere as falas, os `SendItem` de consumo
//! da Pedra/Sephirot e as linhas de `game.character`, `game.character_item` e
//! `game.character_quest`. `H`: a captura A1 só cobre handshake/login; o
//! roteamento/story de NPC é derivado do cliente 7662 e da referência OpenWYD.

use std::io::Write;
use std::net::TcpStream;

use sqlx::PgPool;
use wyd_core::dominio::arch::{ITENS_QUEST_NOVO_COMECO, ITENS_QUEST_VIDA_ETERNA};
use wyd_protocol::codec::ofuscacao::encode_in_place;
use wyd_protocol::payload::{
    CNFAccountLogin, CNFNewCharacter, CreateMob, MessageChat, Quest, SendItem, WirePayload,
};
use wyd_protocol::wire::header::Header;
use wyd_protocol::wire::opcode::Opcode;
use wyd_server::dominio::encodacao::decodificar_cp1252;

use super::login_comum::{
    abrir_pool, ler_resposta, runtime, selecionar_personagem, trocar_e_manter, url_setup,
    url_wyd_game, SENHA,
};
use super::sessao_pg::{limpar, semear, Cenario};
use super::sessao_processo_pg::{preparar_contas, Processo};

const NPC_ORACULO: i32 = 9601;
const NPC_REI: i32 = 9602;
const POSICAO: (i16, i16) = (3000, 3000);

fn frame_quest(target: u16, confirm: i32) -> Vec<u8> {
    let pedido = Quest {
        npc_index: i32::from(target),
        confirm,
    };
    let mut frame = vec![0u8; Quest::WIRE_LEN];
    pedido.encode_into(&mut frame).expect("corpo Quest");
    Header {
        size: Quest::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::Quest.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho Quest");
    encode_in_place(&mut frame, 0).expect("ofuscação Quest");
    frame
}

fn ler_fala(stream: &mut TcpStream, mob_id: u16) -> String {
    let resposta = ler_resposta(stream);
    assert_eq!(resposta.opcode, MessageChat::OPCODE.wire());
    assert_eq!(resposta.pacote.len(), MessageChat::WIRE_LEN);
    let cabecalho = Header::decode(&resposta.pacote).expect("cabeçalho MessageChat");
    assert_eq!(cabecalho.id, mob_id);
    let fala = MessageChat::decode_checked(&resposta.pacote).expect("MessageChat");
    decodificar_cp1252(fala.text_bytes()).expect("CP1252")
}

fn ler_send_item(stream: &mut TcpStream) -> SendItem {
    let resposta = ler_resposta(stream);
    assert_eq!(resposta.opcode, SendItem::OPCODE.wire());
    assert_eq!(resposta.pacote.len(), SendItem::WIRE_LEN);
    SendItem::decode_checked(&resposta.pacote).expect("SendItem")
}

fn ler_consumo_mochila(stream: &mut TcpStream, slot: u16) {
    let envio = ler_send_item(stream);
    assert_eq!((envio.inv_type, envio.slot), (1, slot));
    assert_eq!(u16::from_le_bytes([envio.item[0], envio.item[1]]), 0);
}

fn ler_cnf_novo(stream: &mut TcpStream) -> CNFNewCharacter {
    let resposta = ler_resposta(stream);
    assert_eq!(resposta.opcode, CNFNewCharacter::OPCODE.wire());
    assert_eq!(resposta.pacote.len(), CNFNewCharacter::WIRE_LEN);
    CNFNewCharacter::decode_checked(&resposta.pacote).expect("CNFNewCharacter")
}

async fn preparar_cenario(pool: &PgPool, cenario: &Cenario) {
    sqlx::query(
        "UPDATE game.character
            SET level = 300, tier = 'mortal', class = 0, pos_x = $2, pos_y = $3
          WHERE id = $1",
    )
    .bind(cenario.character_id)
    .bind(POSICAO.0)
    .bind(POSICAO.1)
    .execute(pool)
    .await
    .expect("Mortal nível 300");
    sqlx::query(
        "INSERT INTO game.character_item (character_id, slot, item_index, qty)
         VALUES ($1, 2, 1742, 1), ($1, 5, 1763, 1)
         ON CONFLICT (character_id, slot) DO UPDATE
            SET item_index = EXCLUDED.item_index, qty = EXCLUDED.qty",
    )
    .bind(cenario.character_id)
    .execute(pool)
    .await
    .expect("Pedra e Sephirot equipados");
    for (offset, item_index) in ITENS_QUEST_VIDA_ETERNA
        .iter()
        .chain(ITENS_QUEST_NOVO_COMECO.iter())
        .enumerate()
    {
        sqlx::query(
            "INSERT INTO game.character_item (character_id, slot, item_index, qty)
             VALUES ($1, $2, $3, 1)
             ON CONFLICT (character_id, slot) DO UPDATE
                SET item_index = EXCLUDED.item_index, qty = 1",
        )
        .bind(cenario.character_id)
        .bind(i16::try_from(16 + offset).expect("slot da mochila"))
        .bind(item_index)
        .execute(pool)
        .await
        .expect("objetivo da quest no Mortal");
    }
    sqlx::query(
        "INSERT INTO content.npc_definition
            (id, slug, template_name, display_name, enabled, map_id, pos_x, pos_y,
             route_type, merchant, origin, generator_index, follower_template,
             minute_generate, min_group, max_group, max_num_mob, formation, generator_data)
         VALUES
            ($1, 'teste_arch_oraculo', 'Oraculo_Negro', 'Oraculo', true, 0, $3, $4,
             0, 131, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb),
            ($2, 'teste_arch_rei', 'King_Harabard', 'Rei', true, 0, $3, $4,
             0, 132, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb)
         ON CONFLICT (id) DO UPDATE
            SET template_name = EXCLUDED.template_name,
                display_name = EXCLUDED.display_name,
                enabled = true, map_id = 0, pos_x = EXCLUDED.pos_x, pos_y = EXCLUDED.pos_y,
                merchant = EXCLUDED.merchant",
    )
    .bind(NPC_ORACULO)
    .bind(NPC_REI)
    .bind(POSICAO.0)
    .bind(POSICAO.1)
    .execute(pool)
    .await
    .expect("NPCs Arch de fixture");
}

async fn limpar_npcs(pool: &PgPool) {
    sqlx::query("DELETE FROM content.npc_definition WHERE id IN ($1, $2)")
        .bind(NPC_ORACULO)
        .bind(NPC_REI)
        .execute(pool)
        .await
        .expect("limpar NPCs Arch");
}

fn ler_npcs_da_vista(stream: &mut TcpStream, total: i64) -> (u16, u16) {
    let mut oraculo = None;
    let mut rei = None;
    for _ in 0..total {
        let resposta = ler_resposta(stream);
        assert_eq!(resposta.opcode, CreateMob::OPCODE.wire());
        assert_eq!(resposta.pacote.len(), CreateMob::WIRE_LEN);
        let mob = CreateMob::decode_checked(&resposta.pacote).expect("CreateMob NPC");
        if mob.mob_name.starts_with(b"Oraculo") {
            oraculo = Some(mob.mob_id);
        } else if mob.mob_name.starts_with(b"Rei") {
            rei = Some(mob.mob_id);
        }
    }
    (oraculo.expect("Oráculo visível"), rei.expect("Rei visível"))
}

#[test]
fn processo_real_conclui_quests_e_cria_arch_pelos_npcs() {
    let Some(base) = url_setup() else {
        eprintln!("WYD_SERVER_TEST_URL ausente: arch_processo_pg não executado");
        return;
    };
    let runtime = runtime();
    let pool = abrir_pool(&runtime, &base);
    let cenario = runtime.block_on(semear(&pool));
    runtime.block_on(preparar_cenario(&pool, &cenario));
    let (_pasta, contas) = preparar_contas(&cenario.login);
    let processo = Processo::subir_com(
        &contas,
        &url_wyd_game(&base),
        1,
        None,
        "login,game,metrics,-control,-delivery",
    );

    let (aceito, mut stream) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    let (_cnf, mob_inicial) = selecionar_personagem(&mut stream, 0);
    let nome_esperado = mob_inicial.mob_name;
    let total_npcs: i64 = runtime.block_on(async {
        sqlx::query_scalar(
            "SELECT count(*) FROM content.npc_definition
              WHERE enabled AND map_id = 0
                AND abs(pos_x::int - $1::int) <= 16 AND abs(pos_y::int - $2::int) <= 16",
        )
        .bind(POSICAO.0)
        .bind(POSICAO.1)
        .fetch_one(&pool)
        .await
        .expect("NPCs na vista")
    });
    assert!(total_npcs >= 2, "fixture precisa dos dois NPCs na vista");
    let (oraculo, rei) = ler_npcs_da_vista(&mut stream, total_npcs);

    stream
        .write_all(&frame_quest(oraculo, 0))
        .expect("oferta quest 1");
    assert_eq!(
        ler_fala(&mut stream, oraculo),
        "Junte as Pedras da Imortalidade de Fênix e Unicórnio e entregue-as para o Oráculo."
    );
    stream
        .write_all(&frame_quest(oraculo, 1))
        .expect("conclusão quest 1");
    assert_eq!(
        ler_fala(&mut stream, oraculo),
        "Quest finalizada. Procure o Oráculo para Um novo começo."
    );
    ler_consumo_mochila(&mut stream, 0);
    ler_consumo_mochila(&mut stream, 1);
    stream
        .write_all(&frame_quest(oraculo, 0))
        .expect("oferta quest 2");
    assert_eq!(
        ler_fala(&mut stream, oraculo),
        "Junte os 8 elementos de Sephira mais o GOLD necessário e vá para o Mestre de Skill de Armia."
    );
    stream
        .write_all(&frame_quest(oraculo, 1))
        .expect("conclusão quest 2");
    assert_eq!(
        ler_fala(&mut stream, oraculo),
        "Espero que a glória do Sephira esteja sempre com você!"
    );
    for slot in 2..10 {
        ler_consumo_mochila(&mut stream, slot);
    }

    stream.write_all(&frame_quest(rei, 0)).expect("oferta Arch");
    assert_eq!(
        ler_fala(&mut stream, rei),
        "Deseja criar o Arch com a Pedra da Imortalidade e Sephirot?"
    );
    stream.write_all(&frame_quest(rei, 1)).expect("criar Arch");
    assert_eq!(
        ler_fala(&mut stream, rei),
        "Você criou o Arch. Que a glória de Sephira esteja com você."
    );
    let pedra = ler_send_item(&mut stream);
    assert_eq!((pedra.inv_type, pedra.slot), (0, 2));
    assert_eq!(u16::from_le_bytes([pedra.item[0], pedra.item[1]]), 0);
    let sephirot = ler_send_item(&mut stream);
    assert_eq!((sephirot.inv_type, sephirot.slot), (0, 5));
    assert_eq!(u16::from_le_bytes([sephirot.item[0], sephirot.item[1]]), 0);
    let cnf = ler_cnf_novo(&mut stream);
    let nome_no_fio = &nome_esperado[..cenario.login.len().min(16)];
    assert_eq!(&cnf.sel.name[1][..nome_no_fio.len()], nome_no_fio);
    assert_eq!(
        cnf.sel.score[1].level, 0,
        "Arch nasce nível 1 no banco (0 no fio)"
    );
    assert_eq!(&cnf.sel.name[0][..nome_no_fio.len()], nome_no_fio);

    runtime.block_on(async {
        let arch: (i16, String, i16, String, i32, i64, Option<i64>) = sqlx::query_as(
            "SELECT slot, name, class, tier, level, exp, arch_of_id
               FROM game.character
              WHERE account_id = $1 AND slot = 1 AND deleted_at IS NULL",
        )
        .bind(cenario.account_id)
        .fetch_one(&pool)
        .await
        .expect("Arch criado na vaga 1");
        assert_eq!(arch.0, 1);
        assert_eq!(arch.1, cenario.login);
        assert_eq!(arch.2, 3, "Sephirot 1763 escolhe Huntress");
        assert_eq!(arch.3, "arch");
        assert_eq!((arch.4, arch.5), (1, 0));
        assert_eq!(arch.6, Some(cenario.character_id));

        let itens: Vec<(i16, i32)> = sqlx::query_as(
            "SELECT slot, item_index FROM game.character_item
              WHERE character_id = $1 AND slot IN (2, 5) ORDER BY slot",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("itens do Mortal");
        assert!(itens.is_empty(), "Pedra e Sephirot consumidos");

        let quests: Vec<String> = sqlx::query_scalar(
            "SELECT quest_code FROM game.character_quest
              WHERE character_id = $1 AND completed_at IS NOT NULL
              ORDER BY quest_code",
        )
        .bind(cenario.character_id)
        .fetch_all(&pool)
        .await
        .expect("quests concluídas");
        assert_eq!(
            quests,
            vec![
                "a_procura_da_vida_eterna".to_owned(),
                "um_novo_comeco".to_owned()
            ]
        );
        let objetivos: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM game.character_item
              WHERE character_id = $1 AND slot BETWEEN 16 AND 25",
        )
        .bind(cenario.character_id)
        .fetch_one(&pool)
        .await
        .expect("objetivos consumidos");
        assert_eq!(objetivos, 0, "todos os itens das quests consumidos");
        limpar_npcs(&pool).await;
    });

    drop(stream);
    let (aceito, stream_arch) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    let mut stream_arch = stream_arch;
    let (_cnf, mob_arch) = selecionar_personagem(&mut stream_arch, 1);
    assert_eq!(
        mob_arch.mob_name, nome_esperado,
        "Arch selecionável após relogin"
    );
    drop(stream_arch);
    let (aceito, mut stream_mortal) = trocar_e_manter(&processo.login, &cenario.login, SENHA);
    assert_eq!(aceito.opcode, CNFAccountLogin::OPCODE.wire());
    let (_cnf, mob_mortal) = selecionar_personagem(&mut stream_mortal, 0);
    assert_eq!(
        mob_mortal.mob_name, nome_esperado,
        "Mortal preservado na vaga 0"
    );
    drop(stream_mortal);
    drop(processo);
    runtime.block_on(limpar(&pool, &cenario));
}
