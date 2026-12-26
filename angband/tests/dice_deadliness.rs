//! Synthetic dice averages shared with the pinned C fixture.

use angband::player::attack::apply_deadliness;

fn scaled_average(mut average: i32, deadliness: i32) -> i32 {
    apply_deadliness(&mut average, deadliness);
    average
}

#[test]
fn applies_percentage_at_penalty_and_bonus_boundaries() {
    for (deadliness, percent) in [
        (i32::MIN, 0),
        (-151, 0),
        (-31, 0),
        (-30, 1),
        (-1, 95),
        (0, 100),
        (1, 105),
        (100, 353),
        (101, 355),
        (151, 355),
        (i32::MAX, 355),
    ] {
        assert_eq!(
            scaled_average(237, deadliness),
            237 * percent,
            "{deadliness}"
        );
    }
}

#[test]
fn reports_each_signed_index_and_both_saturation_ends() {
    for average in [1, 237] {
        for deadliness in (-151..=151).chain([i32::MIN, i32::MAX]) {
            let scaled = scaled_average(average, deadliness);
            println!("dice-deadliness {average} {deadliness} {scaled}");
        }
    }
}
