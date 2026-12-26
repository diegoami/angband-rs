/* Compare carry capacity queries on synthetic stacks with the pinned C core. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "angband.h"
#include "game-event.h"
#include "init.h"
#include "message.h"
#include "obj-gear.h"
#include "obj-tval.h"
#include "z-quark.h"

enum { PACK_SLOTS = 3, QUIVER_SLOTS = 2 };

struct stack {
    int tval;
    int number;
    const char *note;
    bool throwing;
    bool missing;
};

struct scenario {
    const char *label;
    int pack_size;
    struct stack pack[PACK_SLOTS];
    struct stack quiver[QUIVER_SLOTS];
    struct stack incoming;
};

static struct angband_constants constants = {
    .k_max = TV_MAX, .quiver_size = QUIVER_SLOTS,
    .quiver_slot_size = 12, .thrown_quiver_mult = 3
};
static struct object_base base = { .max_stack = 20 };
static struct object_kind kinds[TV_MAX];

#define ITEM(kind, count) { .tval = (kind), .number = (count) }
#define NOTED(kind, count, text) { .tval = (kind), .number = (count), .note = (text) }
#define THROWN(count, text) { .tval = TV_HAFTED, .number = (count), .note = (text), .throwing = true }
#define MISSING_CURRENCY { .tval = TV_GOLD, .number = 7, .missing = true }

static const struct scenario cases[] = {
    { "free-pack", 1, { { 0 } }, { { 0 } }, ITEM(TV_POTION, 5) },
    { "full-pack-partial", 1, { ITEM(TV_POTION, 16) }, { { 0 } }, ITEM(TV_POTION, 9) },
    { "full-pack-other-kind", 1, { ITEM(TV_POTION, 16) }, { { 0 } }, ITEM(TV_SCROLL, 9) },
    { "full-pack-inscription", 1, { NOTED(TV_POTION, 16, "first") }, { { 0 } }, NOTED(TV_POTION, 9, "second") },
    { "full-pack-two-partials", 2, { ITEM(TV_POTION, 18), ITEM(TV_POTION, 17) }, { { 0 } }, ITEM(TV_POTION, 9) },
    { "full-pack-fit", 1, { ITEM(TV_POTION, 18) }, { { 0 } }, ITEM(TV_POTION, 1) },
    { "pack-ignores-overflow", 1, { ITEM(TV_POTION, 20), ITEM(TV_POTION, 3) }, { { 0 } }, ITEM(TV_POTION, 8) },
    { "full-pack-empty-quiver", 1, { ITEM(TV_POTION, 16) }, { { 0 } }, ITEM(TV_ARROW, 8) },
    { "partial-quiver", 1, { { 0 } }, { ITEM(TV_ARROW, 7) }, ITEM(TV_ARROW, 8) },
    { "full-quiver", 2, { { 0 } }, { ITEM(TV_ARROW, 12), ITEM(TV_BOLT, 12) }, ITEM(TV_ARROW, 7) },
    { "quiver-and-pack-partials", 2, { ITEM(TV_ARROW, 18) }, { ITEM(TV_ARROW, 9) }, ITEM(TV_ARROW, 8) },
    { "quiver-expansion", 2, { { 0 } }, { ITEM(TV_ARROW, 12) }, ITEM(TV_ARROW, 18) },
    { "quiver-expansion-spare-pack", 3, { { 0 } }, { ITEM(TV_ARROW, 12) }, ITEM(TV_ARROW, 18) },
    { "ammo-displacement", 2, { { 0 } }, { ITEM(TV_BOLT, 9) }, NOTED(TV_ARROW, 19, "@f0") },
    { "ammo-cannot-displace-full", 2, { { 0 } }, { ITEM(TV_BOLT, 9), ITEM(TV_BOLT, 9) }, NOTED(TV_ARROW, 19, "@f0") },
    { "ammo-cannot-displace-preferred", 2, { { 0 } }, { NOTED(TV_BOLT, 9, "@f0") }, NOTED(TV_ARROW, 19, "@f0") },
    { "throw-no-preference", 1, { { 0 } }, { ITEM(TV_BOLT, 3) }, THROWN(6, NULL) },
    { "throw-preferred-empty", 1, { { 0 } }, { ITEM(TV_BOLT, 3) }, THROWN(6, "@v1") },
    { "throw-displacement", 2, { { 0 } }, { ITEM(TV_BOLT, 9) }, THROWN(6, "@v0") },
    { "throw-partial", 1, { { 0 } }, { THROWN(2, "@v0") }, THROWN(4, "@v0") },
    { "ammo-counts-throwing-units", 1, { { 0 } }, { THROWN(3, "@v0") }, ITEM(TV_ARROW, 7) },
    { "currency-full-pack", 1, { ITEM(TV_POTION, 20) }, { { 0 } }, ITEM(TV_GOLD, 7) },
    { "missing-currency-full-pack", 1, { ITEM(TV_POTION, 20) }, { { 0 } }, MISSING_CURRENCY },
    { "missing-currency-free-pack", 1, { { 0 } }, { { 0 } }, MISSING_CURRENCY },
};

static struct object make_object(const struct stack *spec)
{
    struct object result = {
        .kind = spec->missing ? NULL : &kinds[spec->tval],
        .tval = spec->tval, .sval = spec->missing ? 2 : 1, .number = spec->number
    };
    if (spec->note) result.note = quark_add(spec->note);
    if (spec->throwing) of_on(result.flags, OF_THROWING);
    return result;
}

static void record_message(game_event_type type, game_event_data *data, void *user)
{
    int *events = user;
    if (type != EVENT_MESSAGE || !data || !data->message.msg ||
        strcmp(data->message.msg, message_str(0)) != 0) {
        abort();
    }
    ++*events;
}

static void check(const struct scenario *test)
{
    struct object records[PACK_SLOTS + QUIVER_SLOTS] = { { 0 } };
    struct object *inventory[PACK_SLOTS] = { NULL };
    struct object *quiver[QUIVER_SLOTS] = { NULL };
    struct player_upkeep upkeep = { .inven = inventory, .quiver = quiver };
    struct player packer = { .upkeep = &upkeep };
    struct object *last = NULL;
    struct object obj = make_object(&test->incoming);
    size_t i;
    int events = 0;
    int count;
    bool okay;

    player = &packer;
    constants.pack_size = test->pack_size;
    for (i = 0; i < PACK_SLOTS + QUIVER_SLOTS; ++i) {
        const struct stack *spec = i < PACK_SLOTS ? &test->pack[i] : &test->quiver[i - PACK_SLOTS];
        if (!spec->number) continue;
        records[i] = make_object(spec);
        if (last) {
            last->next = &records[i];
            records[i].prev = last;
        } else {
            packer.gear = &records[i];
        }
        last = &records[i];
        if (i < PACK_SLOTS) inventory[i] = last;
        else quiver[i - PACK_SLOTS] = last;
    }

    messages_init();
    event_add_handler(EVENT_MESSAGE, record_message, &events);
    count = inven_carry_num(&packer, &obj);
    okay = inven_carry_okay(&obj);
    printf("carry-capacity %s %d %d %u %d\n", test->label,
           count, okay, (unsigned)message_count(0), events);
    event_remove_handler(EVENT_MESSAGE, record_message, &events);
    messages_free();
    player = NULL;
}

int main(void)
{
    size_t i;
    z_info = &constants;
    k_info = kinds;
    for (i = 0; i < TV_MAX; ++i) {
        kinds[i] = (struct object_kind) { .tval = i, .sval = 1, .base = &base };
    }
    quarks_init();
    for (i = 0; i < sizeof(cases) / sizeof(*cases); ++i) check(&cases[i]);
    quarks_free();
    return 0;
}
