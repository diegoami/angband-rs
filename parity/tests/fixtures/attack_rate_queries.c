/* Compare the pinned numerical queries on synthetic classes and weapons. */
#include <stdio.h>

#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "obj-curse.h"
#include "obj-tval.h"
#include "player-calcs.h"

static void report(const char *label, int value)
{
    printf("attack-rate %s %d\n", label, value);
}

static void attack_rates(void)
{
    static struct object weight_change = { .weight = 40 };
    static struct curse curse_records[] = { { 0 }, { .obj = &weight_change } };
    struct curse_data active[] = { { 0 }, { .power = 1 } };
    struct player_class classes[] = {
        { .max_attacks = 6, .min_weight = 40, .att_multiply = 4 },
        { .max_attacks = 2, .min_weight = 30, .att_multiply = 5 },
        { .max_attacks = 8, .min_weight = 70, .att_multiply = 3 }
    };
    struct player player = { .class = &classes[0] };
    struct player_state state = { 0 };
    struct object light = { .weight = 20 };
    struct object stacked = { .weight = 80, .number = 9 };
    struct object cursed_stack = {
        .weight = 80, .number = 9, .tval = TV_SWORD, .sval = 1, .curses = active
    };
    struct object heavy = { .weight = INT16_MAX };

    curses = curse_records;
    state.stat_ind[STAT_STR] = 19;
    state.stat_ind[STAT_DEX] = 23;
    report("unarmed", calc_blows(&player, NULL, &state, 0));
    report("below-minimum-weight", calc_blows(&player, &light, &state, 0));
    report("one-from-stack", calc_blows(&player, &stacked, &state, 0));
    report("cursed-weight", calc_blows(&player, &cursed_stack, &state, 0));
    report("maximum-weight", calc_blows(&player, &heavy, &state, 0));
    player.class = &classes[2];
    report("alternate-class", calc_blows(&player, NULL, &state, 0));

    player.class = &classes[0];
    state.stat_ind[STAT_STR] = 0;
    state.stat_ind[STAT_DEX] = 0;
    report("low-stats", calc_blows(&player, NULL, &state, 0));
    player.opts.opt[OPT_birth_percent_damage] = true;
    report("percent-damage-minimum", calc_blows(&player, NULL, &state, 0));
    player.opts.opt[OPT_birth_percent_damage] = false;
    state.stat_ind[STAT_DEX] = 37;
    report("high-dexterity", calc_blows(&player, NULL, &state, 0));
    state.stat_ind[STAT_STR] = 37;
    state.stat_ind[STAT_DEX] = 0;
    report("high-strength", calc_blows(&player, NULL, &state, 0));
    state.stat_ind[STAT_DEX] = 37;
    report("high-stats-class-cap", calc_blows(&player, NULL, &state, 0));
    report("bonus-after-cap", calc_blows(&player, NULL, &state, 2));

    player.class = &classes[1];
    report("lower-class-cap", calc_blows(&player, NULL, &state, 0));
    report("penalty-before-minimum", calc_blows(&player, NULL, &state, -3));
    player.opts.opt[OPT_birth_percent_damage] = true;
    report("percent-damage-penalty", calc_blows(&player, NULL, &state, -3));
}

int main(void)
{
    static struct angband_constants constants = { .curse_max = 2 };
    const int move_energies[] = { 100, 137 };
    z_info = &constants;
    attack_rates();
    for (size_t i = 0; i < sizeof(move_energies) / sizeof(*move_energies); ++i) {
        constants.move_energy = move_energies[i];
        for (int speed = 0; speed < 200; ++speed) {
            printf("attack-rate energy %d %d %d\n",
                   move_energies[i], speed, turn_energy(speed));
        }
    }
    return 0;
}
