/* Synthetic inputs for the pinned C equipment and gear queries. */
#include <stdio.h>

#include "angband.h"
#include "init.h"
#include "obj-gear.h"
#include "obj-tval.h"
#include "object.h"
#include "player-calcs.h"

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

    report("equipped-slot-missing", equipped_item_slot(player.body, NULL));
    report("equipped-slot-worn", equipped_item_slot(player.body, &objects[3]));
    report("equipped-slot-outside-body", equipped_item_slot(player.body, &objects[5]));
    report("equipped-slot-empty-body", equipped_item_slot(no_body.body, &objects[3]));
    slots[4].obj = &objects[3];
    report("equipped-slot-first-match", equipped_item_slot(player.body, &objects[3]));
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
    struct equip_slot slots[9] = { 0 };
    struct object *quiver[] = { &objects[1], NULL, &objects[2], &objects[4] };
    struct object *inven[24] = {
        [2] = &objects[1], [1] = &objects[2], [22] = &objects[3],
        [7] = &objects[4], [23] = &objects[5],
    };
    struct player_upkeep upkeep = { .quiver = quiver, .inven = inven };
    struct player player = { .body = { .count = 8, .slots = &slots[1] }, .upkeep = &upkeep };
    static struct angband_constants constants = { .quiver_size = 3, .pack_size = 23 };
    z_info = &constants;
    slots[0].obj = &objects[2];
    slots[8].obj = &objects[1];

    report("shortcut-equipment", gear_to_label(&player, &objects[1]));
    report("shortcut-quiver", gear_to_label(&player, &objects[2]));
    report("shortcut-pack-uppercase", gear_to_label(&player, &objects[3]));
    report("shortcut-pack-past-quiver-limit", gear_to_label(&player, &objects[4]));
    report("shortcut-past-pack-limit", gear_to_label(&player, &objects[5]));
    report("shortcut-missing", gear_to_label(&player, &objects[6]));
}

static void wield_slots(void)
{
    struct object rings[2] = { { .tval = TV_RING }, { .tval = TV_RING } };
    struct equip_slot slots[] = {
        { .type = EQUIP_BOW },
        { .type = EQUIP_RING },
        { .type = EQUIP_RING },
        { .type = EQUIP_LIGHT },
        { .type = EQUIP_RING },
        { .type = EQUIP_WEAPON },
        { .type = EQUIP_BOW },
        { .type = EQUIP_AMULET },
        { .type = EQUIP_CLOAK },
        { .type = EQUIP_SHIELD },
        { .type = EQUIP_GLOVES },
        { .type = EQUIP_BOOTS },
        { .type = EQUIP_BODY_ARMOR },
        { .type = EQUIP_HAT },
        { .type = EQUIP_RING },
    };
    struct player wearing = { .body = { .count = 12, .slots = &slots[2] } };
    struct player_body default_body = { .count = 1, .slots = &slots[0] };
    struct player *previous_player = player;
    struct player_body *previous_bodies = bodies;
    const struct {
        const char *label;
        int tval;
    } cases[] = {
        { "wield-first-open-ring", TV_RING },
        { "wield-light", TV_LIGHT },
        { "wield-digger", TV_DIGGING },
        { "wield-hafted", TV_HAFTED },
        { "wield-polearm", TV_POLEARM },
        { "wield-sword", TV_SWORD },
        { "wield-bow", TV_BOW },
        { "wield-amulet", TV_AMULET },
        { "wield-cloak", TV_CLOAK },
        { "wield-shield", TV_SHIELD },
        { "wield-gloves", TV_GLOVES },
        { "wield-boots", TV_BOOTS },
        { "wield-soft-armor", TV_SOFT_ARMOR },
        { "wield-hard-armor", TV_HARD_ARMOR },
        { "wield-dragon-armor", TV_DRAG_ARMOR },
        { "wield-helm", TV_HELM },
        { "wield-crown", TV_CROWN },
        { "wield-ammo", TV_ARROW },
        { "wield-potion", TV_POTION },
        { "wield-typeless", TV_NULL },
    };
    const struct object ring = { .tval = TV_RING };
    const struct object bow = { .tval = TV_BOW };

    player = &wearing;
    bodies = &default_body;
    for (size_t i = 0; i < sizeof(cases) / sizeof(*cases); ++i) {
        const struct object obj = { .tval = cases[i].tval };
        report(cases[i].label, wield_slot(&obj));
    }
    slots[2].obj = &rings[0];
    report("wield-second-open-ring", wield_slot(&ring));
    slots[4].obj = &rings[1];
    report("wield-full-rings", wield_slot(&ring));

    wearing.body.slots = &slots[3];
    wearing.body.count = 2;
    report("wield-alternate-body", wield_slot(&ring));
    report("wield-no-compatible-slot", wield_slot(&bow));
    wearing.body = (struct player_body) { 0 };
    report("wield-empty-body", wield_slot(&bow));
    player = previous_player;
    bodies = previous_bodies;
}

int main(void)
{
    equipment_queries();
    carried_queries();
    gear_labels();
    wield_slots();
    return 0;
}
