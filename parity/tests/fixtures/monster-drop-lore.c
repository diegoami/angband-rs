#include "angband.h"
#include "init.h"
#include "mon-lore.h"
#include "z-textblock.h"

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    for (int profile = 0; profile < 4; ++profile) {
        state_i = 0;
        Rand_state_init(0x62fa68efU);
        Rand_quick = false;
        for (int i = 1; i < z_info->r_max; ++i) {
            const struct monster_race *race = &r_info[i];
            if (!race->name) continue;
            struct monster_lore lore = { .drop_known = profile != 1 };
            bitflag known_flags[RF_SIZE] = { 0 };
            if (profile != 2) rf_copy(known_flags, race->flags);
            if (profile == 3) {
                rf_on(known_flags, RF_ONLY_ITEM);
                rf_on(known_flags, RF_ONLY_GOLD);
            }
            textblock *tb = textblock_new();
            lore_append_drop(tb, race, &lore, known_flags);
            printf("%d\t%d\t", profile, i);
            const wchar_t *text = textblock_text(tb);
            const uint8_t *attrs = textblock_attrs(tb);
            for (size_t j = 0; text[j]; ++j) printf("%08x", (unsigned)text[j]);
            putchar('\t');
            for (size_t j = 0; text[j]; ++j) printf("%02x", (unsigned)attrs[j]);
            printf("\t%u\n", (unsigned)randint0(100000));
            textblock_free(tb);
        }
    }
    cleanup_angband();
    return 0;
}
