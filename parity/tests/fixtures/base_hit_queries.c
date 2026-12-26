/* Synthetic inputs for the pinned C base hit score queries. */
#include <stdio.h>

#include "angband.h"
#include "init.h"
#include "obj-curse.h"
#include "player-attack.h"

static void report(const char *label, int value)
{
    printf("base-hit-query %s %d\n", label, value);
}

int main(void)
{
    static struct angband_constants constants = { .curse_max = 3 };
    static struct object negative = { .to_h = -4 };
    static struct object positive = { .to_h = 6 };
    static struct curse curse_records[3] = { {0}, { .obj = &negative }, { .obj = &positive } };
    z_info = &constants;
    curses = curse_records;

    struct player player = { 0 };
    player.state.to_h = 4;
    player.state.skills[SKILL_TO_HIT_MELEE] = 31;
    player.state.skills[SKILL_TO_HIT_BOW] = 27;
    player.state.skills[SKILL_TO_HIT_THROW] = 9;
    struct curse_data first_only[3] = { {0}, { .power = 1 }, {0} };
    struct curse_data both[3] = { {0}, { .power = 1 }, { .power = 1 } };
    struct object weapon = { .to_h = 5, .curses = first_only };
    struct object launcher = { .to_h = 2, .curses = first_only };
    struct object missile = { .to_h = 1, .curses = both };
    struct object penalty = { .to_h = -3 };

    report("melee-without-weapon", chance_of_melee_hit_base(&player, NULL));
    report("melee-cursed-weapon", chance_of_melee_hit_base(&player, &weapon));
    player.state.bless_wield = true;
    report("melee-blessed-weapon", chance_of_melee_hit_base(&player, &weapon));
    report("melee-blessed-without-weapon", chance_of_melee_hit_base(&player, NULL));

    report("improvised-odd-skill", chance_of_missile_hit_base(&player, &missile, NULL));
    report("fired-with-curses", chance_of_missile_hit_base(&player, &missile, &launcher));
    of_on(missile.flags, OF_THROWING);
    report("designed-for-throwing", chance_of_missile_hit_base(&player, &missile, NULL));
    report("launcher-takes-precedence", chance_of_missile_hit_base(&player, &missile, &launcher));
    player.state.skills[SKILL_TO_HIT_THROW] = -3;
    report("improvised-negative-skill", chance_of_missile_hit_base(&player, &penalty, NULL));
    return 0;
}
