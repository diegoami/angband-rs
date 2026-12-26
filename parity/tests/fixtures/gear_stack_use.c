/* Exercise pinned stack use with synthetic carried and remembered records. */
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

enum kind_index { FOOD, WAND, ARROW, OTHER_ARROW, LIGHT };
enum { TARGET = 1, COUNT = 3 };

static struct object_kind kinds[] = {
    [FOOD] = { .tval = TV_FOOD, .sval = 1, .name = "& Test ration~", .aware = true },
    [WAND] = { .tval = TV_WAND, .sval = 1, .name = "Test cell", .aware = true },
    [ARROW] = { .tval = TV_ARROW, .sval = 1, .name = "& Test shaft~", .aware = true },
    [OTHER_ARROW] = { .tval = TV_ARROW, .sval = 2, .name = "& Test dart~", .aware = true },
    [LIGHT] = { .tval = TV_LIGHT, .sval = 1, .name = "& Test lamp~", .aware = true },
};
static struct artifact artifact = { .name = "Test sample" };
static struct player_class actor_class;
static struct angband_constants constants = {
    .pack_size = 3, .quiver_size = 2, .quiver_slot_size = 8, .thrown_quiver_mult = 2,
};

struct use_case {
    const char *label;
    enum kind_index kinds[COUNT];
    int amount;
    bool message;
    bool equipped;
    int track;
    bool none_left;
};

struct messages_seen {
    char text[3][160];
    size_t count;
};

static void record_message(game_event_type event, game_event_data *data, void *user)
{
    struct messages_seen *seen = user;
    if (event != EVENT_MESSAGE || !data || !data->message.msg ||
        data->message.type != MSG_GENERIC || seen->count >= N_ELEMENTS(seen->text)) abort();
    snprintf(seen->text[seen->count++], sizeof(*seen->text), "%s", data->message.msg);
}

static int tag(const struct object *obj)
{
    return obj ? obj->origin_depth : 0;
}

static void list_slots(struct object *const *items, size_t count)
{
    for (size_t i = 0; i < count; ++i) printf("%s%d", i ? "," : "", tag(items[i]));
    putchar('|');
}

static void list_stack(const struct object *obj)
{
    printf(" (%d, %d)", obj ? obj->number : -1, obj ? obj->pval : -1);
}

static void check_pile(struct object *head, struct object *const *records, bool whole)
{
    struct object *previous = NULL;
    for (int i = 0; i < COUNT; ++i) {
        if (whole && i == TARGET) continue;
        if (head != records[i] || head->prev != previous || tag(head) != i + 1) abort();
        previous = head;
        head = head->next;
    }
    if (head) abort();
}

static void check(const struct use_case *test)
{
    const int amount[] = { 2, test->equipped ? 1 : 5, 3 };
    const int weight[] = { 2, 3, 5 };
    struct object *real[COUNT], *known[COUNT];
    struct object *old_pack[4] = { 0 }, *old_quiver[2] = { 0 }, learned = { 0 };
    int16_t timed[TMD_MAX] = { 0 };
    struct messages_seen seen = { 0 };
    struct equip_slot body = { .type = EQUIP_LIGHT, .name = "light" };
    struct player_upkeep upkeep = { .inven = old_pack, .quiver = old_quiver };
    struct player actor = {
        .body = { .slots = &body, .count = 1 }, .state = { .ammo_tval = TV_ARROW },
        .class = &actor_class, .upkeep = &upkeep, .unignoring = 1, .obj_k = &learned, .timed = timed,
    };
    bool whole = test->amount >= amount[TARGET];
    bool none_left = test->none_left;
    player = &actor;
    character_dungeon = false;
    kinds[test->kinds[TARGET]].everseen = false;
    for (int i = 0; i < COUNT; ++i) {
        enum kind_index type = test->kinds[i];
        struct object_kind *kind = &kinds[type];
        bool charged = type == WAND && i == TARGET;
        real[i] = object_new();
        known[i] = object_new();
        *real[i] = (struct object) {
            .kind = kind, .known = known[i], .tval = kind->tval, .sval = kind->sval,
            .number = amount[i], .weight = weight[i], .origin_depth = i + 1,
            .oidx = i + 1, .pval = charged ? 13 : 0,
            .artifact = type == LIGHT ? &artifact : NULL,
        };
        *known[i] = *real[i];
        known[i]->known = NULL;
        known[i]->oidx += 10;
        if (charged) {
            known[i]->number = 4;
            known[i]->pval = 8;
        }
        gear_insert_end(&actor, real[i]);
        upkeep.total_weight += amount[i] * weight[i];
    }
    body.obj = test->equipped ? real[TARGET] : NULL;
    upkeep.equip_cnt = test->equipped;
    calc_inventory(&actor);
    upkeep.notice = 0x80;
    upkeep.update = 0x80;
    track_object(&upkeep, real[test->track]);
    upkeep.redraw = 0x80;
    character_dungeon = true;
    cmdq_flush();
    if (cmdq_push(CMD_HELP) || !cmdq_pop(CTX_GAME)) abort();
    messages_init();
    event_add_handler(EVENT_MESSAGE, record_message, &seen);

    struct object *used = gear_object_for_use(&actor, real[TARGET], test->amount,
        test->message, &none_left);
    if (!used || !used->known || used->prev || used->next || used->known->prev ||
        used->known->next || used->known->known || tag(used) != 2 || tag(used->known) != 2 ||
        (whole ? used->oidx != 2 || used->known->oidx != 12 : used->oidx || used->known->oidx) ||
        (whole && (used != real[TARGET] || used->known != known[TARGET])) ||
        (!whole && (used == real[TARGET] || used->known == known[TARGET])) ||
        none_left != (whole || test->none_left) ||
        upkeep.object != (whole && test->track == TARGET ? NULL : real[test->track]) ||
        kinds[test->kinds[TARGET]].everseen != test->message || (cmdq_push(CMD_REPEAT) == 0) == whole ||
        messages_num() != seen.count) abort();
    check_pile(actor.gear, real, whole);
    check_pile(actor.gear_k, known, whole);
    for (int i = 0; i < COUNT; ++i) {
        if (real[i]->known != known[i] || real[i]->oidx != i + 1 || known[i]->oidx != i + 11) abort();
    }

    printf("gear-stack-use %s %d %d %d %d %lu %lu %lu %d %d",
        test->label, none_left, tag(upkeep.object), upkeep.total_weight, upkeep.equip_cnt,
        (unsigned long)upkeep.notice, (unsigned long)upkeep.update, (unsigned long)upkeep.redraw,
        upkeep.inven_cnt, upkeep.quiver_cnt);
    list_stack(used);
    list_stack(used->known);
    list_stack(whole ? NULL : real[TARGET]);
    list_stack(whole ? NULL : known[TARGET]);
    printf(" |%d|", tag(body.obj));
    list_slots(upkeep.inven, N_ELEMENTS(old_pack));
    list_slots(upkeep.quiver, N_ELEMENTS(old_quiver));
    for (size_t i = 0; i < seen.count; ++i) printf("%s%s", i ? "|" : "", seen.text[i]);
    puts("|");

    event_remove_handler(EVENT_MESSAGE, record_message, &seen);
    messages_free();
    if (!whole) {
        object_free(used->known);
        object_free(used);
    }
    for (int i = 0; i < COUNT; ++i) {
        object_free(known[i]);
        object_free(real[i]);
    }
    player = NULL;
}

int main(void)
{
    const struct use_case cases[] = {
        { "pack-split", { FOOD, FOOD, FOOD }, 2, true, false, 1, false },
        { "pack-clamp", { FOOD, FOOD, FOOD }, 9, true, false, 1, false },
        { "quiver-split", { FOOD, ARROW, OTHER_ARROW }, 2, true, false, 1, false },
        { "quiver-whole", { FOOD, ARROW, OTHER_ARROW }, 5, true, false, 2, false },
        { "equipped-whole", { FOOD, LIGHT, FOOD }, 1, true, true, 0, false },
        { "charge-split", { FOOD, WAND, WAND }, 2, true, false, 1, true },
        { "charge-whole", { FOOD, WAND, WAND }, 5, true, false, 1, false },
        { "silent-split", { FOOD, WAND, FOOD }, 1, false, false, 0, false },
    };
    z_info = &constants;
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) check(&cases[i]);
    cmdq_release();
    return 0;
}
