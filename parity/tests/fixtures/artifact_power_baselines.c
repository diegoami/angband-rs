/* Exercise the pinned static baseline helpers with synthetic numeric records. */
#include <inttypes.h>
#include <stdio.h>
#include "obj-gear.h"

/* Build this in place of the oracle test core's obj-randart.c.o. */
#include "obj-randart.c"

#define SEED UINT32_C(0x15239d79)

static void run_case(const char *label, struct artifact *artifacts, size_t count)
{
    size_t i;
    int tval;
    int sample_count = 0;
    struct artifact_set_data *data;

    a_info = artifacts;
    z_info->a_max = count;
    Rand_value = SEED;
    for (i = 0; i < count; ++i) {
        int power;
        artifacts[i].aidx = i;
        artifacts[i].alloc_prob = 20 + i;
        power = artifact_power(i, "fixture", true);
        printf("artifact-baseline %s-draw %zu %d %" PRIu32 "\n", label, i, power, Rand_value);
    }

    Rand_value = SEED;
    data = artifact_set_data_new();
    store_base_power(data);
    for (tval = 0; tval < TV_MAX; ++tval) {
        sample_count += data->tv_num[tval];
    }
    printf("artifact-baseline %s-summary %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %" PRIu32 "\n",
        label, data->min_power, data->max_power, sample_count, data->avg_power,
        data->var_power, data->total, data->neg_power_total, data->melee_total,
        data->bow_total, data->armor_total, data->shield_total, data->cloak_total,
        data->headgear_total, data->glove_total, data->boot_total, data->other_total, Rand_value);
    for (i = 0; i < count; ++i) {
        printf("artifact-baseline %s-entry %zu %d %d %d %d\n", label, i,
            data->base_power[i], data->base_item_level[i], data->base_item_prob[i],
            data->base_art_alloc[i]);
    }
    for (tval = 0; tval < TV_MAX; ++tval) {
        printf("artifact-baseline %s-type %d %d %d %d %d\n", label, tval,
            data->min_tv_power[tval], data->max_tv_power[tval], data->tv_num[tval],
            data->avg_tv_power[tval]);
    }
    artifact_set_data_free(data);
}

int main(void)
{
    struct object_base base = { 0 };
    struct object_kind kinds[] = {
        { 0 },
        { .tval = TV_POTION, .sval = 1 },
        { .tval = TV_POTION, .sval = 2, .power = INHIBIT_POWER },
        { .tval = TV_POTION, .sval = 3, .power = INHIBIT_POWER + 7 },
        { .tval = TV_SWORD, .sval = 1 },
        { .tval = TV_BOW, .sval = 1 },
        { .tval = TV_SOFT_ARMOR, .sval = 1 },
        { .tval = TV_SHIELD, .sval = 1 },
        { .tval = TV_CLOAK, .sval = 1 },
        { .tval = TV_HELM, .sval = 1 },
        { .tval = TV_GLOVES, .sval = 1 },
        { .tval = TV_BOOTS, .sval = 1 },
        { .tval = TV_DIGGING, .sval = 1 },
    };
    struct obj_property properties[OBJ_MOD_MAX] = { { 0 } };
    struct object curse_object = {
        .kind = &kinds[1], .tval = TV_POTION, .sval = 1, .to_h = -2,
        .time = { .base = 2, .dice = 2, .sides = 9 },
    };
    struct curse curse_records[] = {
        { 0 }, { .name = "test condition", .obj = &curse_object },
    };
    int curse_twenty[] = { 0, 20 };
    int curse_thirty[] = { 0, 30 };
    struct artifact mixed[] = {
        { 0 },
        { .name = "fixture", .tval = TV_POTION, .sval = 1, .to_h = 1 },
        { .name = "fixture", .tval = TV_SWORD, .sval = 1, .to_h = 3 },
        { .name = "fixture", .tval = TV_POTION, .sval = 1, .curses = curse_twenty },
        { .name = "fixture", .tval = TV_BOW, .sval = 99 },
        { .name = "fixture", .tval = TV_POTION, .sval = 1, .to_h = 3 },
        { .name = "fixture", .tval = TV_SWORD, .sval = 1, .to_h = 6, .curses = curse_twenty },
        { .name = "fixture", .tval = TV_POTION, .sval = 1, .to_h = 4, .curses = curse_thirty },
        { .name = "fixture", .tval = TV_POTION, .sval = 2 },
        { .name = "fixture", .tval = TV_POTION, .sval = 3 },
        { .name = "fixture", .tval = TV_BOW, .sval = 1 },
        { .name = "fixture", .tval = TV_SOFT_ARMOR, .sval = 1 },
        { .name = "fixture", .tval = TV_SHIELD, .sval = 1 },
        { .name = "fixture", .tval = TV_CLOAK, .sval = 1 },
        { .name = "fixture", .tval = TV_HELM, .sval = 1 },
        { .name = "fixture", .tval = TV_GLOVES, .sval = 1 },
        { .name = "fixture", .tval = TV_BOOTS, .sval = 1 },
        { .name = "fixture", .tval = TV_DIGGING, .sval = 1 },
    };
    struct artifact threshold[] = {
        { 0 },
        { .name = "fixture", .tval = TV_POTION, .sval = 2 },
        { .name = "fixture", .tval = TV_POTION, .sval = 3 },
    };
    struct artifact above[] = {
        { .name = "fixture", .tval = TV_POTION, .sval = 3 },
    };
    struct angband_constants constants = {
        .k_max = N_ELEMENTS(kinds),
        .property_max = N_ELEMENTS(properties),
        .curse_max = N_ELEMENTS(curse_records),
    };
    struct equip_slot shooting = { .type = EQUIP_BOW, .name = "shooting" };
    struct player scoring_player = { .body = { .count = 1, .slots = &shooting } };
    size_t i;

    for (i = 0; i < N_ELEMENTS(kinds); ++i) {
        kinds[i].name = "sample";
        kinds[i].base = &base;
        kinds[i].kidx = i;
        kinds[i].level = 10 + i;
        kinds[i].alloc_prob = 30 + i;
    }
    for (i = 0; i < N_ELEMENTS(properties); ++i) {
        properties[i].type = OBJ_PROPERTY_MOD;
        properties[i].index = i;
    }
    z_info = &constants;
    k_info = kinds;
    obj_properties = properties;
    curses = curse_records;
    player = &scoring_player;
    Rand_quick = true;

    run_case("mixed", mixed, N_ELEMENTS(mixed));
    run_case("threshold", threshold, N_ELEMENTS(threshold));
    run_case("above", above, N_ELEMENTS(above));
    run_case("empty", NULL, 0);
    return 0;
}
