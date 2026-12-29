#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "player.h"
#include "store.h"
#include "z-rand.h"

static void run_case(int count, uint16_t days, uint16_t frequency, bool debug, uint32_t seed)
{
    const int features[] = { FEAT_HOME, FEAT_STORE_GENERAL, FEAT_STORE_ARMOR };
    struct store local_stores[3] = { 0 };
    struct owner owners[3][3] = { 0 };
    struct player participant = { 0 };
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
    store_update();
    printf("%d\t%u\t%u\t%d\t%u\t%u\t%d", count, days, frequency, debug, seed, daycount,
        randint0(1000000));
    for (int i = 0; i < count; ++i) {
        printf("\t%u", local_stores[i].owner->oidx);
    }
    for (uint16_t age = 0; age < messages_num(); ++age) {
        printf("\t%u:%s", message_count(age), message_str(age));
    }
    putchar('\n');
    messages_free();
}

int main(void)
{
    puts("stores\tdays\tfrequency\tdebug\tseed\tdays_left\tnext_draw\towners_and_messages");
    run_case(0, 0, 1, false, 17);
    run_case(0, 4, 1, true, 17);
    run_case(1, 4, 1, true, 17);
    run_case(3, 0, 1, true, 17);
    run_case(3, 1, 1, false, 7);
    run_case(3, 7, 1, true, 17);
    run_case(3, 7, 5, true, 17);
    run_case(3, 12, 7, false, 1128);
    return 0;
}
