#include "angband.h"
#include "message.h"
#include "mon-msg.h"
#include "mon-timed.h"
#include "mon-util.h"
#include "monster.h"
#include "player.h"
#include "z-rand.h"
#include <inttypes.h>

static void wake(uint32_t seed, int timer, bool notify, int chance, bool visible, bool aware, bool tracked)
{
    struct monster_race race = { .name = "Lumen" };
    struct monster monster = { .race = &race, .midx = 1 };
    struct player_upkeep upkeep = { 0 };
    struct player participant = { .upkeep = &upkeep };
    monster.m_timed[MON_TMD_SLEEP] = (int16_t)timer;
    if (visible) mflag_on(monster.mflag, MFLAG_VISIBLE);
    if (aware) mflag_on(monster.mflag, MFLAG_AWARE);
    if (tracked) upkeep.health_who = &monster;
    player = &participant;
    Rand_quick = true;
    Rand_value = seed;
    messages_init();
    monster_wake(&monster, notify, chance);
    show_monster_messages();
    const char *message = message_str(0);
    printf("%" PRIu32 "\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%" PRIu32 "\t%" PRIu32 "\t%s\n",
        seed, timer, notify, chance, visible, aware, tracked, monster.m_timed[MON_TMD_SLEEP],
        mflag_has(monster.mflag, MFLAG_AWARE), Rand_value, upkeep.redraw, *message ? message : "-");
    messages_free();
}

int main(void)
{
    const uint32_t seeds[] = { 0, 17, 1234, 10000, UINT32_MAX };
    puts("seed\ttimer\tnotify\tchance\tvisible\taware\ttracked\tsleep_after\taware_after\trng\tredraw\tmessage");
    for (size_t i = 0; i < N_ELEMENTS(seeds); ++i) {
        wake(seeds[i], 0, false, 0, false, false, false);
        wake(seeds[i], 10, false, 0, true, false, true);
        wake(seeds[i], 10, true, 100, true, false, true);
        wake(seeds[i], 10, true, 49, true, true, false);
        wake(seeds[i], 10, true, 1, false, false, false);
        wake(seeds[i], 0, true, 100, true, false, true);
    }
    player = NULL;
    return 0;
}
