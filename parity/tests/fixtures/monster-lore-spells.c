#include "angband.h"
#include "init.h"
#include "mon-lore.h"
#include "mon-spell.h"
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
    printf("\t%u\n", (unsigned)randint0(100000));
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    state_i = 0;
    Rand_state_init(0x62fa68efU);
    Rand_quick = false;
    puts("race\tmode\ttext_codepoints\tattrs\tnext_rng");
    for (int i = 1; i < z_info->r_max; ++i) {
        const struct monster_race *race = &r_info[i];
        if (!race->name) continue;
        struct monster_lore lore = *get_lore(race);
        bitflag flags[RF_SIZE];
        rf_copy(flags, race->flags);
        cheat_monster_lore(&lore, race);
        for (int mode = 0; mode < 4; ++mode) {
            state_i = 0;
            Rand_state_init(0x62fa68efU);
            if (mode == 3) {
                for (int spell = rsf_next(lore.spell_flags, FLAG_START); spell;
                     spell = rsf_next(lore.spell_flags, spell + 1)) {
                    if (spell % 2 == 0) rsf_off(lore.spell_flags, spell);
                }
                rf_off(flags, RF_SMART);
            }
            lore.armour_known = mode == 0;
            lore.innate_freq_known = mode == 0;
            lore.spell_freq_known = mode == 0;
            lore.cast_innate = mode == 1;
            lore.cast_spell = mode == 1 || mode == 3;
            textblock *spells = textblock_new();
            lore_append_spells(spells, race, &lore, flags);
            emit(i, mode, spells);
            textblock_free(spells);
        }
    }
    cleanup_angband();
    return 0;
}
