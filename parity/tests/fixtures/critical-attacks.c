#include "angband.h"
#include "cave.h"
#include "init.h"
#include "message.h"
#include "mon-predicate.h"
#include "monster.h"
#include "object.h"
#include "player-attack.h"
#include "z-rand.h"

/* PINNED ATTACK QUERIES */

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    const int timers[] = { MON_TMD_CONF, MON_TMD_HOLD, MON_TMD_FEAR, MON_TMD_STUN, MON_TMD_SLEEP };
    struct critical_level *melee_levels = z_info->m_crit_level_head;
    struct critical_level *missile_levels = z_info->r_crit_level_head;
    struct o_critical_level *o_melee_levels = z_info->o_m_crit_level_head;
    struct o_critical_level *o_missile_levels = z_info->o_r_crit_level_head;
    puts("mode\tseed\tmelee_hit\tmissile_hit\tdebuff\tmelee\tmissile\to_melee\to_missile\tnext_rng");
    for (int mode = 0; mode < 10; ++mode) {
        z_info->m_crit_level_head = mode == 9 ? NULL : melee_levels;
        z_info->r_crit_level_head = mode == 9 ? NULL : missile_levels;
        z_info->o_m_crit_level_head = mode == 9 ? NULL : o_melee_levels;
        z_info->o_r_crit_level_head = mode == 9 ? NULL : o_missile_levels;
        for (int seed = 0; seed < 24; ++seed) {
            struct player p = {0};
            struct monster mon = {0};
            struct object weapon = {0}, missile = {0}, launcher = {0};
            uint32_t message = 0;
            p.grid = loc(11, 12);
            p.lev = 1 + seed % 50;
            p.state.to_h = mode == 8 ? 1000 : seed * 5 - 45;
            p.state.bless_wield = seed % 2 == 1;
            p.state.skills[SKILL_TO_HIT_MELEE] = -7 + seed * 21;
            p.state.skills[SKILL_TO_HIT_BOW] = 2 + seed * 13;
            p.state.skills[SKILL_TO_HIT_THROW] = -2 + seed * 17;
            mon.grid = loc(1 + seed, 7 + mode);
            if (mode % 3 != 0) mflag_on(mon.mflag, MFLAG_VISIBLE);
            if (mode % 3 == 2) mflag_on(mon.mflag, MFLAG_CAMOUFLAGE);
            if (mode > 0 && mode <= (int)N_ELEMENTS(timers)) mon.m_timed[timers[mode - 1]] = 5;
            if (mode == 6) mon.m_timed[MON_TMD_STUN] = -1;
            weapon.to_h = 19 - seed;
            missile.to_h = seed - 15;
            launcher.to_h = 7 - mode;
            if (mode % 2 == 0) of_on(missile.flags, OF_THROWING);
            const struct object *held = seed % 4 == 0 ? NULL : &weapon;
            const struct object *bow = seed % 3 == 0 ? &launcher : NULL;
            const int weight = 7 + seed * 42;
            const int bonus = seed * 3 - 25;
            const int damage = 3 + mode * 4;
            state_i = 0;
            Rand_state_init(2345U + 17 * mode + seed);
            Rand_quick = false;
            printf("%d\t%d\t%d\t%d\t%d", mode, seed, chance_of_melee_hit(&p, held, &mon),
                chance_of_missile_hit(&p, &missile, bow, &mon), is_debuffed(&mon));
            int value = critical_melee(&p, &mon, weight, bonus, damage, &message);
            printf("\t%d,%u", value, message);
            value = critical_shot(&p, &mon, weight, bonus, damage, bow != NULL, &message);
            printf("\t%d,%u", value, message);
            value = o_critical_melee(&p, &mon, held, &message);
            printf("\t%d,%u", value, message);
            value = o_critical_shot(&p, &mon, &missile, bow, &message);
            printf("\t%d,%u\t%d\n", value, message, randint0(100000));
        }
    }
    z_info->m_crit_level_head = melee_levels;
    z_info->r_crit_level_head = missile_levels;
    z_info->o_m_crit_level_head = o_melee_levels;
    z_info->o_r_crit_level_head = o_missile_levels;
    cleanup_angband();
    return 0;
}
