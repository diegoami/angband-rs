/* Exercise pinned autoinscriptions with synthetic item and rune records. */
#include <stdio.h>
#include <string.h>

#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "init.h"
#include "message.h"
#include "obj-ignore.h"
#include "obj-knowledge.h"
#include "object.h"
#include "player.h"
#include "project.h"

extern struct init_module rune_module;

static struct object_base base = { .tval = TV_POTION };
static struct object_kind kinds[] = {
    { 0 },
    { .name = "sample", .base = &base, .kidx = 1, .tval = TV_POTION, .aware = true },
    { .name = "paper", .base = &base, .kidx = 2, .tval = TV_POTION, .aware = true },
};
static struct player_upkeep upkeep;
static struct object learned = { .to_a = 1, .to_h = 1 };
static struct player actor = { .obj_k = &learned, .upkeep = &upkeep, .grid = { .x = 1, .y = 1 } };
static unsigned message_events;

static void count_message(game_event_type type, game_event_data *data, void *user)
{
    (void)type;
    (void)data;
    (void)user;
    ++message_events;
}

static struct object item(int kind, int properties, quark_t note)
{
    struct object result = {
        .kind = &kinds[kind], .tval = TV_POTION, .number = 1,
        .to_a = (properties & 1) != 0, .to_h = (properties & 2) != 0,
        .to_d = (properties & 4) != 0, .note = note,
    };
    return result;
}

static void report(const char *label, int result, quark_t note, int age)
{
    const char *text = quark_str(note);
    printf("apply-inscription %s %d %zu %d %u |%s|%s|\n", label, result, note,
           messages_num(), message_events, text ? text : "", message_str(age));
}

static quark_t gear(const char *label, struct object real, bool ignored)
{
    struct object known = item(real.kind->kidx, 0, 0);
    int result;
    if (ignored) {
        known.notice |= OBJ_NOTICE_IGNORE;
    }
    real.known = &known;
    actor.gear = &real;
    result = apply_autoinscription(&actor, &real);
    report(label, result, real.note, 0);
    actor.gear = NULL;
    return real.note;
}

int main(void)
{
    static struct obj_property properties[OF_MAX - 1 + OBJ_MOD_MAX];
    static struct projection elements[ELEM_HIGH_MAX];
    static struct angband_constants constants = {
        .k_max = N_ELEMENTS(kinds), .ordinary_kind_max = N_ELEMENTS(kinds),
        .property_max = OF_MAX - 1 + OBJ_MOD_MAX, .level_monster_max = 2,
    };
    char long_note[79];
    quark_t appended, left, right;
    struct object detached = item(1, 2, 0);
    struct object detached_known = item(1, 0, 0);
    struct object floor_left = item(1, 0, 0);
    struct object floor_right = item(1, 0, 0);
    struct object first = item(1, 0, 0);
    struct object second = item(2, 0, 0);
    struct object known_first = item(1, 0, 0);
    struct object known_second = item(2, 0, 0);
    int result;

    for (int i = 1; i < OF_MAX; ++i) {
        properties[i - 1].type = OBJ_PROPERTY_FLAG;
        properties[i - 1].index = i;
    }
    for (int i = 0; i < OBJ_MOD_MAX; ++i) {
        properties[OF_MAX - 1 + i].type = OBJ_PROPERTY_MOD;
        properties[OF_MAX - 1 + i].index = i;
    }
    z_info = &constants;
    obj_properties = properties;
    projections = elements;
    player = &actor;
    k_info = kinds;
    messages_init();
    event_add_handler(EVENT_MESSAGE, count_message, NULL);
    quarks_init();
    rune_module.init();
    rune_set_note(COMBAT_RUNE_TO_A, "{a}");
    rune_set_note(COMBAT_RUNE_TO_H, "{h}");
    rune_set_note(COMBAT_RUNE_TO_D, "{d}");
    add_autoinscription(1, "mark", true);
    add_autoinscription(1, "old", false);
    add_autoinscription(2, "", true);

    gear("rune-first", item(1, 7, 5), false);
    appended = gear("substring", item(1, 7, quark_add("x{a}y")), false);
    gear("duplicate", item(1, 7, appended), false);
    memset(long_note, 'x', sizeof(long_note) - 1);
    long_note[sizeof(long_note) - 1] = '\0';
    gear("bounded", item(1, 3, quark_add(long_note)), false);
    gear("aware-kind", item(1, 0, 5), false);
    kinds[1].aware = false;
    gear("unaware-kind", item(1, 0, 0), false);
    kinds[1].aware = true;
    kinds[1].note_aware = 5;
    gear("aware-same", item(1, 0, 5), false);
    kinds[1].note_aware = 0;
    gear("aware-remove", item(1, 0, 5), false);
    kinds[1].note_aware = 4;
    gear("empty-kind", item(2, 0, 0), false);
    gear("ignored", item(1, 0, 0), true);
    gear("ignored-rune", item(1, 1, 0), true);

    detached.known = &detached_known;
    result = apply_autoinscription(&actor, &detached);
    report("detached", result, detached.note, 0);

    cave = cave_new(2, 2);
    cave->squares[1][1].obj = &floor_left;
    result = apply_autoinscription(&actor, &floor_left);
    report("floor-kind", result, floor_left.note, 0);
    left = quark_add("floor-left");
    right = quark_add("floor-right");
    floor_left = item(1, 1, left);
    floor_right = item(1, 2, right);
    floor_right.next = &floor_left;
    floor_left.prev = &floor_right;
    cave->squares[1][1].obj = &floor_right;
    autoinscribe_ground(&actor);
    report("floor-first", 0, floor_right.note, 0);
    report("floor-second", 0, floor_left.note, 0);
    cave->squares[1][1].obj = NULL;
    cave_free(cave);
    cave = NULL;

    second.number = 2;
    known_second.number = 2;
    first.known = &known_first;
    second.known = &known_second;
    first.next = &second;
    second.prev = &first;
    actor.gear = &first;
    autoinscribe_pack(&actor);
    report("pack-first", 1, first.note, 1);
    report("pack-second", 1, second.note, 0);
    actor.gear = NULL;

    rune_module.cleanup();
    quarks_free();
    event_remove_handler(EVENT_MESSAGE, count_message, NULL);
    messages_free();
    return 0;
}
