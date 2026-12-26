/* Exercise the pinned static selector on synthetic kinds and ego rows. */
#include <inttypes.h>
#include <stdio.h>

/* Build this translation unit in place of the oracle test core's obj-make.c.o. */
#include "obj-make.c"

int main(void)
{
    struct object_kind kinds[] = { { 0 }, { .kidx = 1 }, { .kidx = 2 }, { .kidx = 3 } };
    struct poss_item a = { .kidx = 1 };
    struct poss_item b = { .kidx = 2 };
    struct poss_item both = { .kidx = 2, .next = &a };
    struct ego_item egos[] = {
        { 0 },
        { .alloc_min = 7, .alloc_max = 14, .alloc_prob = 4, .poss_items = &b },
        { .alloc_min = 0, .alloc_max = 3, .alloc_prob = 1, .poss_items = &a },
        { .alloc_min = 7, .alloc_max = 30, .alloc_prob = 7, .poss_items = &a },
        { .alloc_min = 15, .alloc_max = 30, .alloc_prob = 3, .poss_items = &both },
        { .alloc_min = 1, .alloc_max = 30, .alloc_prob = 0, .poss_items = &a },
        { .alloc_min = 2, .alloc_max = 6, .alloc_prob = 2 },
        { .alloc_min = 0, .alloc_max = 14, .alloc_prob = 5, .poss_items = &a },
        { .alloc_min = 12, .alloc_max = 12, .alloc_prob = 2, .poss_items = &b },
    };
    struct angband_constants constants = {
        .k_max = N_ELEMENTS(kinds), .e_max = N_ELEMENTS(egos), .max_obj_depth = 30,
    };
    const struct { const char *label; int kind; int level; } cases[] = {
        { "shallow-a", 1, 0 },
        { "shallow-b", 2, 0 },
        { "missing-kind", 3, 0 },
        { "early-a", 1, 3 },
        { "empty-at-depth", 3, 8 },
        { "late-a", 1, 15 },
        { "exact-b", 2, 12 },
        { "above-second", 1, 6 },
        { "beyond-max", 1, 31 },
    };
    for (size_t i = 0; i < N_ELEMENTS(egos); ++i) {
        egos[i].eidx = i;
    }
    k_info = kinds;
    e_info = egos;
    z_info = &constants;
    Rand_quick = true;
    alloc_init_egos();
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
        struct object object = { .kind = &kinds[cases[i].kind] };
        for (uint32_t seed = 0; seed < 24; ++seed) {
            Rand_value = seed;
            const struct ego_item *ego = ego_find_random(&object, cases[i].level);
            int index = ego ? (int)ego->eidx : -1;
            printf("ego-allocation %s %" PRIu32 " %d %" PRIu32 "\n", cases[i].label, seed, index, Rand_value);
        }
    }
    mem_free(alloc_ego_table);
    return 0;
}
