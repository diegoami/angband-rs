/* Exercise pinned numeric calibration with synthetic templates and base records. */
#include <stdio.h>
#include "obj-gear.h"

/* Build this in place of the oracle test core's obj-randart.c.o. */
#include "obj-randart.c"

int main(void)
{
    size_t i;
    struct object_base base = { 0 };
    struct object_kind kinds[] = {
        { 0 },
        { .tval = TV_SWORD, .sval = 1 },
        { .tval = TV_POLEARM, .sval = 1 },
        { .tval = TV_BOW, .sval = 1 },
        { .tval = TV_SOFT_ARMOR, .sval = 1 },
        { .tval = TV_SHIELD, .sval = 1 },
        { .tval = TV_CLOAK, .sval = 1 },
        { .tval = TV_HELM, .sval = 1 },
        { .tval = TV_GLOVES, .sval = 1 },
        { .tval = TV_BOOTS, .sval = 1 },
        { .tval = TV_POTION, .sval = 1 },
        { .tval = TV_POTION, .sval = 2, .power = INHIBIT_POWER + 7 },
        { .tval = TV_RING, .sval = 1 },
        { .tval = TV_RING, .sval = 2 },
        { .tval = TV_DIGGING, .sval = 1 },
    };
    struct obj_property properties[OBJ_MOD_MAX + 2] = { { 0 } };
    struct artifact artifacts[] = {
        { 0 },
        { .name = "sample", .tval = TV_SWORD, .sval = 1, .to_h = 18, .to_d = 3 },
        { .name = "sample", .tval = TV_SHIELD, .sval = 1 },
        { .name = "sample", .tval = TV_POLEARM, .sval = 1, .to_d = 16 },
        { .name = "sample The One Ring reference", .tval = TV_RING, .sval = 1, .to_h = 6 },
        { .name = "sample", .tval = TV_SOFT_ARMOR, .sval = 1 },
        { .name = "sample", .tval = TV_BOW, .sval = 1, .to_h = 16 },
        { .name = "sample", .tval = TV_POTION, .sval = 1 },
        { .name = "sample", .tval = TV_SWORD, .sval = 1, .to_h = -7 },
        { .name = "sample", .tval = TV_CLOAK, .sval = 1 },
        { .name = "sample", .tval = TV_HELM, .sval = 1 },
        { .name = "sample", .tval = TV_GLOVES, .sval = 1 },
        { .name = "sample", .tval = TV_BOOTS, .sval = 1 },
        { .name = "sample", .tval = TV_POTION, .sval = 2 },
        { .name = "sample", .tval = TV_RING, .sval = 2, .to_h = 4 },
        { .name = "sample the one ring reference", .tval = TV_RING, .sval = 1 },
        { .name = "sample", .tval = TV_SWORD, .sval = 1, .to_h = 10 },
        { .name = "sample", .tval = TV_SWORD, .sval = 1, .to_h = 4 },
        { .name = "sample", .tval = TV_POLEARM, .sval = 1, .to_h = 5 },
        { .name = "sample", .tval = TV_DIGGING, .sval = 1, .to_h = 2, .to_d = 6 },
    };
    struct angband_constants constants = {
        .k_max = N_ELEMENTS(kinds),
        .a_max = N_ELEMENTS(artifacts),
        .property_max = N_ELEMENTS(properties),
    };
    struct equip_slot shooting = { .type = EQUIP_BOW, .name = "shooting" };
    struct player scoring_player = { .body = { .count = 1, .slots = &shooting } };
    struct artifact_set_data *data;

    for (i = 0; i < N_ELEMENTS(kinds); ++i) {
        kinds[i].name = "kind";
        kinds[i].base = &base;
        kinds[i].kidx = i;
    }
    kf_on(kinds[13].kind_flags, KF_QUEST_ART);
    for (i = 0; i < OBJ_MOD_MAX; ++i) {
        properties[i].type = OBJ_PROPERTY_MOD;
        properties[i].index = i;
    }
    properties[OBJ_MOD_MAX].type = properties[OBJ_MOD_MAX + 1].type = OBJ_PROPERTY_FLAG;
    properties[OBJ_MOD_MAX].index = OF_FREE_ACT;
    properties[OBJ_MOD_MAX + 1].index = OF_TELEPATHY;

    artifacts[0].modifiers[OBJ_MOD_SEARCH] = 9;
    artifacts[4].modifiers[OBJ_MOD_SEARCH] = 5;
    artifacts[5].modifiers[OBJ_MOD_CON] = 1;
    artifacts[6].modifiers[OBJ_MOD_SHOTS] = 1;
    artifacts[7].modifiers[OBJ_MOD_SEARCH] = 1;
    artifacts[9].modifiers[OBJ_MOD_STEALTH] = 3;
    artifacts[10].modifiers[OBJ_MOD_WIS] = 3;
    artifacts[11].modifiers[OBJ_MOD_DEX] = 1;
    artifacts[12].modifiers[OBJ_MOD_SPEED] = 7;
    artifacts[13].modifiers[OBJ_MOD_LIGHT] = 2;
    artifacts[14].modifiers[OBJ_MOD_SEARCH] = 3;
    artifacts[15].modifiers[OBJ_MOD_SEARCH] = 1;
    artifacts[19].modifiers[OBJ_MOD_TUNNEL] = 1;
    artifacts[5].el_info[ELEM_ACID].res_level = 1;
    artifacts[5].el_info[ELEM_ELEC].res_level = 1;
    artifacts[5].el_info[ELEM_FIRE].res_level = 1;
    artifacts[5].el_info[ELEM_COLD].res_level = 1;
    of_on(artifacts[10].flags, OF_TELEPATHY);
    of_on(artifacts[11].flags, OF_FREE_ACT);
    for (i = 0; i < N_ELEMENTS(artifacts); ++i) {
        artifacts[i].aidx = i;
    }

    z_info = &constants;
    k_info = kinds;
    a_info = artifacts;
    obj_properties = properties;
    player = &scoring_player;
    Rand_quick = true;
    data = artifact_set_data_new();
    store_base_power(data);
    for (i = 0; i < N_ELEMENTS(artifacts); ++i) {
        printf("artifact-calibration baseline %zu %d\n", i, data->base_power[i]);
    }

    collect_artifact_data(data);
    for (i = 0; i < ART_IDX_TOTAL; ++i) {
        printf("artifact-calibration raw-ability %zu %d\n", i, data->art_probs[i]);
    }
    for (i = 0; i < TV_MAX; ++i) {
        printf("artifact-calibration raw-type %zu %d\n", i, data->tv_probs[i]);
    }

    /* Restore the fresh type counts before exercising the combined path. */
    memset(data->tv_probs, 0, TV_MAX * sizeof(*data->tv_probs));
    parse_frequencies(data);
    for (i = 0; i < ART_IDX_TOTAL; ++i) {
        printf("artifact-calibration weight-ability %zu %d\n", i, data->art_probs[i]);
    }
    for (i = 0; i < TV_MAX; ++i) {
        printf("artifact-calibration weight-type %zu %d %d\n", i, data->tv_probs[i], data->tv_freq[i]);
    }
    artifact_set_data_free(data);
    return 0;
}
