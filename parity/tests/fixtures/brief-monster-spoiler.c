#include "angband.h"
#include "init.h"
#include "monster.h"
#include "wizard.h"
#include "z-color.h"
#include "z-file.h"
#include <locale.h>

int main(int argc, char **argv)
{
    if (argc != 2 || !setlocale(LC_CTYPE, "C.UTF-8")) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER)) return 2;

    struct angband_constants constants = { .r_max = 8 };
    struct monster_race catalog[8] = {
        { .name = "Excluded first record" },
        { .name = "Prism", .level = 12, .rarity = 6, .speed = 108, .avg_hp = 25,
            .ac = 18, .mexp = 600, .d_attr = COLOUR_BLUE, .d_char = L'P' },
        { .name = "Mélange", .level = 1, .rarity = 2, .speed = 110, .avg_hp = 7,
            .ac = 5, .mexp = 4, .d_attr = COLOUR_RED },
        { .level = 0 },
        { .name = "Trellis", .level = 12, .rarity = 4, .speed = 123, .avg_hp = 140,
            .ac = 55, .mexp = 400, .d_attr = COLOUR_L_RED, .d_char = L'T' },
        { .name = "Écho d'une clairière aux mille lumières hautes", .level = 2, .rarity = 3,
            .speed = 110, .avg_hp = 11, .ac = 9, .mexp = 30, .d_attr = COLOUR_GREEN, .d_char = L'Ω' },
        { .name = "Pebble", .level = 4, .rarity = 1, .speed = 105, .avg_hp = 80,
            .ac = 34, .mexp = 9, .d_attr = COLOUR_SLATE, .d_char = (wchar_t)0xd800 },
        { .name = "Excluded final record" },
    };
    z_info = &constants;
    r_info = catalog;
    for (size_t i = 0; i < constants.r_max; ++i) catalog[i].ridx = (unsigned)i;
    rf_on(catalog[1].flags, RF_UNIQUE);
    rf_on(catalog[5].flags, RF_QUESTOR);
    rf_on(catalog[5].flags, RF_UNIQUE);

    const char *name = "synthetic-monsters.txt";
    spoil_mon_desc(name);

    char path[1024];
    path_build(path, sizeof(path), ANGBAND_DIR_USER, name);
    FILE *target = fopen(path, "rb");
    if (!target) return 3;
    int byte;
    while ((byte = fgetc(target)) != EOF) putchar(byte);
    return ferror(target) || fclose(target);
}
