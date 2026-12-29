#include "angband.h"
#include "init.h"
#include "mon-lore.h"
#include "object.h"
#include "player.h"
#include "z-textblock.h"

static void emit(int race, int mode, textblock *tb)
{
    const wchar_t *text = textblock_text(tb);
    const uint8_t *attrs = textblock_attrs(tb);
    printf("%d\t%d\t", race, mode);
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
    const int skill[] = { 0, 25, 50, 95 };
    const int to_hit[] = { 0, -4, 5, 11 };
    puts("race\tprofile\ttext_codepoints\tattrs");
    for (int i = 1; i < z_info->r_max; ++i) {
        const struct monster_race *race = &r_info[i];
        if (!race->name) continue;
        struct monster_lore lore = {0};
        for (int mode = 0; mode < 4; ++mode) {
            struct object sword = { .to_h = mode == 2 ? 6 : -5 };
            struct equip_slot slot = { .name = "weapon", .obj = mode >= 2 ? &sword : NULL };
            player->body.count = 1;
            player->body.slots = &slot;
            player->state.skills[SKILL_TO_HIT_MELEE] = skill[mode];
            player->state.to_h = to_hit[mode];
            player->state.bless_wield = mode == 2;
            lore.armour_known = mode != 0;
            bitflag known_flags[RF_SIZE];
            rf_copy(known_flags, race->flags);
            if (mode == 3) rf_off(known_flags, RF_UNIQUE);
            textblock *block = textblock_new();
            lore_append_toughness(block, race, &lore, known_flags);
            emit(i, mode, block);
            textblock_free(block);
            player->body.count = 0;
            player->body.slots = NULL;
        }
    }
    cleanup_angband();
    return 0;
}
