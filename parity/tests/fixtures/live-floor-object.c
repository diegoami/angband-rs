#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "generate.h"
#include "init.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "obj-util.h"
#include "option.h"
#include "player.h"
#include "z-rand.h"
#include <inttypes.h>

struct placement_case {
    const char *name;
    uint32_t seed;
    int level, depth, tval, mode;
    uint32_t rating;
    bool good, great, artifacts;
};

static unsigned map_events;

static void observe_map(game_event_type event, game_event_data *data, void *user)
{
    ++map_events;
}

static bool run(const struct placement_case *test, bool print)
{
    struct loc grid = loc(2, 2);
    struct object *result;
    int listed = 0, created = 0, next;
    uint32_t rng;
    bool made_artifact;

    z_info->floor_size = test->mode == 5 ? 0 : 2;
    cave = cave_new(5, 5);
    player->cave = cave_new(5, 5);
    cave->depth = test->depth;
    cave->obj_rating = test->rating;
    player->depth = test->depth;
    OPT(player, birth_stacking) = true;
    OPT(player, birth_no_artifacts) = !test->artifacts;
    for (int i = 1; i < z_info->a_max; ++i) mark_artifact_created(&a_info[i], false);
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
    place_object(cave, grid, test->level, test->good, test->great, ORIGIN_RUBBLE, test->tval);
    rng = Rand_value;
    next = randint0(100000);
    result = square_in_bounds(cave, grid) ? square_object(cave, grid) : NULL;
    for (int i = 1; i < cave->obj_max; ++i) if (cave->objects[i]) ++listed;
    for (int i = 1; i < z_info->a_max; ++i) if (is_artifact_created(&a_info[i])) ++created;
    made_artifact = result && result->artifact;
    if (print) {
        printf("%s\t%" PRIu32 "\t%d\t%d\t%d\t%d\t%" PRIu32 "\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%" PRIu32 "\t%d\t%" PRIu32 "\t%d\n",
            test->name, test->seed, test->level, test->depth, test->tval, test->mode,
            test->rating, test->good, test->great, test->artifacts, listed,
            result ? result->kind->kidx : 0, result ? result->number : 0,
            result ? result->oidx : 0, result ? result->origin : 0,
            result ? result->origin_depth : 0, result ? result->grid.x : -1,
            result ? result->grid.y : -1, result ? result->to_h : 0,
            result ? result->to_d : 0, result ? result->to_a : 0,
            made_artifact ? result->artifact->aidx : 0, created, map_events,
            cave->obj_rating, cave->good_item, rng, next);
    }
    cave_free(player->cave);
    player->cave = NULL;
    cave_free(cave);
    cave = NULL;
    return made_artifact;
}

int main(int argc, char **argv)
{
    struct player_class *fixture_class;
    struct placement_case cases[] = {
        { "floor", 7693, 40, 36, TV_POTION, 0, 932, false, false, false },
        { "out-of-bounds", 7693, 40, 36, TV_POTION, 1, 932, false, false, false },
        { "no-floor", 7693, 40, 36, TV_POTION, 2, 932, false, false, false },
        { "trap", 7693, 40, 36, TV_POTION, 3, 932, false, false, false },
        { "existing-item", 7693, 40, 36, TV_POTION, 4, 932, false, false, false },
        { "floor-limit", 7693, 40, 36, TV_POTION, 5, 932, false, false, false },
        { "player-square", 7693, 40, 36, TV_POTION, 6, 932, false, false, false },
        { "good", 66, 75, 58, TV_SWORD, 0, 932, true, false, false },
        { "great", 3053, 95, 300, TV_SWORD, 0, 932, true, true, false },
        { "rating-limit", 3053, 95, 40, TV_SWORD, 0, UINT32_MAX - 2, true, true, false },
        { "missing-kind", 7693, 40, 36, TV_GOLD, 0, 932, false, false, false },
        { "artifact", 1, 70, 60, TV_SWORD, 0, 932, true, true, true },
        { "artifact-floor-limit", 1, 70, 60, TV_SWORD, 5, 932, true, true, true },
    };
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER)) return 2;
    init_angband();
    for (fixture_class = classes; fixture_class; fixture_class = fixture_class->next) {
        if (streq(fixture_class->name, "Warrior")) break;
    }
    if (!fixture_class) return 3;
    player->class = fixture_class;
    event_add_handler(EVENT_MAP, observe_map, NULL);
    for (uint32_t seed = 1; seed <= 1000; ++seed) {
        cases[11].seed = seed;
        if (run(&cases[11], false)) break;
    }
    if (cases[11].seed >= 1000) return 4;
    cases[12].seed = cases[11].seed;
    puts("case\tseed\tlevel\tdepth\ttval\tmode\tinitial_rating\tgood\tgreat\tartifacts\tlisted\tkind\tnumber\tindex\torigin\torigin_depth\tx\ty\tto_h\tto_d\tto_a\tartifact\tcreated\tmap_events\trating\tgood_item\trng\tnext");
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) run(&cases[i], true);
    cleanup_angband();
    return 0;
}
