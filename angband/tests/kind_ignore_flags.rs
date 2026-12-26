//! Synthetic ignore preference changes shared with the pinned C fixture.

use angband::obj::ignore::{
    kind_ignore_clear, kind_ignore_when_aware, kind_ignore_when_unaware, kind_is_ignored_aware,
    kind_is_ignored_unaware,
};
use angband::obj::types::ObjectKind;
use angband::player::types::Player;

const INITIAL_NOTICE: u32 = 0x8000_0005;
const IGNORE_NOTICE: u32 = INITIAL_NOTICE | 0x02;

fn check(case: &str, kind: &ObjectKind, player: &Player, expected: (u8, bool, bool, u32)) {
    let aware = kind_is_ignored_aware(Some(kind));
    let unaware = kind_is_ignored_unaware(Some(kind));
    println!(
        "kind-ignore {case} {} {} {} {}",
        kind.ignore,
        u8::from(aware),
        u8::from(unaware),
        player.upkeep.notice,
    );
    assert_eq!(
        (kind.ignore, aware, unaware, player.upkeep.notice),
        expected,
        "{case}",
    );
}

#[test]
fn kind_preferences_are_independent_and_preserve_pending_notices() {
    let mut kind = ObjectKind {
        ignore: 0x80,
        ..ObjectKind::default()
    };
    let mut player = Player::default();
    player.upkeep.notice = INITIAL_NOTICE;
    check(
        "unrelated-kind-bit",
        &kind,
        &player,
        (0x80, false, false, INITIAL_NOTICE),
    );

    kind_ignore_when_aware(&mut player, Some(&mut kind));
    check(
        "aware-only",
        &kind,
        &player,
        (0x81, true, false, IGNORE_NOTICE),
    );

    player.upkeep.notice = INITIAL_NOTICE;
    kind_ignore_when_aware(&mut player, Some(&mut kind));
    check(
        "repeat-aware",
        &kind,
        &player,
        (0x81, true, false, IGNORE_NOTICE),
    );

    kind.aware = true;
    player.upkeep.notice = INITIAL_NOTICE;
    kind_ignore_when_unaware(&mut player, Some(&mut kind));
    check(
        "both-preferences",
        &kind,
        &player,
        (0x83, true, true, IGNORE_NOTICE),
    );

    player.upkeep.notice = INITIAL_NOTICE;
    kind_ignore_clear(&mut player, Some(&mut kind));
    check(
        "clear-both",
        &kind,
        &player,
        (0, false, false, IGNORE_NOTICE),
    );

    player.upkeep.notice = INITIAL_NOTICE;
    kind_ignore_clear(&mut player, Some(&mut kind));
    check(
        "clear-empty",
        &kind,
        &player,
        (0, false, false, IGNORE_NOTICE),
    );

    player.upkeep.notice = INITIAL_NOTICE;
    kind_ignore_when_unaware(&mut player, Some(&mut kind));
    check(
        "unaware-only",
        &kind,
        &player,
        (0x02, false, true, IGNORE_NOTICE),
    );
}

#[test]
fn missing_kind_has_no_preferences_or_pending_notice() {
    let mut player = Player::default();
    player.upkeep.notice = INITIAL_NOTICE;
    kind_ignore_when_aware(&mut player, None);
    kind_ignore_when_unaware(&mut player, None);
    kind_ignore_clear(&mut player, None);
    assert_eq!(player.upkeep.notice, INITIAL_NOTICE);
    assert!(!kind_is_ignored_aware(None));
    assert!(!kind_is_ignored_unaware(None));
}
