#include "mon-lore.h"
#include "z-textblock.h"
#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "mon-make.h"
#include "obj-gear.h"
#include "obj-knowledge.h"
#include "player-birth.h"
#include "player-calcs.h"
#include "player-history.h"
#include "player-timed.h"
#include "z-rand.h"


#include "ui-mon-lore.h"
#include "ui-prefs.h"
#include "ui-term.h"
#include <locale.h>

static void emit(int race, int mode, textblock *tb)
{
    const wchar_t *text = textblock_text(tb);
    const uint8_t *attrs = textblock_attrs(tb);
    printf("%d\t%d\t", race, mode);
    for (size_t i = 0; text[i]; ++i) printf("%08x", (unsigned)text[i]);
    putchar('\t');
    for (size_t i = 0; text[i]; ++i) printf("%02x", (unsigned)attrs[i]);
    printf("\t%u\n", (unsigned)randint0(100000));
}

static void capture(void)
{
    puts("race\tprofile\ttext_codepoints\tattrs\tnext_rng");
    for (int i = 1; i < z_info->r_max; ++i) {
        const struct monster_race *race = &r_info[i];
        if (!race->name) continue;
        struct monster_lore lore = *get_lore(race);
        bool original_blows[20];
        if (z_info->mon_blows_max > (int)N_ELEMENTS(original_blows)) quit("too many blows");
        for (int j = 0; j < z_info->mon_blows_max; ++j) original_blows[j] = lore.blow_known[j];
        for (int mode = 0; mode < 4; ++mode) {
            state_i = 0;
            Rand_state_init(0x93f1ba2cU);
            tile_width = mode == 3 ? 2 : 1;
            tile_height = 1;
            player->opts.opt[OPT_purple_uniques] = mode != 0;
            player->opts.opt[OPT_effective_speed] = mode == 3;
            monster_x_attr[i] = mode == 2 ? 128 + (i % 16) : race->d_attr;
            monster_x_char[i] = mode > 1 ? L'Ω' : race->d_char;
            if (mode == 3) cheat_monster_lore(&lore, race);
            textblock *block = textblock_new();
            lore_description(block, race, &lore, mode == 0);
            emit(i, mode, block);
            textblock_free(block);
            for (int j = 0; j < z_info->mon_blows_max; ++j) lore.blow_known[j] = original_blows[j];
        }
    }
}

int main(int argc, char **argv) {
    if (argc != 2) return 1;
    if (!setlocale(LC_CTYPE, "C.UTF-8")) return 4;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();
    const struct player_race *race = player_id2race(0);
    const struct player_class *cls = player_id2class(0);
    if (!race || !cls) return 2;
    player_init(player);
    character_generated = false;
    options_init_defaults(&player->opts);
    player->opts.opt[OPT_birth_randarts] = false;
    player->opts.opt[OPT_birth_start_kit] = true;
    player->opts.opt[OPT_birth_know_runes] = false;
    player->opts.opt[OPT_birth_know_flavors] = false;
    seed_randart = 0;
    Rand_value = 0;
    state_i = 0;
    Rand_state_init(17);
    Rand_quick = false;
    if (!player_make_simple(race->name, cls->name, "M6Fixture")) return 3;
    if (!monster_x_attr) monster_x_attr = mem_zalloc(z_info->r_max * sizeof(*monster_x_attr));
    if (!monster_x_char) monster_x_char = mem_zalloc(z_info->r_max * sizeof(*monster_x_char));
    capture();
    cleanup_angband();
    return 0;
}
