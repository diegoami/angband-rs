#include "angband.h"
#include "effects.h"
#include "init.h"
#include "mon-lore.h"
#include "mon-spell.h"
#include "player.h"
#include "player-timed.h"
#include "project.h"

/* CAPTURED_SPELL_COLOR */

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    for (int profile = 0; profile < 6; ++profile) {
        memset(&player->known_state, 0, sizeof(player->known_state));
        if (profile == 1) player->known_state.skills[SKILL_SAVE] = 100;
        if (profile == 2 || profile == 3) {
            for (int i = 0; i < ELEM_MAX; ++i) {
                player->known_state.el_info[i].res_level = profile == 2 ? 1 : 3;
            }
        }
        if (profile == 3) of_setall(player->known_state.flags);
        if (profile >= 4) of_on(player->known_state.flags, OF_PROT_STUN);
        if (profile == 5) of_on(player->known_state.flags, OF_PROT_CONF);
        for (int i = 1; i < z_info->r_max; ++i) {
            const struct monster_race *race = &r_info[i];
            if (!race->name) continue;
            for (int spell = rsf_next(race->spell_flags, FLAG_START); spell;
                    spell = rsf_next(race->spell_flags, spell + 1)) {
                printf("%d\t%d\t%d\t%d\n", profile, i, spell, spell_color(player, race, spell));
            }
        }
    }
    cleanup_angband();
    return 0;
}
