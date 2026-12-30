#include "angband.h"
#include "init.h"
#include "message.h"
#include "mon-predicate.h"
#include "monster.h"
#include "obj-slays.h"
#include "obj-util.h"
#include "object.h"
#include "player-attack.h"
#include "player.h"

/* PINNED_PERCENT_DAMAGE */

int main(void)
{
    const int deadliness[] = { -240, -80, -20, 0, 9, 30, 149, 260 };
    struct o_critical_level critical = { .chance = 1, .added_dice = 2, .msgt = MSG_HIT_GOOD };
    struct angband_constants constants = {
        .o_m_crit_debuff_toh = 4,
        .o_m_crit_power_toh_scl_num = 1, .o_m_crit_power_toh_scl_den = 2,
        .o_m_crit_chance_power_scl_num = 3, .o_m_crit_chance_power_scl_den = 4,
        .o_m_crit_chance_add_den = 150,
        .o_r_crit_debuff_toh = 5,
        .o_r_crit_power_launched_toh_scl_num = 2, .o_r_crit_power_launched_toh_scl_den = 3,
        .o_r_crit_power_thrown_toh_scl_num = 1, .o_r_crit_power_thrown_toh_scl_den = 5,
        .o_r_crit_chance_power_scl_num = 3, .o_r_crit_chance_power_scl_den = 4,
        .o_r_crit_chance_add_den = 200,
    };
    struct brand local_brands[2] = { {0}, { .vuln_flag = RF_HURT_FIRE, .o_multiplier = 17 } };
    struct slay local_slays[2] = { {0}, { .o_multiplier = 22 } };
    z_info = &constants;
    brands = local_brands;
    slays = local_slays;

    puts("mode\tseed\tmelee\tmelee_msg\tranged\tranged_msg\tnext_rng");
    for (int mode = 0; mode < 8; ++mode) {
        struct player p = {0};
        struct monster_race race = {0};
        struct monster mon = { .race = &race };
        struct object weapon = { .dd = 3, .ds = 5, .to_d = 6 - mode };
        struct object missile = { .dd = 2, .ds = 6, .to_d = mode - 5, .weight = 12 * mode - 9 };
        struct object launcher = { .to_d = -2 + mode };
        p.state.to_d = deadliness[mode];
        p.state.ammo_mult = 2 + mode % 4;
        constants.o_m_crit_level_head = mode == 7 ? NULL : &critical;
        constants.o_r_crit_level_head = mode == 7 ? NULL : &critical;
        if (mode & 1) rf_on(race.flags, RF_HURT_FIRE);
        if (mode & 2) of_on(missile.flags, OF_THROWING);
        if (mode & 4) mon.m_timed[MON_TMD_STUN] = 3;
        for (int seed = 0; seed < 8; ++seed) {
            struct object *held = seed % 4 == 0 ? NULL : &weapon;
            struct object *bow = seed % 3 == 0 ? &launcher : NULL;
            int brand = seed & 1;
            int slay = (seed >> 1) & 1;
            uint32_t melee_msg = 91, ranged_msg = 91;
            p.state.skills[SKILL_TO_HIT_MELEE] = 8 + seed * 44;
            p.state.skills[SKILL_TO_HIT_BOW] = 5 + seed * 45;
            p.state.skills[SKILL_TO_HIT_THROW] = 7 + seed * 67;
            state_i = 0;
            Rand_state_init(71073U + 17 * mode + seed);
            Rand_quick = false;
            int melee = o_melee_damage(&p, &mon, held, brand, slay, &melee_msg);
            int ranged = o_ranged_damage(&p, &mon, &missile, bow, brand, slay, &ranged_msg);
            printf("%d\t%d\t%d\t%u\t%d\t%u\t%d\n", mode, seed, melee, melee_msg, ranged, ranged_msg,
                randint0(100000));
        }
    }
    return 0;
}
