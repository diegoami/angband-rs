/* Exercise pinned stack absorption with synthetic real and remembered records. */
#include <stdio.h>
#include <stdlib.h>

#include "angband.h"
#include "cave.h"
#include "init.h"
#include "obj-pile.h"
#include "player-calcs.h"
#include "store.h"

static struct object_base base = { .max_stack = 10 };
static struct object_kind kinds[TV_MAX];
static struct flavor wand_flavor;
static struct effect dest_effect, source_effect;
static struct angband_constants constants = { .ordinary_kind_max = TV_MAX };
static const struct loc grid = { .x = 1, .y = 1 };
enum { DEST = 2, SOURCE = 1 };

struct level {
    struct chunk c;
    struct square cells[3][3];
    struct square *rows[3];
    struct object *objects[4];
};

struct fixture {
    struct level active, known, inactive;
    struct object learned;
    struct player_upkeep upkeep;
    struct player actor;
};

static void init_level(struct level *level)
{
    *level = (struct level) { 0 };
    for (size_t i = 0; i < N_ELEMENTS(level->rows); ++i) level->rows[i] = level->cells[i];
    level->c = (struct chunk) {
        .squares = level->rows, .height = 3, .width = 3,
        .objects = level->objects, .obj_max = N_ELEMENTS(level->objects),
    };
}

static void init_fixture(struct fixture *f)
{
    *f = (struct fixture) { 0 };
    init_level(&f->active);
    init_level(&f->known);
    init_level(&f->inactive);
    f->learned.to_d = 1;
    f->actor = (struct player) {
        .upkeep = &f->upkeep, .cave = &f->known.c, .obj_k = &f->learned,
    };
    player = &f->actor;
    cave = &f->active.c;
}

static struct object *stack(int tval, int number, int pval, int timeout)
{
    struct object *obj = object_new();
    *obj = (struct object) {
        .kind = &kinds[tval], .tval = tval, .number = number, .pval = pval, .timeout = timeout,
    };
    return obj;
}

static struct object *wand(bool source)
{
    struct object *obj = stack(TV_WAND, source ? 5 : 4, source ? 25 : 12, 0);
    struct object *known = stack(TV_WAND, source ? 1 : 2, source ? 17 : 4, 0);
    obj->known = known;
    obj->effect = source ? &source_effect : &dest_effect;
    obj->note = source ? 17 : 0;
    obj->origin = source ? ORIGIN_DROP : ORIGIN_FLOOR;
    obj->origin_depth = source ? 7 : 4;
    obj->to_d = 7;
    known->effect = source ? &source_effect : NULL;
    known->note = source ? 25 : 0;
    known->origin = obj->origin;
    known->origin_depth = obj->origin_depth;
    known->notice = OBJ_NOTICE_ASSESSED;
    return obj;
}

static void print_record(const char *label, int position, const struct object *object)
{
    int effect = object->effect == &dest_effect ? 1 : object->effect == &source_effect ? 2 : 0;
    printf("full-stack %s %d %u %d %d %zu %u %u %d %d %u\n", label, position,
        object->number, object->pval, object->timeout, object->note, object->origin,
        object->origin_depth, effect, object->to_d, object->oidx);
}

static void add_floor(struct level *level, int id, struct object *obj)
{
    obj->grid = grid;
    obj->oidx = id;
    struct object *head = square_object(&level->c, grid);
    pile_insert_end(&head, obj);
    square_set_obj(&level->c, grid, head);
    level->objects[id] = obj;
}

static void check_floor(bool listed)
{
    struct fixture f;
    init_fixture(&f);
    struct object *dest = wand(false), *source = wand(true);
    struct object *tracked = listed ? source->known : dest;
    source->number = 9;
    add_floor(&f.active, DEST, dest);
    if (listed) {
        add_floor(&f.known, SOURCE, source->known);
        add_floor(&f.active, SOURCE, source);
    }
    add_floor(&f.known, DEST, dest->known);
    f.upkeep.object = tracked;
    f.upkeep.redraw = 0x80;
    f.upkeep.object_kind = &kinds[TV_WAND];
    object_absorb(dest, source);
    if (f.upkeep.object != (listed ? NULL : tracked) || f.upkeep.redraw != 0x80 ||
        f.upkeep.object_kind != &kinds[TV_WAND] || f.active.objects[SOURCE] || f.known.objects[SOURCE] ||
        f.active.objects[DEST] != dest || f.known.objects[DEST] != dest->known ||
        square_object(&f.active.c, grid) != dest || square_object(&f.known.c, grid) != dest->known ||
        dest->prev || dest->next || dest->known->prev || dest->known->next) abort();
    const char *label = listed ? "floor-listed" : "floor-detached";
    print_record(label, 0, dest);
    print_record(label, 1, dest->known);
    object_free(dest->known);
    object_free(dest);
}

static void check_inactive(void)
{
    struct fixture f;
    init_fixture(&f);
    struct object *active = stack(TV_ROD, 3, 0, 7);
    struct object *dest = stack(TV_ROD, 4, 0, 12);
    add_floor(&f.active, DEST, active);
    add_floor(&f.inactive, DEST, dest);
    f.upkeep.object = active;
    dest->note = 50;
    object_absorb(dest, stack(TV_ROD, 3, 0, 19));
    if (f.upkeep.object != active || f.active.objects[DEST] != active ||
        f.inactive.objects[DEST] != dest || square_object(&f.inactive.c, grid) != dest) abort();
    print_record("inactive-floor", 0, dest);
    print_record("inactive-floor", 1, active);
    object_free(dest);
    object_free(active);
}

static void absorb_known_first(struct object *dest, struct object *source)
{
    object_absorb(dest->known, source->known);
    source->known = NULL;
    object_absorb(dest, source);
}

static void check_gear(void)
{
    struct fixture f;
    init_fixture(&f);
    struct object *dest = wand(false), *source = wand(true), *tail = stack(TV_ROD, 9, 0, 0);
    tail->known = stack(TV_ROD, 9, 0, 0);
    pile_insert_end(&f.actor.gear, dest);
    pile_insert_end(&f.actor.gear, source);
    pile_insert_end(&f.actor.gear, tail);
    pile_insert_end(&f.actor.gear_k, dest->known);
    pile_insert_end(&f.actor.gear_k, source->known);
    pile_insert_end(&f.actor.gear_k, tail->known);
    f.upkeep.object = source;
    f.upkeep.total_weight = 139;
    absorb_known_first(dest, source);
    dest->known->number = dest->number;
    if (f.actor.gear != dest || f.actor.gear_k != dest->known || dest->prev || dest->next != tail ||
        tail->prev != dest || dest->known->prev || dest->known->next != tail->known ||
        tail->known->prev != dest->known || f.upkeep.object ||
        f.upkeep.total_weight != 139) abort();
    print_record("gear", 0, dest);
    print_record("gear", 1, dest->known);
    object_free(dest->known);
    object_free(dest);
    object_free(tail->known);
    object_free(tail);
}

static void check_home(void)
{
    struct fixture f;
    init_fixture(&f);
    struct object *first = wand(false), *dest = wand(false);
    struct store stores[] = {
        { .stock = first, .stock_k = first->known, .stock_num = 1 },
        { .stock = dest, .stock_k = dest->known, .stock_num = 1 },
    };
    absorb_known_first(stores[1].stock, wand(true));
    for (size_t i = 0; i < N_ELEMENTS(stores); ++i) {
        const struct store *store = &stores[i];
        if (store->stock_num != 1 || store->stock_k != store->stock->known ||
            store->stock != (i == 0 ? first : dest)) abort();
        print_record("home", 2 * i, store->stock);
        print_record("home", 2 * i + 1, store->stock_k);
        object_free(store->stock_k);
        object_free(store->stock);
    }
}

static void check_money(void)
{
    struct fixture f;
    init_fixture(&f);
    struct object *dest = stack(TV_GOLD, 8, 30000, 0);
    object_absorb(dest, stack(TV_GOLD, 7, 8000, 0));
    print_record("money", 0, dest);
    object_free(dest);
}

int main(void)
{
    z_info = &constants;
    for (size_t tval = 0; tval < TV_MAX; ++tval) {
        kinds[tval].kidx = tval;
        kinds[tval].tval = tval;
        kinds[tval].base = &base;
    }
    kinds[TV_WAND].flavor = &wand_flavor;
    check_floor(false);
    check_floor(true);
    check_inactive();
    check_gear();
    check_home();
    check_money();
    player = NULL;
    cave = NULL;
    return 0;
}
