/* Exercise item scans using synthetic actual, remembered and carried items. */
#include <inttypes.h>
#include <stdio.h>
#include <string.h>

#include "angband.h"
#include "cave.h"
#include "game-input.h"
#include "init.h"
#include "obj-pile.h"
#include "obj-tval.h"
#include "player-timed.h"

enum { OUTPUT = 9, SLOTS = 9, SEED = 321 };
enum { ALL = USE_INVEN | USE_EQUIP | USE_QUIVER | USE_FLOOR };
static const object_floor_t visible = OFLOOR_TEST | OFLOOR_SENSE | OFLOOR_VISIBLE;

struct fixture {
    struct object actual[SLOTS], memory[SLOTS], gear[7];
    struct object *actual_slots[SLOTS], *memory_slots[SLOTS], *inven[5], *quiver[3];
    struct square actual_grid[4][4], memory_grid[4][4];
    struct square *actual_rows[4], *memory_rows[4];
    bitflag actual_info[SQUARE_SIZE];
    struct chunk actual_chunk, memory_chunk;
    struct equip_slot body[2];
    struct player_upkeep upkeep;
    struct player actor;
    int16_t timed[TMD_MAX];
};

static struct angband_constants constants;
static struct object_kind kinds[5];
static struct feature features[FEAT_FLOOR + 1];
static struct object sentinel = { .number = 99 };
static unsigned int test_calls;

static struct object object(int kind, int tag, struct loc grid)
{
    return (struct object){ .kind = &kinds[kind], .tval = kinds[kind].tval, .oidx = tag, .number = tag, .grid = grid };
}

static void setup(struct fixture *f, const int *order)
{
    struct loc grid = loc(1, 1);
    int id, row;
    memset(f, 0, sizeof(*f));
    for (row = 0; row < 4; ++row) {
        f->actual_rows[row] = f->actual_grid[row];
        f->memory_rows[row] = f->memory_grid[row];
    }
    f->actual_chunk = (struct chunk){ .width = 4, .height = 4, .squares = f->actual_rows,
        .mon_max = 1, .objects = f->actual_slots, .obj_max = SLOTS - 1 };
    f->memory_chunk = (struct chunk){ .width = 4, .height = 4, .squares = f->memory_rows,
        .mon_max = 1, .objects = f->memory_slots, .obj_max = SLOTS - 1 };

    f->actual_grid[1][1].feat = FEAT_FLOOR;
    f->actual_grid[1][1].info = f->actual_info;
    sqinfo_on(f->actual_info, SQUARE_SEEN);
    for (id = 1; id <= 5; ++id) {
        f->actual[id] = object(id == 1 ? 1 : 2, id, grid);
        f->actual_slots[id] = &f->actual[id];
        pile_insert_end(&f->actual_grid[1][1].obj, &f->actual[id]);
    }
    f->actual[6] = object(2, 6, loc(0, 0));
    f->actual_slots[6] = &f->actual[6];
    f->actual[8] = object(2, 8, loc(2, 1));
    f->actual_slots[8] = &f->actual[8];
    f->actual_grid[1][2].obj = &f->actual[8];

    for (; *order; ++order) {
        id = *order;
        f->memory[id] = object(id == 1 ? 4 : (id == 4 ? 3 : 2), id, grid);
        if (id == 3) f->memory[id].notice = OBJ_NOTICE_IGNORE;
        if (id == 6) f->memory[id].notice = OBJ_NOTICE_IMAGINED;
        f->memory_slots[id] = &f->memory[id];
        if (f->actual_slots[id]) f->actual[id].known = &f->memory[id];
        pile_insert_end(&f->memory_grid[1][1].obj, &f->memory[id]);
    }

    f->upkeep = (struct player_upkeep){ .inven = f->inven, .quiver = f->quiver };
    f->body[0].obj = &f->gear[4];
    f->actor = (struct player){ .grid = grid, .cave = &f->memory_chunk, .upkeep = &f->upkeep,
        .body = { .slots = f->body, .count = 2 }, .timed = f->timed };
    f->timed[TMD_IMAGE] = 1;

    for (id = 1; id <= 6; ++id) {
        f->gear[id] = object(id == 2 ? 1 : 2, 10 + id, loc(0, 0));
        f->gear[id].oidx = 0;
        if (id != 6) pile_insert_end(&f->actor.gear, &f->gear[id]);
    }
    f->inven[0] = &f->gear[1];
    f->inven[2] = &f->gear[2];
    f->inven[3] = &f->gear[3];
    f->inven[4] = &f->gear[6];
    f->quiver[0] = &f->gear[5];
    f->quiver[1] = &f->gear[1];
    f->quiver[2] = &f->gear[6];
    constants.pack_size = 4;
    constants.quiver_size = 2;
    constants.floor_size = 5;

    cave = &f->actual_chunk;
    player = &f->actor;
    Rand_quick = true;
    Rand_value = SEED;
    test_calls = 0;
}

static bool filter(const struct object *obj)
{
    ++test_calls;
    return obj->number >= 4;
}

static bool accept(const struct object *obj)
{
    (void)obj;
    ++test_calls;
    return true;
}

static void fill_sentinels(struct object **results)
{
    int i;
    for (i = 0; i < OUTPUT; ++i) results[i] = &sentinel;
}

static void report(const struct fixture *f, const char *label, int count, struct object **results)
{
    int i;
    printf("item-scan %s %d %u %" PRIu32 " %d [", label, count, test_calls, Rand_value, f->memory_grid[1][1].feat);
    for (i = 0; i < OUTPUT; ++i) printf("%s%d", i ? ", " : "", results[i] ? results[i]->number : -1);
    printf("]\n");
}

static void floor_case(const char *label, const int *order, object_floor_t mode, int max,
                       struct loc grid, item_tester tester)
{
    struct fixture f;
    struct object *results[OUTPUT];
    setup(&f, order);
    f.actor.grid = grid;
    fill_sentinels(results);
    report(&f, label, scan_floor(results, max, &f.actor, mode, tester), results);
    cave = NULL;
    player = NULL;
}

static void distant_case(const char *label, const int *order, bool unignoring, int max,
                         struct loc grid)
{
    struct fixture f;
    struct object *results[OUTPUT];
    setup(&f, order);
    f.actor.unignoring = unignoring;
    fill_sentinels(results);
    report(&f, label, scan_distant_floor(results, max, &f.actor, grid), results);
    cave = NULL;
    player = NULL;
}

static void combined_case(const char *label, int mode, size_t max, int floor_max)
{
    struct fixture f;
    struct object *results[OUTPUT];
    setup(&f, (int[]){ 4, 3, 1, 0 });
    constants.floor_size = floor_max;
    fill_sentinels(results);
    report(&f, label, scan_items(results, max, &f.actor, mode, accept), results);
    cave = NULL;
    player = NULL;
}

static void availability(void)
{
    struct fixture f;
    setup(&f, (int[]){ 3, 6, 0 });
    printf("item-scan available-gear %d\n", item_is_available(&f.gear[3]));
    printf("item-scan available-unlinked-gear %d\n", item_is_available(&f.gear[6]));
    printf("item-scan available-floor %d\n", item_is_available(&f.actual[3]));
    printf("item-scan available-remembered %d\n", item_is_available(&f.memory[3]));
    printf("item-scan available-orphan %d\n", item_is_available(&f.actual[6]));
    printf("item-scan available-distant %d\n", item_is_available(&f.actual[8]));
    cave = NULL;
    player = NULL;
}

int main(void)
{
    const int full[] = { 4, 3, 5, 1, 0 }, markers[] = { 4, 3, 1, 0 };
    const int vacant[] = { 7, 4, 5, 0 };
    struct loc grid = loc(1, 1), outside = loc(-1, 1);
    int i;

    z_info = &constants;
    z_info->k_max = 5;
    f_info = features;
    k_info = kinds;
    for (i = 0; i < 5; ++i) {
        kinds[i].kidx = i;
        kinds[i].tval = i == 1 || i == 4 ? TV_GOLD : TV_FLASK;
    }
    unknown_item_kind = &kinds[3];
    unknown_gold_kind = &kinds[4];

    floor_case("floor-raw", full, OFLOOR_NONE, 9, grid, filter);
    floor_case("floor-test", full, OFLOOR_TEST, 9, grid, filter);
    floor_case("floor-sense", full, OFLOOR_SENSE, 9, grid, NULL);
    floor_case("floor-top", full, OFLOOR_TEST | OFLOOR_TOP | OFLOOR_SENSE, 9, grid, filter);
    floor_case("floor-visible-bypass", markers, visible, 9, grid, NULL);
    floor_case("floor-visible-ignore", (int[]){ 3, 1, 0 }, visible, 9, grid, NULL);
    floor_case("floor-visible-limited", markers, visible, 1, grid, NULL);
    floor_case("floor-empty-output", markers, visible, 0, grid, filter);
    floor_case("floor-out-of-bounds", markers, visible, 9, outside, filter);

    distant_case("distant-paired", (int[]){ 5, 3, 4, 1, 6, 0 }, false, 9, grid);
    distant_case("distant-vacant", vacant, true, 9, grid);
    distant_case("distant-limited", vacant, true, 1, grid);
    distant_case("distant-out-of-bounds", (int[]){ 5, 0 }, false, 9, outside);

    combined_case("combined-all", ALL, 9, 5);
    combined_case("combined-full", ALL, 1, 5);
    combined_case("combined-no-room", ALL, 0, 5);
    combined_case("combined-gear-only", USE_EQUIP | USE_QUIVER, 9, 5);
    combined_case("combined-floor-limit", ALL, 9, 1);
    availability();
    return 0;
}
