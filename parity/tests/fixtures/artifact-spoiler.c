#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "obj-util.h"
#include "player.h"
#include "wizard.h"
#include "z-rand.h"

int main(int argc, char **argv)
{
    if (argc != 3) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();
    struct player_class *fixture_class = classes;
    while (fixture_class && !streq(fixture_class->name, "Warrior")) {
        fixture_class = fixture_class->next;
    }
    if (!fixture_class) return 2;
    player->class = fixture_class;
    state_i = 0;
    Rand_value = 0x5a17;
    Rand_state_init(0x5a17);
    Rand_quick = false;
    seed_flavor = 0x5eed;
    flavor_init();
    flavor_set_all_aware();
    const bool random_metadata = !streq(argv[2], "stock");
    seed_randart = random_metadata ? 54723 : 0;
    spoil_obj_desc("objects.txt");
    OPT(player, birth_randarts) = random_metadata;
    if (streq(argv[2], "randart-null-text")) {
        if (!strstr(a_info[4].name, "Angrist")) return 3;
        string_free(a_info[4].text);
        a_info[4].text = NULL;
    }
    spoil_artifact("artifacts.txt");
    printf("next_draw\t%d\n", randint0(1000000));
    cleanup_angband();
    return 0;
}
