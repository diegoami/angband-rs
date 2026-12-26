/* Numeric evidence from the pinned square observation functions. */
#include <inttypes.h>
#include <stdio.h>

#include "angband.h"
#include "cave.h"
#include "init.h"
#include "message.h"
#include "obj-curse.h"
#include "obj-knowledge.h"
#include "obj-pile.h"
#include "object.h"
#include "player.h"
#include "player-history.h"
#include "z-rand.h"

static unsigned id(const struct object *obj)
{
    return obj ? obj->oidx : 0;
}

static unsigned assessed(const struct object *obj)
{
    return obj && (obj->notice & OBJ_NOTICE_ASSESSED);
}

static bool stacks(const struct object *obj)
{
    return obj->number > 1;
}

static bool single(const struct object *obj)
{
    return obj->number == 1;
}

static void report(const char *label, struct chunk *known, struct loc grid)
{
    const struct object *head = square_object(known, grid);
    const struct object *first = known->objects[1];
    const struct object *second = known->objects[2];
    const struct object *stale = known->objects[3];
    printf("cave-pile-observation %s %u %u %u %u %u %u %u %d %d %u %u %zu %" PRIu32 "\n",
        label, id(head), head ? id(head->next) : 0,
        first ? first->number : 0, assessed(first),
        first && first->artifact ? first->artifact->aidx : 0,
        second ? second->number : 0, assessed(second),
        stale->grid.x, stale->grid.y, id(stale->prev), id(stale->next),
        player->hist.next, Rand_value);
}

int main(void)
{
    struct angband_constants constants = {
        .ordinary_kind_max = 2, .k_max = 2, .a_max = 2, .curse_max = 2,
    };
    struct object_base base = { 0 };
    struct object_kind kinds[] = {
        { 0 },
        { .kidx = 1, .tval = TV_LIGHT, .sval = 1, .name = "& Test lantern~",
          .base = &base, .aware = true },
    };
    int artifact_curses[] = { 0, 9 };
    struct artifact artifacts[] = {
        { 0 },
        { .aidx = 1, .name = "Copper marker", .tval = TV_LIGHT, .sval = 1,
          .curses = artifact_curses },
    };
    struct object curse_object = { .time = { .base = 20, .dice = 1, .sides = 4 } };
    struct curse curse_templates[] = { { 0 }, { .obj = &curse_object } };
    struct loc observed = { .x = 1, .y = 1 };
    struct loc moved = { .x = 2, .y = 1 };
    struct object first = {
        .oidx = 1, .number = 2, .grid = observed, .kind = &kinds[1],
        .tval = TV_LIGHT, .sval = 1, .artifact = &artifacts[1],
    };
    struct object second = {
        .oidx = 2, .number = 1, .grid = observed, .kind = &kinds[1],
        .tval = TV_LIGHT, .sval = 1, .prev = &first,
    };
    struct object stale = {
        .oidx = 3, .number = 3, .grid = observed, .kind = &kinds[1],
        .tval = TV_LIGHT, .sval = 1,
    };
    struct object actual = stale;
    actual.grid = moved;
    actual.known = &stale;
    first.next = &second;

    bitflag info[SQUARE_SIZE] = { 0 }, known_info[SQUARE_SIZE] = { 0 };
    struct square live_cells[3][3] = { 0 }, known_cells[3][3] = { 0 };
    struct square *live_rows[] = { live_cells[0], live_cells[1], live_cells[2] };
    struct square *known_rows[] = { known_cells[0], known_cells[1], known_cells[2] };
    struct object *live_objects[] = { NULL, &first, &second, &actual };
    struct object *known_objects[] = { NULL, NULL, NULL, &stale };
    struct chunk active = {
        .width = 3, .height = 3, .squares = live_rows, .objects = live_objects, .obj_max = 4,
    };
    struct chunk known = {
        .width = 3, .height = 3, .squares = known_rows, .objects = known_objects, .obj_max = 4,
    };
    live_cells[1][1].obj = &first;
    live_cells[1][1].info = info;
    live_cells[1][2].obj = &actual;
    known_cells[1][1].obj = &stale;
    known_cells[1][1].info = known_info;

    struct player_upkeep upkeep = { 0 };
    struct object learned = { 0 };
    struct player actor = { .grid = moved, .cave = &known, .obj_k = &learned, .upkeep = &upkeep };
    z_info = &constants;
    k_info = kinds;
    a_info = artifacts;
    curses = curse_templates;
    player = &actor;
    cave = &active;
    Rand_quick = true;
    Rand_value = 7693;
    messages_init();

    square_know_pile(&known, observed, stacks);
    report("inactive", &known, observed);
    square_know_pile(&active, observed, single);
    report("distant-single", &known, observed);
    square_know_pile(&active, observed, stacks);
    report("distant-stack", &known, observed);
    actor.grid = observed;
    square_know_pile(&active, observed, stacks);
    report("local-stack", &known, observed);
    live_cells[1][1].mon = -1;
    square_note_spot(&active, observed);
    report("note-spot", &known, observed);

    object_free(known_objects[1]);
    object_free(known_objects[2]);
    history_clear(&actor);
    messages_free();
    return 0;
}
