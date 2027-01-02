#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "generate.h"
#include "init.h"

static struct chunk *saved_level(const char *name, int feature, struct loc grid)
{
    struct chunk *chunk = cave_new(7, 7);
    chunk->name = string_make(name);
    chunk->join = mem_zalloc(sizeof(*chunk->join));
    chunk->join->grid = grid;
    chunk->join->feat = feature;
    chunk_list_add(chunk);
    return chunk;
}

static void capture(uint32_t seed, int mode)
{
    struct level *stock = world;
    world = NULL;
    const struct loc grid = loc(3, 3);
    const struct loc offset = loc(3, 4);
    int depth = mode == 1 ? 0 : mode == 2 ? z_info->max_depth - 1 : 10;
    bool persist = mode >= 6;
    bool quest = mode == 4 || mode == 5;
    bool forced = mode == 3 || mode == 5;
    struct level upper = { .depth = 8, .name = "above" };
    struct level lower = { .depth = 12, .name = "below" };
    const bool above = mode == 6 || mode == 8 || mode == 9 || mode >= 11;
    const bool below = mode == 7 || mode == 8 || (mode >= 10 && mode <= 12);
    if (mode == 6 || mode == 8) upper.depth = 9;
    if (mode == 7 || mode == 8) lower.depth = 11;
    if (below) world = &lower;
    if (above) {
        upper.next = world;
        world = &upper;
    }
    struct chunk *saved_above = NULL;
    struct chunk *saved_below = NULL;
    if (above && upper.depth == 8 && mode != 13) {
        saved_above = saved_level(upper.name, mode == 14 ? FEAT_LESS : FEAT_MORE,
            mode == 12 ? offset : grid);
    }
    if (below && lower.depth == 12) {
        saved_below = saved_level(lower.name, FEAT_LESS, mode == 12 ? offset : grid);
    }
    state_i = 0;
    Rand_state_init(seed);
    Rand_quick = false;
    const int feature = random_staircase_terrain(depth, persist, quest, forced, grid);
    printf("%u\t%d\t%d\t%d\t%d\t%d\t%d\t%u\n", (unsigned)seed, mode, depth,
        persist, quest, forced, feature, (unsigned)randint0(100000));
    if (saved_above) {
        if (!chunk_list_remove(upper.name)) quit("missing upper chunk");
        cave_free(saved_above);
    }
    if (saved_below) {
        if (!chunk_list_remove(lower.name)) quit("missing lower chunk");
        cave_free(saved_below);
    }
    world = stock;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    puts("seed\tmode\tdepth\tpersist\tquest\tforced\tfeature\tnext_rng");
    const uint32_t seeds[] = { 1, 17, 101, 2026, 65535 };
    for (size_t s = 0; s < N_ELEMENTS(seeds); ++s) {
        for (int mode = 0; mode < 15; ++mode) capture(seeds[s], mode);
    }
    cleanup_angband();
    return 0;
}
