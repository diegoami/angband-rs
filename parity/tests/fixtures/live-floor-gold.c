#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "generate.h"
#include "init.h"
#include "message.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "option.h"
#include "player.h"
#include "z-rand.h"
#include <inttypes.h>

extern struct init_module obj_make_module;

struct placement_case {
    const char *name;
    uint32_t seed;
    int level, mode;
    bool no_selling;
};

static unsigned map_events;

static void observe_map(game_event_type event, game_event_data *data, void *user)
{
    ++map_events;
}

static void run(const struct placement_case *test)
{
    struct player owner = {0};
    struct player_upkeep upkeep = {0};
    struct object learned = {0};
    struct loc grid = loc(2, 2);
    struct object *result;
    int count = 0, next;
    uint32_t rng;

    z_info->floor_size = test->mode == 5 ? 0 : 2;
    cave = cave_new(5, 5);
    cave->depth = 36;
    cave->obj_rating = 932;
    owner.cave = cave_new(5, 5);
    owner.depth = test->mode == 7 ? 0 : 36;
    owner.upkeep = &upkeep;
    owner.obj_k = &learned;
    player = &owner;
    OPT(player, birth_stacking) = true;
    OPT(player, birth_no_selling) = test->no_selling;
    /* player is installed before setting options. */
    messages_init();
    cave->squares[grid.y][grid.x].feat = test->mode == 2 ? FEAT_NONE : FEAT_FLOOR;
    switch (test->mode) {
    case 1: grid.x = -1; break;
    case 3: sqinfo_on(square(cave, grid)->info, SQUARE_TRAP); break;
    case 4: {
        struct object *existing = object_new();
        bool note = true;
        object_prep(existing, &k_info[1], 0, MINIMISE);
        if (!floor_carry(cave, grid, existing, &note)) exit(2);
        break;
    }
    case 6: square_set_mon(cave, grid, -1); break;
    default: break;
    }
    map_events = 0;
    Rand_quick = true;
    Rand_value = test->seed;
    place_gold(cave, grid, test->level, ORIGIN_FLOOR);
    rng = Rand_value;
    next = randint0(100000);
    result = square_in_bounds(cave, grid) ? square_object(cave, grid) : NULL;
    for (int i = 1; i < cave->obj_max; ++i) if (cave->objects[i]) ++count;
    printf("%s\t%" PRIu32 "\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%" PRIu32 "\t%" PRIu32 "\t%d\n",
        test->name, test->seed, test->level, test->mode, test->no_selling, count,
        result ? result->kind->kidx : 0, result ? result->pval : 0,
        result ? result->oidx : 0, result ? result->origin : 0,
        result ? result->origin_depth : 0, result ? result->grid.x : -1,
        result ? result->grid.y : -1, map_events, cave->obj_rating, rng, next);
    cave_free(owner.cave);
    owner.cave = NULL;
    cave_free(cave);
    cave = NULL;
    player = NULL;
    messages_free();
}

int main(void)
{
    struct object_base base = { .max_stack = 99 };
    struct object_kind kinds[] = {
        {0},
        { .name = "Alpha token", .kidx = 1, .tval = TV_GOLD, .sval = 7, .base = &base },
        { .name = "Beta token", .kidx = 2, .tval = TV_GOLD, .sval = 2, .base = &base },
        { .name = "Gamma token", .kidx = 3, .tval = TV_GOLD, .sval = 9, .base = &base },
    };
    struct feature features[FEAT_FLOOR + 1] = { {0} };
    struct angband_constants constants = {
        .max_depth = 100, .max_obj_depth = 100, .k_max = N_ELEMENTS(kinds),
        .floor_size = 2, .ordinary_kind_max = N_ELEMENTS(kinds), .level_monster_max = 8
    };
    const struct placement_case cases[] = {
        { "floor", 7693, 40, 0, false },
        { "out-of-bounds", 7693, 40, 1, false },
        { "no-floor", 7693, 40, 2, false },
        { "trap", 7693, 40, 3, false },
        { "existing-item", 7693, 40, 4, false },
        { "floor-limit", 7693, 40, 5, false },
        { "player-square", 7693, 40, 6, false },
        { "no-selling-town", 7693, 40, 7, true },
        { "no-selling-dungeon", 7693, 40, 0, true },
        { "rare-increase", 66, 100, 0, false },
        { "depth-clamp", 3053, 500, 0, true },
    };
    z_info = &constants;
    k_info = kinds;
    f_info = features;
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_OBJECT);
    obj_make_module.init();
    event_add_handler(EVENT_MAP, observe_map, NULL);
    puts("case\tseed\tlevel\tmode\tno_selling\tcount\tkind\tvalue\tindex\torigin\torigin_depth\tx\ty\tmap_events\trating\trng\tnext");
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) run(&cases[i]);
    obj_make_module.cleanup();
    return 0;
}
