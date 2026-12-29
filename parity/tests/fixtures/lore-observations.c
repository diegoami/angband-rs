#include "angband.h"
#include "init.h"
#include "mon-lore.h"
#include "mon-spell.h"
#include "monster.h"
#include "player.h"

static void emit_flags(const bitflag *flags, size_t size)
{
    for (size_t i = 0; i < size; ++i) printf("%02x", (unsigned)flags[i]);
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    if (z_info->mon_blows_max > 20 || z_info->lore_cast_threshold == 0) return 2;
    puts("profile\top\tinnate\tspell\tinnate_known\tspell_known\tall_known\tredraw\tflags\tspells");
    for (int profile = 0; profile < 32; ++profile) {
        for (int op = 0; op < 8; ++op) {
            struct monster_blow race_blows[20] = {0};
            struct monster_race race = {
                .ridx = 1, .freq_innate = 10, .freq_spell = 10, .blow = race_blows,
            };
            rf_on(race.flags, RF_OPEN_DOOR);
            rf_on(race.flags, RF_BASH_DOOR);
            rsf_on(race.spell_flags, RSF_BR_FIRE);
            rsf_on(race.spell_flags, RSF_HEAL);
            struct monster monster = { .race = &race };
            if (profile & 1) mflag_on(monster.mflag, MFLAG_VISIBLE);
            if (profile & 8) mflag_on(monster.mflag, MFLAG_CAMOUFLAGE);
            struct player_upkeep upkeep = {
                .monster_race = profile & 2 ? &race : NULL,
                .redraw = 0x80,
            };
            struct player player = { .upkeep = &upkeep };
            struct monster_blow observed[20] = {0};
            bool blow_known[20] = {0};
            struct monster_lore lore = { .blows = observed, .blow_known = blow_known };
            const int count = profile & 16 ? 255 : z_info->lore_cast_threshold - ((profile & 1) == 0);
            lore.cast_innate = count;
            lore.cast_spell = count;
            if (profile & 4) {
                lore.armour_known = lore.drop_known = lore.sleep_known = true;
                lore.innate_freq_known = lore.spell_freq_known = true;
                rf_on(lore.flags, RF_BASH_DOOR);
                if (op != 4 && op != 6) rf_on(lore.flags, RF_OPEN_DOOR);
                if (op != 0 && op != 2) rsf_on(lore.spell_flags, RSF_BR_FIRE);
                if (op != 1 && op != 7) rsf_on(lore.spell_flags, RSF_HEAL);
            }
            if (profile & 8) {
                if (op == 0 || op == 2) rsf_on(lore.spell_flags, RSF_BR_FIRE);
                if (op == 1 || op == 7) rsf_on(lore.spell_flags, RSF_HEAL);
                if (op == 3) rsf_on(lore.spell_flags, RSF_BA_FIRE);
                if (op == 4 || op == 6) rf_on(lore.flags, RF_OPEN_DOOR);
                if (op == 5 || op == 6) rf_on(lore.flags, RF_NEVER_MOVE);
                if (op == 6) rf_on(lore.flags, RF_BASH_DOOR);
            }
            switch (op) {
                case 0: lore_learn_spell(&lore, &player, &race, RSF_BR_FIRE, true); break;
                case 1: lore_learn_spell(&lore, &player, &race, RSF_HEAL, false); break;
                case 2: lore_learn_spell_if_visible(&lore, &player, &monster, RSF_BR_FIRE, true); break;
                case 3: lore_learn_spell_if_visible(&lore, &player, &monster, RSF_BA_FIRE, true); break;
                case 4: lore_learn_flag_if_visible(&lore, &player, &monster, RF_OPEN_DOOR); break;
                case 5: lore_learn_flag_if_visible(&lore, &player, &monster, RF_NEVER_MOVE); break;
                case 6: lore_learn_flags_if_visible(&lore, &player, &monster,
                            RF_OPEN_DOOR, RF_BASH_DOOR, RF_NEVER_MOVE, RF_MAX); break;
                case 7: lore_learn_spell(&lore, &player, &race, RSF_HEAL, true); break;
            }
            printf("%d\t%d\t%u\t%u\t%d\t%d\t%d\t%u\t", profile, op, lore.cast_innate,
                lore.cast_spell, lore.innate_freq_known, lore.spell_freq_known, lore.all_known, upkeep.redraw);
            emit_flags(lore.flags, RF_SIZE);
            putchar('\t');
            emit_flags(lore.spell_flags, RSF_SIZE);
            putchar('\n');
        }
    }
    cleanup_angband();
    return 0;
}
