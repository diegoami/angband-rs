use angband::base::bitflag::flag_on;
use angband::base::rand::{rand_state_init, Rng};
use angband::cave::cave_new;
use angband::data::gamedata::GameData;
use angband::list::kind_flags::KF_QUEST_ART;
use angband::mon::types::Monster;
use angband::mon::util::get_random_monster_object;
use angband::obj::types::{ArtifactId, Object, ObjectKind, KF_SIZE};
use angband::types::misc::{MonsterId, ObjectId, ObjectKindId};
use angband::types::state::GameState;

#[test]
fn monster_held_object_selection_matches_pinned_c_pick_and_rng() {
    let mut data = GameData::default();
    let mut quest_kind = ObjectKind::default();
    flag_on(&mut quest_kind.kind_flags, KF_SIZE, KF_QUEST_ART);
    data.object_kinds.records = vec![ObjectKind::default(), quest_kind];
    data.constants.level_monster_max = 2;
    let mut state = GameState::default();
    let ids = [6, 2, 9, 3, 5, 1];
    let mut rows = include_str!("fixtures/monster-object-selection.tsv").lines();
    assert_eq!(rows.next(), Some("scenario\tseed\tpick\tnext_rng"));

    for (scenario, count) in [0, 1, 4, 6, 6].into_iter().enumerate() {
        let chunk = cave_new(&data, &mut state, 3, 3).unwrap();
        let chunk = state.chunk_mut(chunk).unwrap();
        chunk.monsters[1] = Some(Monster {
            held_obj: (count != 0).then_some(ObjectId(ids[0])),
            ..Monster::default()
        });
        for (index, &id) in ids[..count].iter().enumerate() {
            let quest_kind = scenario == 2 || (scenario == 3 && index % 3 != 1);
            let artifact = scenario == 2 || (scenario == 3 && index % 2 == 0) || scenario == 4;
            chunk.objects[usize::from(id)] = Some(Object {
                oidx: id,
                kind: Some(ObjectKindId(u32::from(quest_kind))),
                artifact: artifact.then_some(ArtifactId(1)),
                next: ids[..count].get(index + 1).copied().map(ObjectId),
                ..Object::default()
            });
        }
        for seed in [
            1, 3, 7, 17, 31, 63, 101, 127, 257, 1024, 2026, 4095, 65535, 65536, 0xabcdef,
            0xffffffff,
        ] {
            let mut rng = Rng::default();
            rand_state_init(&mut rng, seed);
            rng.rand_quick = false;
            let pick = get_random_monster_object(&data, &mut rng, chunk, MonsterId(1))
                .map_or(0, |id| id.0);
            let next_rng = rng.randint0(100_000);
            let actual = format!("{scenario}\t{seed}\t{pick}\t{next_rng}");
            assert_eq!(rows.next(), Some(actual.as_str()));
        }
    }
    assert_eq!(rows.next(), None);
}
