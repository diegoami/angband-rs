/* Exercise light fuel and gear disposal with synthetic player state. */
#include <stdio.h>
#include "angband.h"
#include "cmd-core.h"
#include "game-event.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "obj-gear.h"
#include "obj-pile.h"
#include "player-timed.h"
#include "player-util.h"

struct light_case {
    const char *name;
    int depth, tick, equipped, is_light, timeout, blind, no_fuel, burns_out;
};

static void count_flush(game_event_type event, game_event_data *data, void *user)
{
    int *flushes = user;
    ++*flushes;
}

static void capture(const struct light_case *test)
{
    struct object_kind kind = { .tval = test->is_light ? TV_LIGHT : TV_FOOD,
        .sval = 1, .name = "& Test light~", .aware = true };
    struct object *item = object_new(), *known = object_new();
    struct object *pack[3] = { 0 }, *quiver[1] = { 0 }, learned = { 0 };
    struct equip_slot slot = { .type = EQUIP_LIGHT, .name = "light" };
    struct player_class actor_class = { 0 };
    struct player_upkeep upkeep = { .inven = pack, .quiver = quiver,
        .equip_cnt = test->equipped, .total_weight = 3, .notice = 0x80,
        .redraw = 0x80, .update = 0x80 };
    int16_t timed[TMD_MAX] = { [TMD_BLIND] = test->blind };
    struct player actor = { .upkeep = &upkeep, .depth = test->depth,
        .body = { .slots = &slot, .count = 1 }, .class = &actor_class,
        .timed = timed, .obj_k = &learned, .unignoring = 1 };
    *known = (struct object) { .kind = &kind, .number = 1, .weight = 3,
        .tval = kind.tval, .sval = kind.sval };
    *item = *known;
    item->known = known;
    item->timeout = test->timeout;
    if (test->no_fuel) of_on(item->flags, OF_NO_FUEL);
    if (test->burns_out) of_on(item->flags, OF_BURNS_OUT);
    gear_insert_end(&actor, item);
    if (test->equipped) slot.obj = item;
    player = &actor;
    turn = test->tick;
    character_dungeon = true;
    messages_init();
    int flushes = 0;
    event_add_handler(EVENT_INPUT_FLUSH, count_flush, &flushes);
    player_update_light(&actor);
    printf("%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%lu\t%lu\t%lu\t%d\t%d\t%s\n",
        test->name, test->depth, test->tick, test->equipped, test->is_light,
        test->timeout, test->blind, test->no_fuel, test->burns_out,
        actor.gear ? actor.gear->timeout : -1, slot.obj != NULL,
        actor.gear_k != NULL, upkeep.equip_cnt, upkeep.total_weight,
        (unsigned long)upkeep.notice, (unsigned long)upkeep.update,
        (unsigned long)upkeep.redraw, flushes, messages_num(), message_str(0));
    event_remove_handler(EVENT_INPUT_FLUSH, count_flush, &flushes);
    messages_free();
    if (actor.gear) {
        object_free(actor.gear_k);
        object_free(actor.gear);
    }
    player = NULL;
}

int main(void)
{
    struct angband_constants constants = { .day_length = 20, .pack_size = 2,
        .quiver_size = 1, .quiver_slot_size = 8, .thrown_quiver_mult = 2 };
    z_info = &constants;
    const struct light_case cases[] = {
        { "daylight", 0, 99, 1, 1, 41, 0, 0, 0 },
        { "night-start", 0, 100, 1, 1, 41, 0, 0, 0 },
        { "next-day", 0, 200, 1, 1, 41, 0, 0, 0 },
        { "dungeon", 2, 1, 1, 1, 21, 0, 0, 0 },
        { "unequipped", 2, 1, 0, 1, 41, 0, 0, 0 },
        { "non-light", 2, 1, 1, 0, 41, 0, 0, 0 },
        { "no-fuel", 2, 1, 1, 1, 1, 0, 1, 1 },
        { "unlit", 2, 1, 1, 1, 0, 0, 0, 1 },
        { "negative-timeout", 2, 1, 1, 1, -3, 0, 0, 0 },
        { "above-hundred", 2, 1, 1, 1, 102, 0, 0, 0 },
        { "hundred", 2, 1, 1, 1, 101, 0, 0, 0 },
        { "below-hundred", 2, 1, 1, 1, 100, 0, 0, 0 },
        { "above-warning", 2, 1, 1, 1, 61, 0, 0, 0 },
        { "between-warnings", 2, 1, 1, 1, 40, 0, 0, 0 },
        { "blind-warning", 2, 1, 1, 1, 41, 1, 0, 0 },
        { "blind-last-tick", 2, 1, 1, 1, 1, 1, 0, 1 },
        { "lamp-out", 2, 1, 1, 1, 1, 0, 0, 0 },
        { "torch-out", 2, 1, 1, 1, 1, 0, 0, 1 },
    };
    puts("case\tdepth\tturn\tequipped\tis_light\ttimeout\tblind\tno_fuel\tburns_out\tremaining\tworn\tknown\tequip_count\tweight\tnotice\tupdate\tredraw\tflushes\tmessages\tmessage");
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) capture(&cases[i]);
    cmdq_release();
    return 0;
}
