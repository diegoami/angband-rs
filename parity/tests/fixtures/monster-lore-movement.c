#include "angband.h"
#include "init.h"
#include "mon-lore.h"
#include "player.h"
#include "player-birth.h"
#include "z-textblock.h"

static void emit(int race, int mode, textblock *tb)
{
    printf("%d\t%d\t", race, mode);
    const wchar_t *text = textblock_text(tb);
    const uint8_t *attrs = textblock_attrs(tb);
    if (!text[0]) putchar('-');
    for (size_t i = 0; text[i]; ++i) printf("%08x", (unsigned)text[i]);
    putchar('\t');
    if (!text[0]) putchar('-');
    for (size_t i = 0; text[i]; ++i) printf("%02x", (unsigned)attrs[i]);
    putchar('\n');
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    player_init(player);
    const int speeds[] = { 110, 95, 110, 123 };
    const int depths[] = { 0, 0, 32, 90 };
    puts("race\tprofile\ttext_codepoints\tattrs");
    for (int i = 1; i < z_info->r_max; ++i) {
        const struct monster_race *race = &r_info[i];
        if (!race->name) continue;
        for (int profile = 0; profile < 4; ++profile) {
            struct monster_lore lore = *get_lore(race);
            if (profile == 0) {
                cheat_monster_lore(&lore, race);
            } else if (profile == 1) {
                rf_copy(lore.flags, race->flags);
            } else {
                rf_wipe(lore.flags);
                if (profile == 2) {
                    for (int flag = rf_next(race->flags, FLAG_START); flag;
                         flag = rf_next(race->flags, flag + 1)) {
                        if (flag % 2 != 0) rf_on(lore.flags, flag);
                    }
                }
            }
            bitflag known_flags[RF_SIZE];
            monster_flags_known(&lore, race, known_flags);
            player->opts.opt[OPT_effective_speed] = profile != 0;
            player->state.speed = speeds[profile];
            player->max_depth = depths[profile];
            textblock *block = textblock_new();
            lore_append_movement(block, race, &lore, known_flags);
            emit(i, profile, block);
            textblock_free(block);
        }
    }
    cleanup_angband();
    return 0;
}
