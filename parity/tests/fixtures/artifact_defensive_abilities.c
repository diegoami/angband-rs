/* Exercise the pinned defensive counters on synthetic artifact and base templates. */
#include <stdio.h>

/* Build this in place of the oracle test core's obj-randart.c.o. */
#include "obj-randart.c"

static void print_delta(const char *label, const char *stage, const int *counts, int *previous)
{
    size_t i;
    for (i = 0; i < ART_IDX_TOTAL; ++i) {
        printf("artifact-defense %s-%s %zu %d\n", label, stage, i, counts[i] - previous[i]);
        previous[i] = counts[i];
    }
}

int main(void)
{
    size_t i, j;
    struct angband_constants constants = { .k_max = 1 };
    struct activation fixture_activations[2] = { { 0 } };
    struct effect fixture_effect = { 0 };
    struct object_kind kind = { .sval = 1, .effect = &fixture_effect };
    const int modifiers[] = {
        OBJ_MOD_STR, OBJ_MOD_INT, OBJ_MOD_WIS, OBJ_MOD_DEX, OBJ_MOD_CON,
        OBJ_MOD_STEALTH, OBJ_MOD_SEARCH, OBJ_MOD_INFRA, OBJ_MOD_DAM_RED, OBJ_MOD_MOVES, OBJ_MOD_LIGHT,
    };
    const int flags[] = {
        OF_SUST_STR, OF_SUST_INT, OF_SUST_WIS, OF_SUST_DEX, OF_SUST_CON, OF_FREE_ACT,
        OF_HOLD_LIFE, OF_FEATHER, OF_SEE_INVIS, OF_TELEPATHY, OF_SLOW_DIGEST, OF_REGEN,
        OF_TRAP_IMMUNE, OF_PROT_FEAR, OF_PROT_BLIND, OF_PROT_CONF, OF_PROT_STUN,
    };
    const int basic_elements[] = { ELEM_ACID, ELEM_ELEC, ELEM_FIRE, ELEM_COLD };
    const int high_elements[] = {
        ELEM_POIS, ELEM_LIGHT, ELEM_DARK, ELEM_SOUND, ELEM_SHARD, ELEM_NEXUS,
        ELEM_NETHER, ELEM_CHAOS, ELEM_DISEN,
    };
    const int alternate_levels[] = { 0, -1, 2, 3 };
    const struct {
        const char *label;
        int tval, speed;
        int low[4];
        unsigned int high;
        int profile;
        unsigned int selected_flags, activations;
    } cases[] = {
        { "headgear-helm", TV_HELM, 4, { 1, 3, -1, 2 }, 0x155, 1, 0x1ffff, 1 },
        { "headgear-crown", TV_CROWN, 0, { 0 }, 0x066, 2, 0x5420, 0 },
        { "boots-normal", TV_BOOTS, 7, { 1, -1, 2, 3 }, 0x078, 1, 0x1ffff, 2 },
        { "boots-super", TV_BOOTS, 8, { 0 }, 0x180, 2, 0x10000, 3 },
        { "cloak", TV_CLOAK, 3, { 1, 1, 0, 0 }, 0x1ff, 1, 0x1fffe, 0 },
        { "gloves", TV_GLOVES, 0, { 3, 0, 1, -1 }, 0x155, 1, 0x1ffff, 0 },
        { "shield-all", TV_SHIELD, 1, { 1, 1, 1, 1 }, 0x066, 2, 0x4484, 1 },
        { "soft-all", TV_SOFT_ARMOR, 0, { 1, 1, 1, 1 }, 0x1ff, 1, 0x1ffff, 3 },
        { "hard-mixed", TV_HARD_ARMOR, 0, { 3, 1, 1, 2 }, 0x078, 1, 0x18000, 2 },
        { "dragon-mixed", TV_DRAG_ARMOR, 2, { 3, 3, 1, -1 }, 0x180, 2, 0x2222, 1 },
        { "generic-ring", TV_RING, 8, { 3, 3, 3, 3 }, 0x1ff, 1, 0x1ffff, 0 },
        { "digging", TV_DIGGING, 0, { 0 }, 0, 0, 0x100, 0 },
        { "bow", TV_BOW, 0, { 0 }, 0, 0, 0x100, 0 },
        { "empty-artifact", TV_CLOAK, -8, { 0 }, 0, 0, 0, 0 },
    };
    struct artifact_set_data *data;
    z_info = &constants;
    k_info = &kind;
    data = artifact_set_data_new();
    for (j = 0; j < N_ELEMENTS(flags); ++j) {
        of_on(kind.flags, flags[j]);
    }
    for (i = 0; i < N_ELEMENTS(cases); ++i) {
        struct artifact artifact = { .tval = cases[i].tval, .sval = 1 };
        int previous[ART_IDX_TOTAL];
        kind.tval = artifact.tval;
        artifact.activation = (cases[i].activations & 1) ? &fixture_activations[0] : NULL;
        kind.activation = (cases[i].activations & 2) ? &fixture_activations[1] : NULL;
        for (j = 0; j < N_ELEMENTS(modifiers); ++j) {
            switch (cases[i].profile) {
                case 1: artifact.modifiers[modifiers[j]] = (int)j + 1; break;
                case 2: artifact.modifiers[modifiers[j]] = (int)j % 3 - 1; break;
                default: artifact.modifiers[modifiers[j]] = (int)j % 2 - 1;
            }
        }
        artifact.modifiers[OBJ_MOD_SPEED] = cases[i].speed;
        for (j = 0; j < N_ELEMENTS(flags); ++j) {
            if (cases[i].selected_flags & (1u << j)) {
                of_on(artifact.flags, flags[j]);
            }
        }
        for (j = 0; j < N_ELEMENTS(basic_elements); ++j) {
            artifact.el_info[basic_elements[j]].res_level = cases[i].low[j];
        }
        for (j = 0; j < N_ELEMENTS(high_elements); ++j) {
            artifact.el_info[high_elements[j]].res_level =
                (cases[i].high & (1u << j)) ? 1 : alternate_levels[j % 4];
        }

        memcpy(previous, data->art_probs, sizeof(previous));
        count_modifiers(&artifact, data);
        print_delta(cases[i].label, "modifiers", data->art_probs, previous);
        count_low_resists(&artifact, data);
        print_delta(cases[i].label, "low", data->art_probs, previous);
        count_high_resists(&artifact, data);
        print_delta(cases[i].label, "high", data->art_probs, previous);
        count_abilities(&artifact, data);
        print_delta(cases[i].label, "flags", data->art_probs, previous);
    }
    for (j = 0; j < ART_IDX_TOTAL; ++j) {
        printf("artifact-defense total %zu %d\n", j, data->art_probs[j]);
    }
    artifact_set_data_free(data);
    return 0;
}
