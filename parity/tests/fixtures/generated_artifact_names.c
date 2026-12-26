/* Exercise pinned name formatting and draws using only synthetic words. */
#include <inttypes.h>
#include <stdio.h>

#include "angband.h"
#include "obj-randart.h"
#include "object.h"
#include "randname.h"

int main(void)
{
    const char *names[] = {
        "alumo", "alumera", "barune", "belorin", "calupa", "calupino", "doremitan", "dalero",
        "elofira", "emavolo", "fenacori", "fineramol", "qued", "tetramolune", NULL
    };
    const char *scroll[] = { "separate", NULL };
    const char **sections[RANDNAME_NUM_TYPES] = {
        [RANDNAME_TOLKIEN] = names, [RANDNAME_SCROLL] = scroll
    };
    struct artifact artifact = { .aidx = 1, .tval = TV_LIGHT, .sval = 1, .name = "old fixture" };
    const uint32_t seeds[] = { 0, 0x13579bdf, 0x2468ace0 };

    Rand_quick = true;
    for (size_t i = 0; i < N_ELEMENTS(seeds); ++i) {
        Rand_value = seeds[i];
        for (int attempt = 0; attempt < 16; ++attempt) {
            char *name = artifact_gen_name(attempt % 2 == 0 ? &artifact : NULL, sections);
            printf("artifact-name %" PRIu32 " %d %s %" PRIu32 "\n", seeds[i], attempt, name, Rand_value);
            mem_free(name);
        }
    }
    return 0;
}
