#include "angband.h"
#include "cave.h"
#include "init.h"
#include "player.h"
#include "trap.h"
#include "z-rand.h"

/* PINNED_RELOCATION_FALLBACK */

int main(int argc, char **argv)
{
    static struct angband_constants constants = { .level_monster_max = 4, .trap_max = 2 };
    static struct trap_kind trap_kinds[2] = { [1] = { .tidx = 1, .name = "web", .desc = "web" } };
    static struct feature features[FEAT_MAX];
    struct player p = {0};
    struct chunk *c;
    struct square *floor;
    unsigned int seed;
    int i, fallback_x = 0, fallback_y = 0;

    if (argc != 2) return 1;
    seed = (unsigned int)atoi(argv[1]);
    z_info = &constants;
    trap_info = trap_kinds;
    f_info = features;
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_FLOOR);
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_PASSABLE);
    c = cave_new(5, 5);
    floor = &c->squares[2][2];
    floor->feat = FEAT_FLOOR;
    if (seed == 0) {
        p.grid = loc(2, 2);
    } else {
        sqinfo_on(floor->info, SQUARE_VAULT);
        Rand_quick = true;
        Rand_value = seed;
        for (i = 0; i < 1000; ++i) {
            (void)randint0(c->width - 1);
            (void)randint0(c->height - 1);
        }
        fallback_x = randint0(c->width - 1) + 1;
        fallback_y = randint0(c->height - 1) + 1;
        Rand_value = seed;
    }
    printf("%u\t%d\t%d\t", seed, fallback_x, fallback_y);
    fflush(stdout);
    sanitize_player_loc(c, &p);
    printf("returned\t%d\t%d\n", p.grid.x, p.grid.y);
    cave_free(c);
    return 0;
}
