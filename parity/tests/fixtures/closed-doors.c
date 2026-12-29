#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "generate.h"
#include "init.h"
#include "player.h"
#include "player-birth.h"
#include "trap.h"

static void capture(uint32_t seed, int feature, int active)
{
    struct chunk *live = cave_new(3, 3);
    const struct loc grid = loc(1, 1);
    live->depth = 30;
    player->depth = 30;
    player->upkeep->redraw = 0;
    square_set_feat(live, grid, feature);
    if (active) {
        cave = live;
        player->cave = cave_new(3, 3);
        character_dungeon = true;
    }
    if (active == 2) sqinfo_on(square(live, grid)->info, SQUARE_SEEN);
    state_i = 0;
    Rand_state_init(seed);
    Rand_quick = false;
    place_closed_door(live, grid);
    const struct square *tile = square(live, grid);
    printf("%u\t%d\t%d\t%u\t%d\t%u\t%u\t%u\t", (unsigned)seed, feature, active,
        (unsigned)tile->feat, square_door_power(live, grid),
        player->upkeep->redraw, (unsigned)randint0(100000),
        player->cave ? (unsigned)square(player->cave, grid)->feat : 0);
    for (size_t i = 0; i < SQUARE_SIZE; ++i) printf("%02x", (unsigned)tile->info[i]);
    if (tile->trap) {
        printf("\t%d,%d,", tile->trap->t_idx, tile->trap->power);
        for (size_t i = 0; i < TRF_SIZE; ++i) printf("%02x", (unsigned)tile->trap->flags[i]);
    } else {
        printf("\t-");
    }
    putchar('\n');
    cave_free(live);
    cave = NULL;
    if (active) cave_free(player->cave);
    player->cave = NULL;
    character_dungeon = false;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    player_init(player);
    puts("seed\tinput_feature\tactive\tfeature\tlock\tredraw\tnext_rng\tknown_feature\tflags\ttrap");
    for (uint32_t seed = 1; seed <= 64; ++seed) {
        capture(seed, FEAT_FLOOR, 0);
        capture(seed, FEAT_SECRET, 0);
        capture(seed, FEAT_SECRET, 1);
        capture(seed, FEAT_SECRET, 2);
    }
    cleanup_angband();
    return 0;
}
