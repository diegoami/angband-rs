#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "mon-lore.h"
#include "mon-msg.h"
#include "mon-timed.h"
#include "obj-gear.h"
#include "object.h"
#include "monster.h"
#include "player-birth.h"
#include "player-calcs.h"
#include "player-timed.h"
#include "player.h"

/* PINNED_BLOW_SIDE_EFFECTS */

static void run(int scenario, uint32_t seed)
{
    struct monster_race race = { .ridx = 0, .name = "Lumen", .level = 7 + scenario * 3 };
    struct monster monster = { .race = &race, .midx = 1 };
    player->lev = 1 + scenario * 10;
    memset(player->timed, 0, TMD_MAX * sizeof(*player->timed));
    player->upkeep->update = 0;
    player->upkeep->redraw = 0;
    player->upkeep->health_who = scenario >= 2 ? &monster : NULL;
    if (scenario != 0) player->timed[TMD_ATT_CONF] = 5;
    if (scenario >= 2) mflag_on(monster.mflag, MFLAG_VISIBLE);
    if (scenario == 3) rf_on(race.flags, RF_NO_CONF);
    if (scenario == 4) {
        rf_on(race.flags, RF_UNIQUE);
        monster.m_timed[MON_TMD_CONF] = 8;
    }
    rf_off(get_lore(&race)->flags, RF_NO_CONF);
    messages_init();
    Rand_quick = true;
    Rand_value = seed;
    blow_side_effects(player, &monster);
    show_monster_messages();
    printf("%d\t%u\t%d\t%d\t%u\t%u\t%d", scenario, seed, player->timed[TMD_ATT_CONF],
        monster.m_timed[MON_TMD_CONF], Rand_value, (unsigned)(player->upkeep->redraw & (PR_STATUS | PR_HEALTH | PR_MONLIST)),
        rf_has(get_lore(&race)->flags, RF_NO_CONF) != 0);
    for (size_t i = 0; i < messages_num(); ++i) printf("\t%s", message_str(i));
    puts("");
    messages_free();
    player->upkeep->health_who = NULL;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    if (!player_make_simple(NULL, NULL, "Confusion")) return 2;
    character_generated = false;
    messages_free();
    const uint32_t seeds[] = { 0, 17, 103, 9876 };
    puts("scenario\tseed\tplayer\tmonster\trng\tredraw\tlore\tmessages...");
    for (int scenario = 0; scenario < 5; ++scenario) {
        for (size_t i = 0; i < N_ELEMENTS(seeds); ++i) run(scenario, seeds[i]);
    }
    messages_init();
    cleanup_angband();
    return 0;
}
