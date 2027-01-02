/* Compare map lighting modes with synthetic terrain and floor items. */
#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "object.h"
#include "obj-pile.h"
#include "player-timed.h"
#include "trap.h"

static void run(bool glow, bool full)
{
    const int size = 6;
    struct feature terrain[FEAT_MAX] = { 0 };
    struct object_base base = { .max_stack = 8 };
    struct object_kind kinds[] = {
        { 0 },
        { .kidx = 1, .tval = 0, .sval = 1, .name = "<unknown item>", .base = &base },
        { .kidx = 2, .tval = TV_LIGHT, .sval = 1, .name = "& Test light~", .base = &base, .aware = true },
    };
    struct player_upkeep upkeep = { 0 };
    struct object learned = { 0 };
    int16_t timed[TMD_MAX] = { 0 };
    struct chunk *live = cave_new(size, size), *memory = cave_new(size, size);
    struct player actor = { .grid = { .x = 1, .y = 1 }, .cave = memory,
        .obj_k = &learned, .upkeep = &upkeep, .timed = timed };
    f_info = terrain;
    k_info = kinds;
    unknown_item_kind = &kinds[1];
    cave = live;
    player = &actor;
    flag_on(terrain[FEAT_FLOOR].flags, TF_SIZE, TF_FLOOR);
    flag_on(terrain[FEAT_GRANITE].flags, TF_SIZE, TF_ROCK);
    for (int y = 0; y < size; ++y) {
        for (int x = 0; x < size; ++x) {
            struct square *tile = &live->squares[y][x];
            tile->feat = FEAT_GRANITE;
            if (!glow) sqinfo_on(tile->info, SQUARE_GLOW);
        }
    }
    live->squares[1][1].feat = FEAT_FLOOR;
    live->squares[1][2].feat = FEAT_FLOOR;
    live->squares[3][3].feat = FEAT_FLOOR;
    live->squares[3][4].feat = FEAT_MORE;
    struct trap trap = { 0 };
    trf_on(trap.flags, TRF_VISIBLE);
    live->squares[1][2].trap = &trap;
    memory->squares[4][1].feat = FEAT_FLOOR;
    memory->squares[1][4].feat = FEAT_FLOOR;
    sqinfo_on(live->squares[1][4].info, SQUARE_MARK);

    struct object *item = object_new();
    *item = (struct object) { .oidx = 1, .kind = &kinds[2], .number = 2,
        .grid = { .x = 3, .y = 3 }, .tval = TV_LIGHT, .sval = 1 };
    live->objects[1] = item;
    live->squares[3][3].obj = item;

    if (glow) wiz_light(live, &actor, full);
    else wiz_dark(live, &actor, full);

    const struct object *known = square_object(memory, loc(3, 3));
    printf("%d\t%d\t", glow, full);
    for (int y = 0; y < size; ++y) {
        for (int x = 0; x < size; ++x) {
            const struct square *tile = &live->squares[y][x];
            printf("%02x%d%d", memory->squares[y][x].feat,
                sqinfo_has(tile->info, SQUARE_GLOW), sqinfo_has(tile->info, SQUARE_MARK));
        }
    }
    printf("\t%d\t%d\t%d\t%d\t%lu\t%lu\n", known != NULL,
        known ? known->kind->kidx : 0, known ? known->number : 0,
        known ? known->sval : 0, (unsigned long)upkeep.update, (unsigned long)upkeep.redraw);
    live->squares[1][2].trap = NULL;
    cave = NULL;
    player = NULL;
    cave_free(live);
    cave_free(memory);
}

int main(void)
{
    struct angband_constants constants = { .k_max = 3, .ordinary_kind_max = 3, .level_monster_max = 1 };
    z_info = &constants;
    puts("glow\tfull\tcells\tknown\tkind\tcount\tsval\tupdate\tredraw");
    for (int glow = 0; glow <= 1; ++glow)
        for (int full = 0; full <= 1; ++full)
            run(glow, full);
    return 0;
}
