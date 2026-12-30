/* Report synthetic floor placement and drop decisions from the pinned C. */
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

#include "angband.h"
#include "cave.h"
#include "init.h"
#include "message.h"
#include "obj-pile.h"
#include "option.h"

#define CHECK(condition) do { if (!(condition)) abort(); } while (0)

enum { SIDE = 9, WAND = 1, CHEST = 2 };
static const struct loc start = { 4, 4 }, right = { 5, 4 }, left = { 3, 4 }, far = { 7, 7 };
static struct angband_constants bounds = {
    .floor_size = 2, .k_max = 3, .ordinary_kind_max = 3, .level_monster_max = 8
};
static struct object_base base = { .max_stack = 20 };
static struct object_kind kinds[] = {
    { 0 },
    { .kidx = WAND, .tval = TV_WAND, .base = &base, .aware = true },
    { .kidx = CHEST, .tval = TV_CHEST, .name = "Test Container", .base = &base, .aware = true },
};
static struct feature features[FEAT_FLOOR + 1];
static struct artifact artifact;
static struct player actor;
static struct player_upkeep upkeep;
static struct object learned;

static void setup(void)
{
    cave = cave_new(SIDE, SIDE);
    upkeep = (struct player_upkeep){ 0 };
    learned = (struct object){ 0 };
    actor = (struct player){ .cave = cave_new(SIDE, SIDE), .upkeep = &upkeep, .obj_k = &learned };
    actor.opts.opt[OPT_birth_stacking] = true;
    player = &actor;
    Rand_quick = true;
    Rand_value = 0;
    messages_init();
}

static void teardown(void)
{
    cave_free(actor.cave);
    actor.cave = NULL;
    cave_free(cave);
    cave = NULL;
    player = NULL;
    messages_free();
}

static void open_square(struct loc grid)
{
    cave->squares[grid.y][grid.x].feat = FEAT_FLOOR;
}

static struct object *item(int kind, int number, bool ignored)
{
    struct object *obj = object_new();
    struct object *known = object_new();
    *known = (struct object){
        .kind = &kinds[kind], .tval = kinds[kind].tval, .number = number,
        .pval = kind == WAND ? 4 * number : 0, .held_m_idx = 7
    };
    *obj = *known;
    obj->known = known;
    if (ignored) known->notice |= OBJ_NOTICE_IGNORE;
    return obj;
}

static void place_pair(void)
{
    setup();
    open_square(start);
    struct object *real = item(WAND, 2, false);
    bool note = true;
    CHECK(floor_carry(cave, start, real, &note) && note);
    const struct object *known = real->known;
    printf("floor-placement insertion %d %d %d %d %d %d %" PRIu32 "\n",
        real->oidx, real->held_m_idx, known->oidx, known->held_m_idx,
        known->grid.x, known->grid.y, Rand_value);
    sqinfo_on(square(cave, start)->info, SQUARE_VIEW);
    sqinfo_on(square(cave, start)->info, SQUARE_SEEN);
    CHECK(floor_carry(cave, start, item(WAND, 3, false), &note) && note);
    CHECK(square_object(actor.cave, start) == real->known);
    printf("floor-placement absorption %d %d %d %d %d %d %" PRIu32 "\n",
        real->oidx, real->number, real->pval, real->known->oidx,
        real->known->grid.x, real->known->grid.y, Rand_value);
    teardown();
}

static void replace_ignored(void)
{
    setup();
    open_square(start);
    struct object *oldest = item(CHEST, 1, true);
    bool note = true;
    CHECK(floor_carry(cave, start, oldest, &note) && !note);
    note = true;
    CHECK(floor_carry(cave, start, item(CHEST, 1, true), &note) && !note);
    upkeep.object = oldest;
    note = true;
    CHECK(floor_carry(cave, start, item(WAND, 1, false), &note) && note);
    const struct object *head = square_object(cave, start);
    printf("floor-placement eviction %d %d %d %d %d %d\n",
        head->oidx, head->next->oidx, oldest->grid.x, oldest->grid.y,
        !!(oldest->known->notice & OBJ_NOTICE_IMAGINED), !upkeep.object);
    teardown();
}

static void refuse_full_pile(void)
{
    setup();
    open_square(start);
    actor.opts.opt[OPT_birth_stacking] = false;
    bool note = true;
    CHECK(floor_carry(cave, start, item(CHEST, 1, false), &note) && note);
    struct object *incoming = item(WAND, 2, false);
    CHECK(!floor_carry(cave, start, incoming, &note));
    CHECK(!floor_carry(cave, right, incoming, &note));
    printf("floor-placement refused %d %d %" PRIu32 "\n",
        square_object(cave, start)->oidx, incoming->held_m_idx, Rand_value);
    object_free(incoming->known);
    object_free(incoming);
    teardown();
}

static void prefer_pile(bool prefer)
{
    setup();
    open_square(start);
    open_square(right);
    bool note = true;
    CHECK(floor_carry(cave, start, item(CHEST, 1, false), &note) && note);
    struct object *incoming = item(WAND, 1, false);
    drop_near(cave, &incoming, 0, start, false, prefer);
    const struct loc grid = cave->objects[2]->grid;
    printf("floor-placement %s %d %d %" PRIu32 "\n",
        prefer ? "prefer-pile" : "prefer-open", grid.x, grid.y, Rand_value);
    teardown();
}

static void break_tie(void)
{
    setup();
    open_square(left);
    open_square(right);
    struct object *incoming = item(WAND, 1, false);
    drop_near(cave, &incoming, 0, start, false, false);
    const struct loc grid = cave->objects[1]->grid;
    printf("floor-placement tie %d %d %" PRIu32 "\n", grid.x, grid.y, Rand_value);
    teardown();
}

static void break_item(void)
{
    setup();
    open_square(start);
    struct object *incoming = item(WAND, 1, false);
    drop_near(cave, &incoming, 100, start, false, false);
    CHECK(!square_object(cave, start));
    printf("floor-placement breakage %u %" PRIu32 "\n", messages_num(), Rand_value);
    teardown();
}

static void rescue_artifact(void)
{
    setup();
    open_square(far);
    struct object *incoming = item(WAND, 1, false);
    object_free(incoming->known);
    incoming->known = NULL;
    incoming->artifact = &artifact;
    drop_near(cave, &incoming, 100, start, false, false);
    const struct object *real = square_object(cave, far);
    CHECK(real && real->artifact == &artifact);
    printf("floor-placement artifact %d %d %" PRIu32 "\n", real->grid.x, real->grid.y, Rand_value);
    teardown();
}

static void drop_listed(const char *scenario, bool floor, bool merge, int chance)
{
    setup();
    if (floor) open_square(start);
    struct object *first = merge ? item(WAND, 1, false) : object_new();
    bool note = true;
    if (merge) {
        CHECK(floor_carry(cave, start, first, &note) && note);
    } else {
        list_object(cave, first);
    }
    struct object *incoming = item(merge ? WAND : CHEST, 2, false);
    list_object(cave, incoming);
    CHECK(incoming->oidx == 2);
    incoming->known->oidx = incoming->oidx;
    actor.cave->objects[incoming->oidx] = incoming->known;

    if (!merge) {
        delist_object(cave, first);
        object_free(first);
    }
    /* The monster's caller has already excised the held object. */
    incoming->held_m_idx = 0;
    upkeep.object = incoming;
    drop_near(cave, &incoming, chance, start, false, false);

    struct object *head = square_object(cave, start);
    struct object *remembered = actor.cave->objects[2];
    printf("floor-placement listed-%s %d %d %d %d %d %d %d %d %d %u %" PRIu32 "\n",
        scenario, head ? head->oidx : 0, head ? head->number : 0, head ? head->pval : 0,
        cave->objects[2] != NULL, remembered ? remembered->oidx : 0,
        remembered ? remembered->held_m_idx : 0, remembered ? remembered->grid.x : 0,
        remembered ? remembered->grid.y : 0, upkeep.object ? upkeep.object->oidx : 0,
        (unsigned)messages_num(), Rand_value);
    teardown();
}

int main(void)
{
    z_info = &bounds;
    k_info = kinds;
    f_info = features;
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_LOS);
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_OBJECT);
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_FLOOR);
    place_pair();
    replace_ignored();
    refuse_full_pile();
    prefer_pile(false);
    prefer_pile(true);
    break_tie();
    break_item();
    rescue_artifact();
    drop_listed("retained", true, false, 0);
    drop_listed("absorbed", true, true, 0);
    drop_listed("broken", true, false, 100);
    drop_listed("blocked", false, false, 0);
    return EXIT_SUCCESS;
}
