#include "angband.h"
#include "init.h"
#include "mon-lore.h"
#include "monster.h"
#include "player.h"
#include "z-rand.h"
#include <inttypes.h>

static const int flag_ids[] = {
    RF_DROP_GOOD, RF_DROP_GREAT, RF_ONLY_ITEM, RF_ONLY_GOLD, RF_UNIQUE
};

static void observe(int tracking, uint32_t seed, int item, int gold,
    uint8_t previous_item, uint8_t previous_gold, unsigned known)
{
    struct angband_constants constants = { .r_max = 2 };
    struct monster_race catalog[] = { { .ridx = 0 }, { .ridx = 1 } };
    struct monster_lore lore[] = {
        { .sights = 99 },
        { .drop_item = previous_item, .drop_gold = previous_gold },
    };
    struct monster monitor = { .race = &catalog[1], .original_race = &catalog[0] };
    struct player_upkeep upkeep = { .redraw = 0x80 };
    if (tracking == 1) upkeep.monster_race = &catalog[1];
    if (tracking == 2) upkeep.monster_race = &catalog[0];
    struct player observer = { .upkeep = &upkeep };
    z_info = &constants;
    l_list = lore;
    for (size_t i = 0; i < N_ELEMENTS(flag_ids); ++i) {
        if (known & (1u << i)) rf_on(lore[1].flags, flag_ids[i]);
    }
    Rand_quick = true;
    Rand_value = seed;
    lore_treasure(&observer, &monitor, item, gold);
    unsigned flags = 0;
    for (size_t i = 0; i < N_ELEMENTS(flag_ids); ++i) {
        if (rf_has(lore[1].flags, flag_ids[i])) flags |= 1u << i;
    }
    printf("%d\t%" PRIu32 "\t%d\t%d\t%u\t%u\t%u\t%u\t%u\t%u\t%" PRIu32 "\t%" PRIu32 "\t%u\n",
        tracking, seed, item, gold, (unsigned)previous_item, (unsigned)previous_gold, known,
        (unsigned)lore[1].drop_item, (unsigned)lore[1].drop_gold, flags, upkeep.redraw, Rand_value,
        (unsigned)lore[0].sights);
}

int main(void)
{
    static const uint32_t seeds[] = { 0, 1, 42, 99, 1234, 10000, 0xdeadbeef, UINT32_MAX };
    puts("tracking\tseed\titem\tgold\told_item\told_gold\tknown\tnew_item\tnew_gold\tflags\tredraw\trng\tother_sights");
    for (size_t i = 0; i < N_ELEMENTS(seeds); ++i) {
        int tracking = (int)(i % 3);
        observe(tracking, seeds[i], 0, 0, 0, 0, 16);
        observe(tracking, seeds[i], 3, 0, 0, 0, 16);
        observe(tracking, seeds[i], 0, 5, 0, 0, 19);
        observe(tracking, seeds[i], 2, 4, 3, 1, 19);
        observe(tracking, seeds[i], 4, 0, 1, 1, 16);
        observe(tracking, seeds[i], 0, 260, 0, 3, 31);
    }
    return 0;
}
