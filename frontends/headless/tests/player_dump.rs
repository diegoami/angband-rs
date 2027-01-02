use std::ffi::CString;
use std::path::Path;

use angband::cave::cave_new;
use angband::data::gamedata::{GameData, GameSeeds};
use angband::game::paths::Paths;
use angband::obj::types::Object;
use angband::player::types::{
    EquipSlot, EquipSlotId, HistoryInfo, Player, PlayerBody, PlayerClassId, PlayerHistory,
    PlayerRaceId, PlayerShapeId, PlayerUpkeep, Quest, TMD_MAX,
};
use angband::types::misc::{
    Loc, MonsterId, MonsterRaceId, ObjectContainer, ObjectId, ObjectKindId, ObjectRef, StrBuf,
};
use angband_headless::player_dump::write_player_dump;

fn fixed<const N: usize>(text: &str) -> StrBuf<N> {
    let mut buffer = StrBuf::default();
    buffer.0[..text.len()].copy_from_slice(text.as_bytes());
    buffer
}

#[test]
fn synthetic_player_matches_the_oracles_complete_dump() {
    let frontend = Path::new(env!("CARGO_MANIFEST_DIR"));
    let gamedata = frontend.join("../../engine/angband/lib/gamedata");
    let user = frontend.join("tests/fixtures");
    let paths = Paths {
        gamedata: CString::new(gamedata.as_os_str().as_encoded_bytes()).unwrap(),
        user: CString::new(user.as_os_str().as_encoded_bytes()).unwrap(),
        ..Paths::default()
    };
    let (mut data, mut state) = GameData::load(&paths, GameSeeds::default()).unwrap();
    data.player_races[0].name = Some(c"Fixture race".to_owned());
    data.classes.records[0].name = Some(c"Fixture class".to_owned());
    data.classes.records[0].magic.total_spells = 2;
    data.shapes.records[0].name = Some(c"Fixture shape".to_owned());
    data.monsters.records[1].name = Some(c"Fixture rival".to_owned());
    data.monsters.records[1].ridx = 73;
    data.object_kinds.records[1].name = Some(c"fixture staff".to_owned());
    data.object_kinds.records[1].kidx = 543;
    data.constants.pack_size = 2;
    data.constants.quiver_size = 1;
    data.constants.quest_max = 2;

    let cave = cave_new(&data, &mut state, 1, 1).unwrap();
    state.chunk_mut(cave).unwrap().objects[1] = Some(Object {
        oidx: 43,
        ..Default::default()
    });
    state.cave = Some(cave);
    let slot = data.bodies.slots.len();
    data.bodies.slots.push(EquipSlot {
        r#type: 6,
        name: Some(c"fixture slot".to_owned()),
        obj: Some(ObjectId(0)),
        ..Default::default()
    });

    let mut player = Player {
        race: Some(PlayerRaceId(0)),
        r#class: Some(PlayerClassId(0)),
        shape: Some(PlayerShapeId(0)),
        grid: Loc { x: 4, y: 2 },
        old_grid: Loc { x: -1, y: 1 },
        hitdie: 9,
        expfact: 105,
        age: 23,
        ht: 52,
        wt: 144,
        au: 87,
        max_depth: 3,
        recall_depth: 2,
        depth: 1,
        max_lev: 5,
        lev: 5,
        max_exp: 512,
        exp: 489,
        exp_frac: 127,
        mhp: 47,
        chp: 31,
        chp_frac: 256,
        msp: 18,
        csp: 5,
        csp_frac: 37,
        stat_max: [18, 19, 20, 21, 22],
        stat_cur: [17, 18, 17, 20, 21],
        stat_map: [1, 3, 0, 2, 4],
        stat_birth: [14, 14, 14, 16, 16],
        timed: vec![0; TMD_MAX],
        word_recall: 3,
        energy: 90,
        total_energy: 412,
        resting_turn: 2,
        food: 8888,
        unignoring: 1,
        noise_grid: Loc { x: 7, y: 6 },
        noise_falloff: 3,
        spell_flags: vec![1, 0],
        spell_order: vec![0, 99],
        full_name: fixed("Fixture \"A\""),
        died_from: fixed("none\\yet"),
        history: Some(CString::new("Fixture\né").unwrap()),
        quests: vec![
            Quest {
                index: 4,
                name: Some(c"Fixture objective".to_owned()),
                level: 21,
                race: Some(MonsterRaceId(1)),
                cur_num: 2,
                max_num: 3,
                ..Default::default()
            },
            Quest {
                index: 9,
                max_num: 1,
                ..Default::default()
            },
        ],
        noscore: 7,
        wizard: true,
        au_birth: 600,
        ht_birth: 50,
        wt_birth: 140,
        hist: PlayerHistory {
            entries: vec![HistoryInfo {
                dlev: 12,
                clev: 5,
                a_idx: 7,
                turn: 319,
                event: fixed("Fixture\tentry"),
                ..Default::default()
            }],
            next: 1,
            length: 1,
        },
        body: PlayerBody {
            name: Some(c"fixture body".to_owned()),
            count: 1,
            slots: Some(EquipSlotId(slot)),
            ..Default::default()
        },
        gear: Some(ObjectId(2)),
        gear_k: Some(ObjectId(0)),
        gear_slots: vec![
            Some(Object {
                tval: 13,
                sval: 2,
                number: 1,
                timeout: 80,
                ..Default::default()
            }),
            None,
            Some(Object {
                kind: Some(ObjectKindId(1)),
                tval: 22,
                sval: 3,
                number: 4,
                pval: 9,
                next: Some(ObjectId(0)),
                ..Default::default()
            }),
        ],
        known_gear_slots: vec![Some(Object {
            kind: Some(ObjectKindId(1)),
            tval: 22,
            sval: 3,
            number: 4,
            pval: 2,
            ..Default::default()
        })],
        obj_k: Some(Box::new(Object {
            ac: 1,
            to_a: 1,
            to_d: -3,
            dd: 1,
            ds: 1,
            ..Default::default()
        })),
        upkeep: Box::new(PlayerUpkeep {
            playing: true,
            dropping: true,
            energy_use: 100,
            new_spells: 2,
            health_who: Some(MonsterId(18)),
            monster_race: Some(MonsterRaceId(1)),
            object: Some(ObjectRef {
                container: ObjectContainer::Chunk,
                id: ObjectId(1),
            }),
            object_kind: Some(ObjectKindId(1)),
            notice: 3,
            update: 32,
            redraw: 262144,
            create_down_stair: true,
            running: 3,
            running_firststep: true,
            total_weight: 44,
            inven_cnt: 1,
            equip_cnt: 1,
            quiver_cnt: 1,
            recharge_pow: 5,
            step_count: 2,
            steps: vec![1, 6],
            inven: vec![Some(ObjectId(2)), None, None],
            quiver: vec![Some(ObjectId(0))],
            path_dest: Loc { x: 7, y: 9 },
            ..Default::default()
        }),
        ..Default::default()
    };
    player.timed[0] = 11;
    player.timed[TMD_MAX - 1] = 19;
    player.player_hp[..5].copy_from_slice(&[9, 14, 23, 31, 47]);
    player.hist.entries[0].r#type[0] = 0x81;
    player.opts.opt[0] = true;
    player.opts.hitpoint_warn = 4;
    player.opts.lazymove_delay = 1;
    player.opts.delay_factor = 2;
    player.opts.name_suffix = 3;
    player.state.speed = 111;
    player.state.num_blows = 200;
    player.state.stat_ind[2] = 9;
    player.state.skills[1] = 26;
    player.state.heavy_wield = true;
    player.state.flags[0] = 0x12;
    *player.state.flags.last_mut().unwrap() = 0xa5;
    player.state.pflags[0] = 0x89;
    player.state.el_info[1].res_level = -1;
    player.state.el_info[1].flags = 5;
    player.known_state.speed = 108;
    player.known_state.to_h = -4;
    player.known_state.stat_top[3] = 22;
    let learned = player.obj_k.as_mut().unwrap();
    learned.modifiers[2] = 1;
    learned.el_info[0].res_level = 1;
    learned.el_info[0].flags = 2;

    let mut dump = Vec::new();
    write_player_dump(&mut dump, &data, &state, &player).unwrap();
    let expected = include_str!("fixtures/player-dump.jsonl");
    let dump = std::str::from_utf8(&dump).unwrap();
    for (index, (got, want)) in dump
        .split_inclusive('\n')
        .zip(expected.split_inclusive('\n'))
        .enumerate()
    {
        assert_eq!(got, want, "player dump line {}", index + 1);
    }
    assert_eq!(dump.lines().count(), expected.lines().count());
}
