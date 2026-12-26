use angband::base::bitflag::flag_on;
use angband::data::class::ClassTable;
use angband::data::player_timed::TimedTable;
use angband::list::object_flags::{
    OF_FEATHER, OF_FREE_ACT, OF_HOLD_LIFE, OF_PROT_CONF, OF_PROT_FEAR, OF_REGEN, OF_SEE_INVIS,
    OF_TRAP_IMMUNE,
};
use angband::list::player_flags::PF_BRAVERY_30;
use angband::list::player_timed::{TMD_BOLD, TMD_FAST, TMD_OPP_CONF, TMD_SINVIS, TMD_TRAPSAFE};
use angband::player::spell::class_magic_realms;
use angband::player::types::{
    ClassBook, ClassMagic, MagicRealm, MagicRealmId, Player, PlayerClass, PlayerClassId,
    PlayerRace, PlayerRaceId, TimedEffectData, TMD_MAX,
};
use angband::player::{player_flags, player_flags_timed};
use angband::types::misc::{Bitflag, OF_SIZE, PF_SIZE};
use angband::types::state::GameData;

fn check_flags(case: &str, observed: &[Bitflag], expected_flags: &[i32]) {
    let bytes = observed[..OF_SIZE]
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ");
    println!("player-trait {case} {bytes}");
    let mut expected = [0; OF_SIZE];
    for &flag in expected_flags {
        flag_on(&mut expected, OF_SIZE, flag);
    }
    assert_eq!(observed[..OF_SIZE], expected, "{case}");
}

#[test]
fn intrinsic_flags_use_the_loaded_race_and_class_and_player_state() {
    let mut race = PlayerRace::default();
    let mut class = PlayerClass::default();
    flag_on(&mut race.flags, OF_SIZE, OF_REGEN);
    flag_on(&mut class.flags, OF_SIZE, OF_FREE_ACT);
    flag_on(&mut class.pflags, PF_SIZE, PF_BRAVERY_30);
    let game_data = GameData {
        player_races: vec![PlayerRace::default(), race],
        classes: ClassTable {
            records: vec![PlayerClass::default(), class],
            ..ClassTable::default()
        },
        ..GameData::default()
    };
    let mut player = Player {
        race: Some(PlayerRaceId(1)),
        r#class: Some(PlayerClassId(1)),
        lev: 29,
        ..Player::default()
    };
    flag_on(&mut player.state.flags, OF_SIZE, OF_HOLD_LIFE);
    flag_on(&mut player.state.pflags, PF_SIZE, PF_BRAVERY_30);
    let mut flags = [0; OF_SIZE + 1];
    flag_on(&mut flags, OF_SIZE, OF_FEATHER);
    flags[OF_SIZE] = 0xff;

    player_flags(&game_data, &player, &mut flags);
    check_flags("level-29", &flags, &[OF_REGEN, OF_FREE_ACT]);
    player.lev = 30;
    player_flags(&game_data, &player, &mut flags);
    check_flags("level-30", &flags, &[OF_REGEN, OF_FREE_ACT, OF_PROT_FEAR]);
    player.state.pflags.fill(0);
    player_flags(&game_data, &player, &mut flags);
    check_flags("class-only-bravery", &flags, &[OF_REGEN, OF_FREE_ACT]);
    assert_eq!(flags[OF_SIZE], 0xff);
}

#[test]
fn timed_flags_preserve_existing_flags_and_skip_trap_safety() {
    let mut game_data = GameData {
        timed_effects: TimedTable {
            records: vec![TimedEffectData::default(); TMD_MAX],
            ..TimedTable::default()
        },
        ..GameData::default()
    };
    let effects = &mut game_data.timed_effects.records;
    effects[TMD_SINVIS as usize].oflag_dup = OF_SEE_INVIS;
    effects[TMD_BOLD as usize].oflag_dup = OF_PROT_FEAR;
    effects[TMD_OPP_CONF as usize].oflag_dup = OF_PROT_CONF;
    effects[TMD_TRAPSAFE as usize].oflag_dup = OF_TRAP_IMMUNE;
    let mut player = Player {
        timed: vec![0; TMD_MAX],
        ..Player::default()
    };
    player.timed[TMD_SINVIS as usize] = 4;
    player.timed[TMD_BOLD as usize] = -1;
    player.timed[TMD_TRAPSAFE as usize] = 8;
    player.timed[TMD_FAST as usize] = 1;
    let mut flags = [0; OF_SIZE];
    flag_on(&mut flags, OF_SIZE, OF_FREE_ACT);

    player_flags_timed(&game_data, &player, &mut flags);
    check_flags("timed", &flags, &[OF_FREE_ACT, OF_SEE_INVIS, OF_PROT_FEAR]);
    flag_on(&mut flags, OF_SIZE, OF_TRAP_IMMUNE);
    player_flags_timed(&game_data, &player, &mut flags);
    check_flags(
        "timed-with-existing-immunity",
        &flags,
        &[OF_FREE_ACT, OF_SEE_INVIS, OF_PROT_FEAR, OF_TRAP_IMMUNE],
    );
}

#[test]
fn class_realms_keep_the_first_matching_name_in_reverse_book_order() {
    let game_data = GameData {
        realms: [
            (c"ember", 11),
            (c"tide", 22),
            (c"ember", 33),
            (c"Ember", 44),
            (c"unused", 55),
        ]
        .into_iter()
        .map(|(name, stat)| MagicRealm {
            name: Some(name.to_owned()),
            stat,
            ..MagicRealm::default()
        })
        .collect(),
        ..GameData::default()
    };
    let mut class = PlayerClass {
        magic: ClassMagic {
            num_books: 5,
            total_spells: 1,
            books: [0, 1, 2, 1, 3, 4]
                .into_iter()
                .map(|id| ClassBook {
                    realm: Some(MagicRealmId(id)),
                    ..ClassBook::default()
                })
                .collect(),
            ..ClassMagic::default()
        },
        ..PlayerClass::default()
    };
    let mut count = -1;
    let realms = class_magic_realms(&game_data, &class, Some(&mut count));
    let stats = realms
        .iter()
        .map(|id| game_data.realms[id.0].stat.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    println!("player-trait class-realms {count} {stats}");
    assert_eq!(count, 3);
    assert_eq!(realms, [MagicRealmId(3), MagicRealmId(1), MagicRealmId(0)]);
    assert_eq!(class_magic_realms(&game_data, &class, None), realms);

    class.magic.total_spells = 0;
    let realms = class_magic_realms(&game_data, &class, Some(&mut count));
    println!("player-trait no-spell-realms {count}");
    assert_eq!(count, 0);
    assert!(realms.is_empty());
}
