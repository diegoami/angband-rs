/* Exercise pinned pack combination with synthetic gear and remembered records. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "angband.h"
#include "cmd-core.h"
#include "game-event.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "obj-gear.h"
#include "obj-pile.h"
#include "player-calcs.h"
#include "player-timed.h"
#include "z-quark.h"

enum kind_index { WAND, BLOCKER, LIGHT, ARROW };
enum placement { PACK, QUIVER_0, QUIVER_1, WORN };
struct stack {
    enum kind_index kind;
    int count, known_count, pval, note;
    enum placement where;
};

struct test_case {
    const char *name;
    int pack;
    int count;
    struct stack gear[3];
    const char *events;
};

static struct object_base base = { .max_stack = 6 };
static struct object_kind kinds[] = {
    [WAND] = { .base = &base, .tval = TV_WAND, .sval = 1, .aware = true },
    [BLOCKER] = { .base = &base, .tval = TV_WAND, .sval = 2, .aware = true },
    [LIGHT] = { .base = &base, .tval = TV_LIGHT, .sval = 1, .aware = true },
    [ARROW] = { .base = &base, .tval = TV_ARROW, .sval = 1, .aware = true },
};
static struct effect actual_effect, remembered_effect;
static struct player_class actor_class;

struct events_seen {
    char text[8];
    size_t count;
};

static void record_event(game_event_type event, game_event_data *data, void *user)
{
    struct events_seen *seen = user;
    char symbol;
    if (event == EVENT_INVENTORY && !data) {
        symbol = 'I';
    } else if (event == EVENT_EQUIPMENT && !data) {
        symbol = 'E';
    } else if (event == EVENT_MESSAGE && data && data->message.msg) {
        const char *message = data->message.msg;
        if (!strcmp(message, "You re-arrange your quiver.")) symbol = 'q';
        else if (!strcmp(message, "You re-arrange your pack.")) symbol = 'p';
        else if (!strcmp(message, "You combine some items in your pack.")) symbol = 'C';
        else abort();
    } else {
        abort();
    }
    if (seen->count + 1 >= N_ELEMENTS(seen->text)) abort();
    seen->text[seen->count++] = symbol;
}

static struct object *make_object(const struct stack *spec, int tag)
{
    struct object *obj = object_new();
    struct object_kind *kind = &kinds[spec->kind];
    *obj = (struct object) {
        .kind = kind, .tval = kind->tval, .sval = kind->sval, .note = spec->note,
        .origin = ORIGIN_FLOOR, .origin_depth = tag,
    };
    if (kind->tval == TV_WAND) of_on(obj->flags, OF_THROWING);
    return obj;
}

static int tag(const struct object *obj)
{
    return obj ? obj->origin_depth : 0;
}

static void print_slots(struct object *const *items, size_t count)
{
    for (size_t i = 0; i < count; ++i) printf("%s%d", i ? "," : "", tag(items[i]));
}

static void report(const struct test_case *test, const struct player *p, const char *events)
{
    const struct object *real = p->gear, *known = p->gear_k;
    const struct object *prev = NULL, *known_prev = NULL;
    while (real && known) {
        int effect = known->effect == &actual_effect ? 1 : known->effect == &remembered_effect ? 2 : 0;
        if (real->known != known || real->prev != prev || known->prev != known_prev ||
            tag(real) != tag(known) || real->number != known->number) abort();
        printf("pack-combination %s gear %d %u %d %u %d %zu %zu %d %d %u %u\n",
            test->name, tag(real), real->number, real->pval, known->number, known->pval,
            real->note, known->note, known->to_d, effect, real->origin, known->origin);
        prev = real;
        known_prev = known;
        real = real->next;
        known = known->next;
    }
    if (real || known || p->upkeep->total_weight != 139 || p->upkeep->redraw != 0x80) abort();
    printf("pack-combination %s view %d %d %d %d ", test->name,
        p->upkeep->inven_cnt, p->upkeep->quiver_cnt, tag(p->body.slots[0].obj), tag(p->upkeep->object));
    print_slots(p->upkeep->inven, z_info->pack_size + 1);
    putchar(' ');
    print_slots(p->upkeep->quiver, z_info->quiver_size);
    printf(" |%s|\n", events);
}

static void check(const struct test_case *test)
{
    struct angband_constants constants = {
        .pack_size = test->pack, .quiver_size = 2, .quiver_slot_size = 8,
        .thrown_quiver_mult = 2, .ordinary_kind_max = N_ELEMENTS(kinds),
    };
    struct events_seen seen = { 0 };
    struct object learned = { .to_d = 1 };
    int16_t timed[TMD_MAX] = { 0 };
    struct equip_slot body = { .type = EQUIP_LIGHT, .name = "light" };
    struct object *inven[4] = { 0 }, *quiver[2] = { 0 };
    struct player_upkeep upkeep = {
        .inven = inven, .quiver = quiver, .total_weight = 139, .redraw = 0x80,
    };
    struct player actor = {
        .upkeep = &upkeep, .class = &actor_class, .body = { .slots = &body, .count = 1 },
        .obj_k = &learned, .timed = timed, .state = { .ammo_tval = TV_ARROW },
    };
    z_info = &constants;
    player = &actor;
    character_dungeon = true;
    for (int i = 0; i < test->count; ++i) {
        const struct stack *spec = &test->gear[i];
        struct object *real = make_object(spec, i + 1), *known = make_object(spec, i + 1);
        real->known = known;
        real->number = spec->count;
        real->pval = spec->pval;
        if (real->tval == TV_WAND) {
            real->effect = &actual_effect;
            real->to_d = 7;
            if (i == test->count - 1) known->effect = &remembered_effect;
        }
        known->number = spec->known_count;
        known->pval = spec->pval / 2;
        known->notice = OBJ_NOTICE_ASSESSED;
        gear_insert_end(&actor, real);
        switch (spec->where) {
        case PACK: inven[upkeep.inven_cnt++] = real; break;
        case QUIVER_0: quiver[0] = real; break;
        case QUIVER_1: quiver[1] = real; break;
        case WORN: body.obj = real; ++upkeep.equip_cnt; break;
        }
        if (i == test->count - 1) upkeep.object = real;
    }
    cmdq_flush();
    if (cmdq_push(CMD_HELP) || !cmdq_pop(CTX_GAME)) abort();
    messages_init();
    event_add_handler(EVENT_INVENTORY, record_event, &seen);
    event_add_handler(EVENT_EQUIPMENT, record_event, &seen);
    event_add_handler(EVENT_MESSAGE, record_event, &seen);
    combine_pack(&actor);
    if (strcmp(seen.text, test->events) ||
        (cmdq_push(CMD_REPEAT) == 0) == (strchr(seen.text, 'C') != NULL)) abort();
    report(test, &actor, seen.text);
    event_remove_handler(EVENT_INVENTORY, record_event, &seen);
    event_remove_handler(EVENT_EQUIPMENT, record_event, &seen);
    event_remove_handler(EVENT_MESSAGE, record_event, &seen);
    messages_free();
    while (actor.gear) {
        struct object *real = actor.gear;
        actor.gear = real->next;
        object_free(real->known);
        object_free(real);
    }
    player = NULL;
}

int main(void)
{
    const struct test_case cases[] = {
        { "first-full", 3, 3, {
            { WAND, 5, 3, 10, 0, PACK }, { WAND, 5, 5, 15, 0, PACK }, { WAND, 1, 1, 9, 3, PACK },
        }, "IEC" },
        { "partial-before-full", 3, 3, {
            { WAND, 5, 4, 10, 0, PACK }, { WAND, 2, 2, 14, 0, PACK }, { WAND, 3, 3, 9, 3, PACK },
        }, "IE" },
        { "pack-to-quiver", 3, 2, {
            { WAND, 2, 2, 8, 1, QUIVER_0 }, { WAND, 4, 4, 12, 1, PACK },
        }, "IE" },
        { "no-quiver-budget", 2, 3, {
            { WAND, 2, 2, 8, 1, QUIVER_0 }, { BLOCKER, 2, 2, 6, 2, QUIVER_1 }, { WAND, 4, 4, 12, 1, PACK },
        }, "IE" },
        { "quiver-to-pack", 3, 2, {
            { WAND, 5, 5, 10, 0, PACK }, { WAND, 3, 3, 9, 1, QUIVER_0 },
        }, "qpIE" },
        { "equipped", 3, 2, { { LIGHT, 1, 1, 0, 0, WORN }, { LIGHT, 1, 1, 0, 0, PACK } }, "IE" },
        { "full-quiver", 3, 2, { { ARROW, 2, 2, 0, 0, QUIVER_0 }, { ARROW, 2, 2, 0, 0, QUIVER_1 } }, "qIEC" },
    };
    quarks_init();
    if (quark_add("@v0") != 1 || quark_add("@v1") != 2 || quark_add("test mark") != 3) abort();
    for (size_t i = 0; i < N_ELEMENTS(kinds); ++i) kinds[i].kidx = i;
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) check(&cases[i]);
    cmdq_release();
    quarks_free();
    return 0;
}
