#include "angband.h"
#include "mon-util.h"
#include "monster.h"
#include "object.h"
#include "z-rand.h"

int main(void)
{
    const int count[] = {0, 1, 4, 6, 6};
    const int ids[] = {6, 2, 9, 3, 5, 1};
    const uint32_t seeds[] = {1, 3, 7, 17, 31, 63, 101, 127,
        257, 1024, 2026, 4095, 65535, 65536, 0xabcdef, 0xffffffff};
    struct object_kind ordinary = {0};
    struct object_kind quest_kind = {0};
    struct artifact artifact = {0};
    kf_on(quest_kind.kind_flags, KF_QUEST_ART);

    puts("scenario\tseed\tpick\tnext_rng");
    for (size_t scenario = 0; scenario < N_ELEMENTS(count); ++scenario) {
        struct monster mon = {0};
        struct object pack[6] = {0};
        for (int i = 0; i < count[scenario]; ++i) {
            pack[i].oidx = ids[i];
            pack[i].kind = (scenario == 2 || (scenario == 3 && i % 3 != 1))
                ? &quest_kind : &ordinary;
            if (scenario == 2 || (scenario == 3 && i % 2 == 0) || scenario == 4)
                pack[i].artifact = &artifact;
            if (i + 1 < count[scenario]) pack[i].next = &pack[i + 1];
        }
        if (count[scenario]) mon.held_obj = &pack[0];
        for (size_t j = 0; j < N_ELEMENTS(seeds); ++j) {
            state_i = 0;
            Rand_state_init(seeds[j]);
            Rand_quick = false;
            const struct object *pick = get_random_monster_object(&mon);
            printf("%zu\t%u\t%u\t%d\n", scenario, seeds[j],
                pick ? (unsigned)pick->oidx : 0U, randint0(100000));
        }
    }
    return 0;
}
