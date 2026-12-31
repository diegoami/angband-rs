#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "obj-curse.h"
#include "obj-util.h"
#include "player.h"
#include "wizard.h"
#include "z-rand.h"

static void seed_complex_rng(void)
{
    state_i = 0;
    Rand_value = 0x5a17;
    Rand_state_init(0x5a17);
    Rand_quick = false;
}

static bool change_food(const char *original, const char *name, int level)
{
    for (int i = 1; i < z_info->k_max; ++i) {
        struct object_kind *kind = &k_info[i];
        if (kind->tval == TV_FOOD && streq(kind->name, original)) {
            string_free(kind->name);
            kind->name = string_make(name);
            kind->cost = 11;
            kind->level = level;
            if (streq(original, "& Apple~")) {
                int curse = lookup_curse("teleportation");
                if (!curse || kind->curses) return false;
                /* Force preparations during sorting to draw curse timeouts. */
                kind->curses = mem_zalloc(z_info->curse_max * sizeof(*kind->curses));
                kind->curses[curse] = 15;
            }
            return true;
        }
    }
    return false;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();
    struct player_class *fixture_class = classes;
    while (fixture_class && !streq(fixture_class->name, "Warrior")) {
        fixture_class = fixture_class->next;
    }
    if (!fixture_class) return 2;
    player->class = fixture_class;
    seed_complex_rng();
    seed_flavor = 0x5eed;
    flavor_init();
    flavor_set_all_aware();
    seed_randart = 0;
    spoil_obj_desc("objects.txt");
    printf("stock-next-rng\t%d\n", randint0(1000000));

    /* Tie by cost and level, then a later level at the same cost. */
    if (!change_food("& Hard Biscuit~", "& Zèbre~", 7) ||
        !change_food("& Apple~", "& Éclair~", 2) ||
        !change_food("& Handful~ of Dried Fruits",
            "& Épice~ de la forêt ancienne aux lumières dorées très longues", 2))
        return 3;
    seed_complex_rng();
    spoil_obj_desc("control.txt");
    printf("control-next-rng\t%d\n", randint0(1000000));
    cleanup_angband();
    return 0;
}
