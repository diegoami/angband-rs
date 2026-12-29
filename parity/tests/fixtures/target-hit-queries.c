#include "angband.h"
#include "cave.h"
#include "mon-predicate.h"
#include "monster.h"
#include "object.h"
#include "obj-util.h"
#include "player.h"
#include "player-attack.h"

int main(void)
{
    const int bonuses[] = {-15, -3, 0, 7};
    const int active_timers[] = {
        MON_TMD_CONF, MON_TMD_HOLD, MON_TMD_FEAR, MON_TMD_STUN,
        MON_TMD_SLEEP, MON_TMD_SLOW, MON_TMD_FAST
    };
    puts("case\tmelee\tmissile\tdebuffed\tdamage");
    for (int i = 0; i < 128; ++i) {
        struct player p = {0};
        struct monster mon = {0};
        struct object weapon = { .to_h = i % 7 - 3 };
        struct object missile = { .to_h = i % 13 - 6 };
        struct object launcher = { .to_h = i % 11 - 5 };
        p.grid = loc(4, 9);
        p.state.to_h = bonuses[i / 32];
        p.state.to_d = i - 63;
        p.state.bless_wield = (i & 16) != 0;
        p.state.skills[SKILL_TO_HIT_MELEE] = 15 + i % 33;
        p.state.skills[SKILL_TO_HIT_BOW] = 25 + i % 37;
        p.state.skills[SKILL_TO_HIT_THROW] = 11 + i % 43;
        mon.grid = loc(i % 25 - 8, i % 31 - 2);
        if (i & 1) mflag_on(mon.mflag, MFLAG_VISIBLE);
        if (i & 2) mflag_on(mon.mflag, MFLAG_CAMOUFLAGE);
        if (i & 4) of_on(missile.flags, OF_THROWING);
        if (i % 8) mon.m_timed[active_timers[i % 8 - 1]] = (i & 64) ? -3 : 3;

        printf("%d\t%d\t%d\t%d\t%d\n", i,
            chance_of_melee_hit(&p, i & 8 ? &weapon : NULL, &mon),
            chance_of_missile_hit(&p, &missile, i & 16 ? &launcher : NULL, &mon),
            is_debuffed(&mon), player_damage_bonus(&p.state));
    }
    return 0;
}
