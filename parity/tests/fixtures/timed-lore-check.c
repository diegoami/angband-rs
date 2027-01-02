#include "angband.h"
#include "init.h"
#include "player.h"
#include "player-timed.h"

static void capture(int profile, struct player *character)
{
    for (int index = 0; index < TMD_MAX; ++index) {
        printf("%d\t%d\t%d\n", profile, index, player_inc_check(character, index, true));
    }
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    puts("profile\tindex\tallowed");
    for (int profile = 0; profile < 8; ++profile) {
        int16_t timed[TMD_MAX] = { 0 };
        struct player character = { .timed = timed };
        if (profile == 1) {
            of_setall(character.state.flags);
            pf_setall(character.state.pflags);
            for (int i = 0; i < ELEM_MAX; ++i) character.state.el_info[i].res_level = 1;
        }
        if (profile == 2 || profile == 7) of_setall(character.known_state.flags);
        if (profile == 3 || profile == 7) pf_setall(character.known_state.pflags);
        if (profile == 4 || profile == 5 || profile == 7) {
            for (int i = 0; i < ELEM_MAX; ++i) {
                character.known_state.el_info[i].res_level = profile == 5 ? -1 : 1;
            }
        }
        if (profile == 6 || profile == 7) {
            for (int i = 0; i < TMD_MAX; ++i) character.timed[i] = 3;
        }
        capture(profile, &character);
    }
    cleanup_angband();
    return 0;
}
