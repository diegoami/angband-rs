#include "angband.h"
#include "init.h"
#include "player.h"
#include "mon-lore.h"
#include "z-textblock.h"
#include <locale.h>
#include "ui-mon-lore.h"
#include "ui-prefs.h"
#include "ui-term.h"

static void emit(int race, int mode, textblock *tb)
{
    const wchar_t *text = textblock_text(tb);
    const uint8_t *attrs = textblock_attrs(tb);
    printf("%d\t%d\t", race, mode);
    for (size_t i = 0; text[i]; ++i) printf("%08x", (unsigned)text[i]);
    putchar('\t');
    for (size_t i = 0; text[i]; ++i) printf("%02x", (unsigned)attrs[i]);
    putchar('\n');
}

static void capture(void)
{
    puts("race\tprofile\ttext_codepoints\tattrs");
    for (int i = 1; i < z_info->r_max; ++i) {
        const struct monster_race *race = &r_info[i];
        if (!race->name) continue;
        for (int mode = 0; mode < 4; ++mode) {
            tile_width = mode == 3 ? 2 : 1;
            tile_height = 1;
            player->opts.opt[OPT_purple_uniques] = mode != 0;
            monster_x_attr[i] = mode == 2 ? 128 + (i % 16) : race->d_attr;
            monster_x_char[i] = mode > 1 ? L'Ω' : race->d_char;
            textblock *block = textblock_new();
            lore_title(block, race);
            emit(i, mode, block);
            textblock_free(block);
        }
    }
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    if (!setlocale(LC_CTYPE, "C.UTF-8")) return 2;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    if (!monster_x_attr) monster_x_attr = mem_zalloc(z_info->r_max * sizeof(*monster_x_attr));
    if (!monster_x_char) monster_x_char = mem_zalloc(z_info->r_max * sizeof(*monster_x_char));
    capture();
    cleanup_angband();
    return 0;
}
