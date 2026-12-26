use angband::base::util::{Log, Quit};
use angband::cave::lookup_feat;
use angband::mon::list::monster_list_init;
use angband::mon::types::MonsterRace;
use angband::obj::list::{object_list_init, ObjectList};
use angband::obj::pile::{object_free, object_new};
use angband::obj::types::Object;
use angband::player::types::PlayerAbility;
use angband::types::cave::Feature;
use angband::types::state::{GameState, OpaqueMonsterListT};
use angband::ui::entry::{
    bind_object_property_to_ui_entry_by_name, bind_player_ability_to_ui_entry_by_name,
};
use angband::ui::visuals::visuals_cycler_set_cycle_for_race;
use std::ffi::{CStr, CString};

#[derive(Default)]
struct TestLog(Vec<CString>);

impl Log for TestLog {
    fn plog_aux(&mut self, message: &CStr) -> bool {
        self.0.push(message.to_owned());
        true
    }
}

#[test]
fn terrain_name_lookup_matches_the_first_name_and_reports_missing_names() {
    let named_feature = Feature {
        name: Some(c"test ground".to_owned()),
        ..Feature::default()
    };
    let features = [Feature::default(), named_feature.clone(), named_feature];
    let mut log = TestLog::default();
    assert_eq!(
        lookup_feat(&features, &mut log, Some(c"test ground")),
        Ok(1)
    );
    assert!(log.0.is_empty());

    let error = c"Failed to find terrain feature Test ground";
    assert_eq!(
        lookup_feat(&features, &mut log, Some(c"Test ground")),
        Err(Quit::Fatal(error.to_owned()))
    );
    assert_eq!(log.0, [error.to_owned()]);
}

#[test]
fn object_allocation_and_free_keep_other_objects_independent() {
    let mut object = object_new();
    let other = object_new();
    assert_eq!(object, Object::default());
    object.number = 1;
    object_free(object);
    assert_eq!(other, Object::default());
}

#[test]
fn list_initializers_reset_their_own_subwindow_state() {
    let mut state = GameState {
        monster_list_subwindow: Some(OpaqueMonsterListT),
        object_list_subwindow: Some(ObjectList::default()),
        ..GameState::default()
    };
    monster_list_init(&mut state);
    assert_eq!(state.monster_list_subwindow, None);
    assert_eq!(state.object_list_subwindow, Some(ObjectList::default()));
    object_list_init(&mut state);
    assert_eq!(state.object_list_subwindow, None);
}

#[test]
fn ui_bindings_have_no_loaded_entry_or_cycle_in_m3() {
    let mut state = GameState::default();
    let mut ability = PlayerAbility::default();
    let name = Some(c"missing entry");
    assert_eq!(
        bind_object_property_to_ui_entry_by_name(&mut state, name, 1, 2, 3, true, false),
        1
    );
    assert_eq!(
        bind_player_ability_to_ui_entry_by_name(
            &mut state,
            name,
            Some(&mut ability),
            3,
            true,
            false
        ),
        1
    );
    assert_eq!(ability, PlayerAbility::default());

    let mut log = TestLog::default();
    visuals_cycler_set_cycle_for_race(
        &state,
        &mut log,
        Some(&MonsterRace::default()),
        Some(c"missing group"),
        Some(c"missing cycle"),
    );
    assert!(log.0.is_empty());
}
