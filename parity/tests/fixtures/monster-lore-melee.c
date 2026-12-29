#include "angband.h"
#include "init.h"
#include "mon-lore.h"
#include "object.h"
#include "player.h"
#include "player-birth.h"
#include "z-rand.h"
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
    printf("\t%u\n", (unsigned)randint0(100000));
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    player_init(player);
    struct object food = { .tval = TV_FOOD };
    struct object wand = { .tval = TV_WAND, .pval = 4 };
    struct object light = { .tval = TV_LIGHT };
    struct equip_slot slot = { .name = "light", .obj = &light };
    struct object *pack[64] = {0};
    if (z_info->pack_size > (int)N_ELEMENTS(pack)) return 2;
    struct object **native_pack = player->upkeep->inven;
    player->upkeep->inven = pack;
    player->body.slots = &slot;
    player->body.count = 1;
    const int armor[] = { 2, 50, 88, 0 };
    if (z_info->mon_blows_max > 20) return 3;
    puts("race\tprofile\ttext_codepoints\tattrs\tnext_rng");
    for (int i = 1; i < z_info->r_max; ++i) {
        const struct monster_race *race = &r_info[i];
        if (!race->name) continue;
        struct monster_lore lore = *get_lore(race);
        bool full[20] = {0};
        lore.blow_known = full;
        cheat_monster_lore(&lore, race);
        for (int mode = 0; mode < 4; ++mode) {
            memset(&player->known_state, 0, sizeof(player->known_state));
            player->state.ac = armor[mode];
            player->state.to_a = mode == 2 ? 11 : 0;
            player->lev = mode == 2 ? 50 : 1;
            player->known_state.stat_ind[STAT_DEX] = mode == 2 ? 37 : 15;
            for (int e = 0; e < ELEM_MAX; ++e) {
                player->known_state.el_info[e].res_level = mode == 2 ? (e < 2 ? 3 : 1) : 0;
            }
            if (mode == 2) of_setall(player->known_state.flags);
            pack[0] = mode == 0 ? &food : NULL;
            pack[1] = mode == 1 ? &wand : NULL;
            light.timeout = mode == 0 || mode == 1 ? 5000 : 0;
            bool seen[20] = {0};
            for (int j = 0; j < z_info->mon_blows_max; ++j)
                seen[j] = full[j] && (mode == 0 || mode == 2 || (mode == 1 && j == 0));
            lore.blow_known = seen;
            state_i = 0;
            Rand_state_init(0xa6e03d15U);
            Rand_quick = false;
            textblock *block = textblock_new();
            bitflag known_flags[RF_SIZE];
            rf_copy(known_flags, race->flags);
            lore_append_attack(block, race, &lore, known_flags);
            emit(i, mode, block);
            textblock_free(block);
        }
    }
    player->body.slots = NULL;
    player->body.count = 0;
    player->upkeep->inven = native_pack;
    cleanup_angband();
    return 0;
}
