#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "player.h"
#include "player-birth.h"
#include "player-quest.h"
#include "trap.h"

static void capture(uint32_t seed, int mode, int feat, int depth, int level,
        bool persist, bool quest, bool arena, int active)
{
    if (depth < 0) depth = z_info->max_depth - 1;
    state_i = 0;
    Rand_state_init(seed);
    Rand_quick = false;
    player_quests_reset(player);
    if (quest) player->quests[0].level = depth;
    player->depth = depth;
    player->opts.opt[OPT_birth_levels_persist] = persist;
    player->upkeep->arena_level = arena;
    player->upkeep->redraw = 0;
    struct chunk *chunk = cave_new(3, 3);
    chunk->depth = depth;
    struct loc grid = loc(1, 1);
    square_set_feat(chunk, grid, feat);
    if (active) {
        cave = chunk;
        player->cave = cave_new(3, 3);
        character_dungeon = true;
    }
    if (active == 2) sqinfo_on(square(chunk, grid)->info, SQUARE_SEEN);
    int lock = lookup_trap("door lock")->tidx;
    if (mode == 3 || mode == 4) {
        if (mode == 4) {
            place_trap(chunk, grid, lock, 0);
            place_trap(chunk, grid, lock, 0);
        }
        square_set_door_lock(chunk, grid, level);
    } else {
        int index = 0;
        if (mode == 1) index = lookup_trap("trap door")->tidx;
        if (mode == 2) index = lookup_trap("glyph of warding")->tidx;
        if (mode == 6) index = z_info->trap_max;
        place_trap(chunk, grid, index, level);
        if (mode == 5) place_trap(chunk, grid, 0, level);
    }
    const struct square *tile = square(chunk, grid);
    printf("%u\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%u\t", (unsigned)seed,
        mode, feat, depth, level, persist, quest, arena, active,
        player->upkeep->redraw, (unsigned)randint0(100000));
    for (size_t i = 0; i < SQUARE_SIZE; ++i) printf("%02x", (unsigned)tile->info[i]);
    putchar('\t');
    if (!tile->trap) putchar('-');
    for (const struct trap *trap = tile->trap; trap; trap = trap->next) {
        printf("%u,%u,%u,", (unsigned)trap->t_idx, (unsigned)trap->power, (unsigned)trap->timeout);
        for (size_t i = 0; i < TRF_SIZE; ++i) printf("%02x", (unsigned)trap->flags[i]);
        if (trap->next) putchar(';');
    }
    putchar('\n');
    cave_free(chunk);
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
    puts("seed\tmode\tfeat\tdepth\tlevel\tpersist\tquest\tarena\tactive\tredraw\tnext_rng\tflags\ttraps");
    const uint32_t seeds[] = { 1, 17, 101, 2026, 65535 };
    const int cases[][8] = {
        { 0, FEAT_FLOOR, 0, 0, 0, 0, 0, 0 },
        { 0, FEAT_FLOOR, 1, 1, 0, 0, 0, 0 },
        { 0, FEAT_FLOOR, 20, 20, 0, 0, 0, 0 },
        { 0, FEAT_FLOOR, 50, 50, 0, 0, 0, 0 },
        { 0, FEAT_FLOOR, 50, 50, 1, 0, 0, 0 },
        { 0, FEAT_FLOOR, 50, 50, 0, 1, 0, 0 },
        { 0, FEAT_FLOOR, -1, 100, 0, 0, 0, 0 },
        { 0, FEAT_FLOOR, 20, 20, 0, 0, 1, 0 },
        { 0, FEAT_CLOSED, 20, 20, 0, 0, 0, 0 },
        { 0, FEAT_PERM, 20, 20, 0, 0, 0, 0 },
        { 1, FEAT_FLOOR, 20, 20, 0, 0, 1, 0 },
        { 1, FEAT_FLOOR, 20, 20, 0, 0, 0, 1 },
        { 2, FEAT_FLOOR, 0, 0, 0, 0, 0, 1 },
        { 3, FEAT_FLOOR, 0, 7, 0, 0, 0, 0 },
        { 3, FEAT_CLOSED, 0, 7, 0, 0, 0, 2 },
        { 4, FEAT_CLOSED, 0, 275, 0, 0, 0, 0 },
        { 5, FEAT_FLOOR, 20, 20, 0, 0, 0, 0 },
        { 6, FEAT_FLOOR, 20, 20, 0, 0, 0, 2 },
    };
    for (size_t s = 0; s < N_ELEMENTS(seeds); ++s) {
        for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
            const int *c = cases[i];
            capture(seeds[s], c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]);
        }
    }
    cleanup_angband();
    return 0;
}
