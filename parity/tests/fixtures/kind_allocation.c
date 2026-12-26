/* Exercise pinned allocation with synthetic kind records. */
#include <inttypes.h>
#include <stdio.h>

#include "angband.h"
#include "init.h"
#include "obj-make.h"
#include "object.h"

extern struct init_module obj_make_module;

int main(void)
{
    struct object_kind kinds[] = {
        { 0 },
        { .tval = TV_POTION, .alloc_min = 0, .alloc_max = 1, .alloc_prob = 4 },
        { .tval = TV_WAND, .alloc_min = 1, .alloc_max = 3, .alloc_prob = 2 },
        { .tval = TV_POTION, .alloc_min = 1, .alloc_max = 2, .alloc_prob = 2 },
        { .tval = TV_CLOAK, .alloc_min = 0, .alloc_max = 3, .alloc_prob = 3, .to_a.base = -1 },
        { .tval = TV_ARROW, .alloc_min = 2, .alloc_max = 2, .alloc_prob = 6 },
        { .tval = TV_SWORD, .alloc_min = 0, .alloc_max = 3, .alloc_prob = 2, .to_d.base = -1 },
        { .tval = TV_BOLT, .alloc_min = 3, .alloc_max = 3, .alloc_prob = 1 },
        { .tval = TV_WAND, .alloc_min = 0, .alloc_max = 3, .alloc_prob = 0 },
        { .tval = TV_HELM, .alloc_min = 1, .alloc_max = 1, .alloc_prob = 1,
          .to_a = { .base = -1, .dice = 1, .sides = 6 } },
        { .tval = TV_SHOT, .alloc_min = 0, .alloc_max = 3, .alloc_prob = 0 },
        { .tval = TV_DIGGING, .alloc_min = 0, .alloc_max = 3, .alloc_prob = 0, .to_h.base = -1 },
    };
    struct angband_constants constants = {
        .k_max = N_ELEMENTS(kinds), .max_obj_depth = 3, .great_obj = 20,
    };
    struct player character = { 0 };
    const struct { const char *label; int level; bool good; int tval; int great_obj; } cases[] = {
        { "negative-depth", -2, false, 0, 20 },
        { "town", 0, false, 0, 20 },
        { "no-good", 0, true, 0, 20 },
        { "middle", 1, false, 0, 20 },
        { "typed", 1, false, TV_POTION, 20 },
        { "typed-good", 1, true, TV_POTION, 20 },
        { "empty-type", 1, false, TV_CHEST, 20 },
        { "always-boost", 1, false, 0, 1 },
        { "boosted-good", 1, true, 0, 1 },
        { "clamped", 9, false, 0, 20 },
        { "unit-weight", 3, true, TV_BOLT, 20 },
    };
    for (size_t i = 0; i < N_ELEMENTS(kinds); ++i) {
        kinds[i].kidx = i;
    }
    kf_on(kinds[3].kind_flags, KF_GOOD);
    kf_on(kinds[4].kind_flags, KF_GOOD);
    kf_on(kinds[6].kind_flags, KF_GOOD);
    kf_on(kinds[11].kind_flags, KF_GOOD);
    k_info = kinds;
    z_info = &constants;
    player = &character;
    Rand_quick = true;
    obj_make_module.init();

    for (size_t i = 0; i < N_ELEMENTS(kinds); ++i) {
        printf("kind-allocation quality %zu %d\n", i, kind_is_good(&kinds[i]));
    }
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
        constants.great_obj = cases[i].great_obj;
        for (uint32_t seed = 0; seed < 24; ++seed) {
            Rand_value = seed;
            const struct object_kind *kind = get_obj_num(cases[i].level, cases[i].good, cases[i].tval);
            int index = kind ? (int)kind->kidx : -1;
            printf("kind-allocation %s %" PRIu32 " %d %" PRIu32 "\n", cases[i].label, seed, index, Rand_value);
        }
    }
    obj_make_module.cleanup();
    return 0;
}
