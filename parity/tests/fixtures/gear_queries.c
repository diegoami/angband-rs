/* Synthetic inputs for the pinned C equipment and gear queries. */
#include <stdio.h>

#include "angband.h"
#include "init.h"
#include "obj-gear.h"
#include "object.h"

static void report(const char *label, int value)
{
    printf("gear-query %s %d\n", label, value);
}

static int object_number(const struct object *objects, const struct object *obj)
{
    return obj ? (int)(obj - objects) : 0;
}

static void equipment_queries(void)
{
    struct object objects[6] = { 0 };
    struct equip_slot slots[] = {
        { .type = EQUIP_BOW, .name = "grip", .obj = &objects[5] },
        { .type = EQUIP_RING, .name = "wrist" },
        { .type = EQUIP_WEAPON, .name = "grip", .obj = &objects[3] },
        { .type = EQUIP_RING, .name = "Grip", .obj = &objects[4] },
        { .type = EQUIP_LIGHT, .name = "grip", .obj = &objects[2] },
        { .type = EQUIP_LIGHT, .name = "lantern", .obj = &objects[5] },
    };
    struct player player = { .body = { .count = 4, .slots = &slots[1] } };
    struct player no_body = { 0 };
    static struct equip_slot defaults[] = {
        { .type = EQUIP_WEAPON, .name = "untaken" },
        { .type = EQUIP_LIGHT, .name = "lamp" },
    };
    static struct player_body default_body = { .count = 1, .slots = &defaults[1] };
    bodies = &default_body;

    report("named-first-match", slot_by_name(&player, "grip"));
    report("named-exact-case", slot_by_name(&player, "Grip"));
    report("live-slot-type", slot_type_is(&player, 1, EQUIP_WEAPON));
    report("live-slot-other-type", slot_type_is(&player, 1, EQUIP_LIGHT));
    report("default-slot-type", slot_type_is(NULL, 0, EQUIP_LIGHT));
    report("default-slot-other-type", slot_type_is(NULL, 0, EQUIP_WEAPON));
    report("slot-empty", object_number(objects, slot_object(&player, 0)));
    report("slot-occupied", object_number(objects, slot_object(&player, 3)));
    report("equipped-by-name", object_number(objects, equipped_item_by_slot_name(&player, "grip")));
    report("empty-by-name", object_number(objects, equipped_item_by_slot_name(&player, "wrist")));
    report("no-body-by-name", object_number(objects, equipped_item_by_slot_name(&no_body, "wrist")));
    report("object-slot-worn", object_slot(player.body, &objects[3]));
    report("object-slot-outside-body", object_slot(player.body, &objects[5]));
    report("object-equipped", object_is_equipped(player.body, &objects[3]));
    report("object-unworn", object_is_equipped(player.body, &objects[5]));
}

static void carried_queries(void)
{
    struct object objects[5] = { 0 };
    struct object known = { 0 };
    struct object floor = { 0 };
    struct object *quiver[] = { &objects[1], NULL, &objects[4] };
    struct player_upkeep upkeep = { .quiver = quiver };
    struct player player = { .gear = &objects[4], .gear_k = &known, .upkeep = &upkeep };
    static struct angband_constants constants = { .quiver_size = 2 };
    z_info = &constants;
    objects[4].next = &objects[1];
    objects[1].prev = &objects[4];

    report("carried-head", object_is_carried(&player, &objects[4]));
    report("carried-tail", object_is_carried(&player, &objects[1]));
    report("carried-unlinked", object_is_carried(&player, &objects[2]));
    report("carried-known-alias", object_is_carried(&player, &known));
    report("carried-floor-alias", object_is_carried(&player, &floor));
    report("quivered", object_is_in_quiver(&player, &objects[1]));
    report("beyond-quiver-limit", object_is_in_quiver(&player, &objects[4]));
    report("gear-tail", object_number(objects, gear_last_item(&player)));
    player.gear = NULL;
    report("empty-gear", object_number(objects, gear_last_item(&player)));
}

static void gear_labels(void)
{
    struct object objects[7] = { 0 };
    struct equip_slot slots[8] = { 0 };
    struct object *quiver[] = { &objects[1], NULL, &objects[2], &objects[4] };
    struct object *inven[24] = {
        [2] = &objects[1], [1] = &objects[2], [22] = &objects[3],
        [7] = &objects[4], [23] = &objects[5],
    };
    struct player_upkeep upkeep = { .quiver = quiver, .inven = inven };
    struct player player = { .body = { .count = 8, .slots = slots }, .upkeep = &upkeep };
    static struct angband_constants constants = { .quiver_size = 3, .pack_size = 23 };
    z_info = &constants;
    slots[7].obj = &objects[1];

    report("shortcut-equipment", gear_to_label(&player, &objects[1]));
    report("shortcut-quiver", gear_to_label(&player, &objects[2]));
    report("shortcut-pack-uppercase", gear_to_label(&player, &objects[3]));
    report("shortcut-pack-past-quiver-limit", gear_to_label(&player, &objects[4]));
    report("shortcut-past-pack-limit", gear_to_label(&player, &objects[5]));
    report("shortcut-missing", gear_to_label(&player, &objects[6]));
}

int main(void)
{
    equipment_queries();
    carried_queries();
    gear_labels();
    return 0;
}
