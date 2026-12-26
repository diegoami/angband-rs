/* Synthetic inputs for the pinned C player queries. */
#include <stdio.h>

#include "angband.h"
#include "object.h"
#include "player-attack.h"
#include "player-calcs.h"
#include "player-util.h"

static void report_breakage(const char *label, const struct object *obj)
{
    printf("player-query breakage-%s %d %d\n", label,
        breakage_chance(obj, true), breakage_chance(obj, false));
}

int main(void)
{
    struct object_base base = { .break_perc = 50 };
    struct object_kind kind = { .base = &base };
    struct artifact artifact = { 0 };
    struct object obj = { .kind = &kind, .tval = TV_SWORD };

    report_breakage("ordinary", &obj);
    obj.artifact = &artifact;
    report_breakage("artifact", &obj);
    obj.artifact = NULL;
    of_on(obj.flags, OF_THROWING);
    report_breakage("throwing", &obj);
    obj.tval = TV_ARROW;
    report_breakage("throwing-ammo", &obj);
    obj.tval = TV_SWORD;
    of_on(obj.flags, OF_EXPLODE);
    base.break_perc = 17;
    report_breakage("exploding-throwing", &obj);

    struct player_state state = { 0 };
    const int skills[] = { -1, 11, 21, 30, 31, 41, 260 };
    for (size_t i = 0; i < N_ELEMENTS(skills); ++i) {
        int chances[DIGGING_MAX];
        state.skills[SKILL_DIGGING] = skills[i];
        calc_digging_chances(&state, chances);
        printf("player-query digging-%d %d %d %d %d %d\n", skills[i],
            chances[DIGGING_RUBBLE], chances[DIGGING_MAGMA],
            chances[DIGGING_QUARTZ], chances[DIGGING_GRANITE], chances[DIGGING_DOORS]);
    }

    const int adjustments[][2] = { {17, 2}, {21, 2}, {31, -1}, {31, -2}, {28, -2}, {4, -5}, {22, 0} };
    for (size_t i = 0; i < N_ELEMENTS(adjustments); ++i) {
        int value = adjustments[i][0];
        int amount = adjustments[i][1];
        printf("player-query stat-%d-%d %d\n", value, amount, modify_stat_value(value, amount));
    }
    return 0;
}
