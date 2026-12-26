/* Compare synthetic floor stack transfers and their messages in the pinned C core. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "angband.h"
#include "cave.h"
#include "cmd-core.h"
#include "game-event.h"
#include "init.h"
#include "message.h"
#include "obj-pile.h"
#include "obj-tval.h"
#include "player-calcs.h"
#include "player-timed.h"

enum { TARGET = 2, OTHER_REDRAW = 0x80 };

struct use_case {
    const char *label;
    int amount;
    bool message;
    bool none_left;
    int track_slot;
    bool neighbors;
};

struct observation {
    const struct object *source;
    int expected_count;
    int events;
};

static const struct loc grid = { .x = 2, .y = 1 };
static struct angband_constants constants;
static struct object_kind kind = { .name = "Test cell", .tval = TV_WAND, .aware = true };

static void populate(struct chunk *c, struct object *records, struct object *known_records,
                     const int *order, size_t count)
{
    size_t i;
    struct object *previous = NULL;
    for (i = 0; i < count; ++i) {
        int slot = order[i];
        struct object *record = &records[slot];
        *record = (struct object) {
            .kind = &kind, .oidx = slot, .grid = grid, .tval = TV_WAND,
            .number = slot == TARGET ? (known_records ? 5 : 4) : 1,
            .pval = slot == TARGET ? (known_records ? 13 : 8) : 2,
            .known = known_records ? &known_records[slot] : NULL,
            .prev = previous
        };
        c->objects[slot] = record;
        if (previous) previous->next = record;
        else square_set_obj(c, grid, record);
        previous = record;
    }
}

static int check_links(struct chunk *c, struct object *records, struct object *known_records,
                       const int *order, size_t count)
{
    size_t i;
    struct object *head = square_object(c, grid);
    if (head != (count ? &records[order[0]] : NULL)) abort();
    for (i = 0; i < count; ++i) {
        int slot = order[i];
        struct object *record = &records[slot];
        if (c->objects[slot] != record || record->oidx != slot || !loc_eq(record->grid, grid) ||
            record->prev != (i ? &records[order[i - 1]] : NULL) ||
            record->next != (i + 1 < count ? &records[order[i + 1]] : NULL) ||
            record->known != (known_records ? &known_records[slot] : NULL)) abort();
    }
    return head ? head->oidx : 0;
}

static void check_detached(const struct object *obj)
{
    if (!obj || !loc_is_zero(obj->grid) || obj->oidx || obj->prev || obj->next) abort();
}

static void record_message(game_event_type type, game_event_data *data, void *user)
{
    struct observation *observed = user;
    if (type != EVENT_MESSAGE || !data || data->message.type != MSG_GENERIC ||
        !data->message.msg || strcmp(data->message.msg, message_str(0)) != 0 ||
        observed->source->number != observed->expected_count) abort();
    ++observed->events;
}

static void check(const struct use_case *test)
{
    struct square live_cells[4][4] = { { { 0 } } }, known_cells[4][4] = { { { 0 } } };
    struct square *live_rows[] = { live_cells[0], live_cells[1], live_cells[2], live_cells[3] };
    struct square *known_rows[] = { known_cells[0], known_cells[1], known_cells[2], known_cells[3] };
    struct object live_records[4], known_records[4];
    struct object *live_slots[4] = { NULL }, *known_slots[4] = { NULL };
    struct chunk live = { .squares = live_rows, .height = 4, .width = 4, .objects = live_slots, .obj_max = 4 };
    struct chunk remembered = { .squares = known_rows, .height = 4, .width = 4, .objects = known_slots, .obj_max = 4 };
    struct object learned = { 0 };
    int16_t timed[TMD_MAX] = { 0 };
    struct player_upkeep upkeep = { .object_kind = &kind, .redraw = OTHER_REDRAW };
    struct player actor = { .cave = &remembered, .upkeep = &upkeep, .grid = grid, .unignoring = 1, .obj_k = &learned, .timed = timed };
    const int live_order[] = { 1, 2, 3 }, known_order[] = { 3, 2, 1 };
    const int live_after[] = { 1, 3 }, known_after[] = { 3, 1 };
    const int solo[] = { 2 };
    bool whole = test->amount >= 5;
    bool none_left = test->none_left;
    struct observation observed = { .source = &live_records[TARGET], .expected_count = whole ? 5 : 5 - test->amount };
    struct object *used;
    int head, known_head;

    cave = &live;
    player = &actor;
    kind.everseen = false;
    populate(&live, live_records, known_records, test->neighbors ? live_order : solo, test->neighbors ? 3 : 1);
    populate(&remembered, known_records, NULL, test->neighbors ? known_order : solo, test->neighbors ? 3 : 1);
    if (test->track_slot) {
        track_object(&upkeep, &live_records[test->track_slot]);
        if (!tracked_object_is(&upkeep, &live_records[test->track_slot]) ||
            tracked_object_is(&upkeep, &known_records[test->track_slot]) ||
            upkeep.object_kind || upkeep.redraw != (OTHER_REDRAW | PR_OBJECT)) abort();
        upkeep.redraw = OTHER_REDRAW;
    }
    /* A command with no handler sets the permission without changing the level. */
    cmdq_flush();
    if (cmdq_push(CMD_HELP) || !cmdq_pop(CTX_GAME)) abort();

    messages_init();
    event_add_handler(EVENT_MESSAGE, record_message, &observed);
    used = floor_object_for_use(&actor, &live_records[TARGET], test->amount, test->message, &none_left);
    check_detached(used);
    check_detached(used->known);
    if (kind.everseen != test->message || (cmdq_push(CMD_REPEAT) == 0) == whole) abort();
    if (whole) {
        if (live_slots[TARGET] || known_slots[TARGET]) abort();
        head = check_links(&live, live_records, known_records, live_after, test->neighbors ? 2 : 0);
        known_head = check_links(&remembered, known_records, NULL, known_after, test->neighbors ? 2 : 0);
    } else {
        if (live_slots[TARGET] != &live_records[TARGET] || known_slots[TARGET] != &known_records[TARGET]) abort();
        head = check_links(&live, live_records, known_records, test->neighbors ? live_order : solo, test->neighbors ? 3 : 1);
        known_head = check_links(&remembered, known_records, NULL, test->neighbors ? known_order : solo, test->neighbors ? 3 : 1);
    }

    printf("floor-stack-use %s %d %d %d %lu %d:%d %d:%d %d:%d %d:%d %d %d %d %d |%s|\n",
           test->label, none_left, upkeep.object ? upkeep.object->oidx : 0,
           upkeep.object_kind != NULL, (unsigned long)upkeep.redraw,
           used->number, used->pval, used->known->number, used->known->pval,
           whole ? -1 : live_records[TARGET].number, whole ? -1 : live_records[TARGET].pval,
           whole ? -1 : known_records[TARGET].number, whole ? -1 : known_records[TARGET].pval,
           head, known_head, messages_num(), observed.events, message_str(0));

    event_remove_handler(EVENT_MESSAGE, record_message, &observed);
    messages_free();
    if (!whole) {
        object_free(used->known);
        object_free(used);
    }
    cave = NULL;
    player = NULL;
}

int main(void)
{
    const struct use_case cases[] = {
        { "partial-charged", 2, true, false, 2, true },
        { "whole-clamped", 9, true, false, 2, true },
        { "whole-neighbor", 5, false, false, 1, true },
        { "partial-silent", 1, false, true, 1, true },
        { "whole-solo-kind", 5, false, false, 0, false },
    };
    size_t i;
    z_info = &constants;
    for (i = 0; i < sizeof(cases) / sizeof(*cases); ++i) check(&cases[i]);
    cmdq_release();
    return 0;
}
