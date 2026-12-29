use angband::game::input::{check_break, map_is_visible, panel_contains};
use angband::types::state::Ui;

#[test]
fn level_hooks_have_the_pinned_defaults() {
    struct WithoutHooks;
    impl Ui for WithoutHooks {}

    let mut ui = WithoutHooks;
    assert!(panel_contains(&mut ui, u32::MAX, 0));
    assert!(map_is_visible(&mut ui));
    assert!(!check_break(&mut ui, true, 1));
}

#[test]
fn level_hooks_pass_through_to_the_host() {
    #[derive(Default)]
    struct Host {
        panel_calls: Vec<(u32, u32)>,
        break_calls: Vec<(bool, i32)>,
        map_calls: usize,
    }
    impl Ui for Host {
        fn panel_contains(&mut self, y: u32, x: u32) -> bool {
            self.panel_calls.push((y, x));
            y == 4 && x == 12
        }

        fn map_is_visible(&mut self) -> bool {
            self.map_calls += 1;
            false
        }

        fn check_break(&mut self, user_event: bool, messaging: i32) -> bool {
            self.break_calls.push((user_event, messaging));
            user_event && messaging == 1
        }
    }

    let mut ui = Host::default();
    assert!(panel_contains(&mut ui, 4, 12));
    assert!(!panel_contains(&mut ui, 12, 4));
    assert_eq!(ui.panel_calls, [(4, 12), (12, 4)]);
    assert!(!map_is_visible(&mut ui));
    assert_eq!(ui.map_calls, 1);
    assert!(check_break(&mut ui, true, 1));
    assert!(!check_break(&mut ui, false, 2));
    assert_eq!(ui.break_calls, [(true, 1), (false, 2)]);
}
