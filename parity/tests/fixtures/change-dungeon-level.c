#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "player-util.h"
#include "player.h"
#include "store.h"
#include "z-rand.h"

static void run_case(const char *scenario, int start, int destination, int count,
    uint16_t days, uint16_t frequency, bool debug, uint32_t seed)
{
    const int features[] = { FEAT_HOME, FEAT_STORE_GENERAL, FEAT_STORE_ARMOR };
    struct store local_stores[3] = { {0} };
    struct owner owners[3][3] = { { {0} } };
    struct player_upkeep upkeep = {0};
    struct player participant = { .depth = start, .upkeep = &upkeep };
    struct angband_constants constants = { .store_max = count, .store_shuffle = frequency };
    z_info = &constants;
    player = &participant;
    stores = local_stores;
    OPT(player, cheat_xtra) = debug;
    for (int i = 0; i < count; ++i) {
        local_stores[i].feat = features[i];
        local_stores[i].owners = owners[i];
        local_stores[i].owner = owners[i];
        local_stores[i].turnover = 3 + i;
        for (int owner = 0; owner < 3; ++owner) {
            owners[i][owner].oidx = owner;
            owners[i][owner].next = owner < 2 ? &owners[i][owner + 1] : NULL;
        }
    }
    state_i = 0;
    Rand_state_init(seed);
    Rand_quick = false;
    messages_init();
    daycount = days;
    dungeon_change_level(player, destination);
    printf("%s\t%d\t%d\t%d\t%u\t%u\t%d\t%u\t%d\t%d\t%d\t%u\t%d", scenario,
        start, destination, count, days, frequency, debug, seed, player->depth,
        upkeep.generate_level, upkeep.autosave, daycount, randint0(1000000));
    for (int i = 0; i < count; ++i) {
        printf("\t%u", local_stores[i].owner->oidx);
    }
    for (uint16_t age = 0; age < messages_num(); ++age) {
        printf("\t%u:%s", message_count(age), message_str(age));
    }
    putchar('\n');
    messages_free();
    stores = NULL;
    player = NULL;
    z_info = NULL;
}

int main(void)
{
    puts("scenario\tstart\tdestination\tstores\tdays\tfrequency\tdebug\tseed\tdepth\tgenerate\tautosave\tdays_left\tnext_draw\towners_and_messages");
    run_case("town-to-dungeon", 0, 1, 3, 5, 1, true, 17);
    run_case("same-dungeon-level", 6, 6, 3, 3, 1, true, 85);
    run_case("dungeon-to-dungeon", 6, 20, 3, 7, 1, true, 1128);
    run_case("town-without-days", 10, 0, 3, 0, 1, true, 17);
    run_case("town-with-days", 10, 0, 3, 5, 1, true, 17);
    run_case("town-to-town-with-days", 0, 0, 3, 7, 5, true, 17);
    run_case("home-only", 10, 0, 1, 4, 1, true, 17);
    run_case("no-shops", 10, 0, 0, 4, 1, false, 17);
    run_case("silent-return", 10, 0, 3, 12, 7, false, 1128);
    run_case("wrapped-depth", 10, 65536, 3, 5, 1, true, 17);
    return 0;
}
