/* Exercise the pinned combat counters on synthetic artifact and base templates. */
#include <stdio.h>

/* Build this in place of the oracle test core's obj-randart.c.o. */
#include "obj-randart.c"

int main(void)
{
    size_t i, ability;
    struct angband_constants constants = { .k_max = 1, .brand_max = 5, .slay_max = 4 };
    bool brands[] = { false, true, true, false, true };
    bool slays[] = { false, true, false, true };
    const struct {
        const char *label;
        int tval;
        void (*count)(const struct artifact *, struct artifact_set_data *);
        int to_hit, to_dam, to_ac, min_ac;
        int dice, weight;
        int blows, shots, might, tunnel;
        bool marked;
    } cases[] = {
        { "digging-edge", TV_DIGGING, count_weapon_abilities, 18, 9, 20, -1, 5, 48, 2, 0, 0, 1, true },
        { "polearm-super", TV_POLEARM, count_weapon_abilities, 9, 3, 21, 30, 6, 50, 3, 0, 0, -1, false },
        { "hafted-quiet", TV_HAFTED, count_weapon_abilities, 11, 5, 14, 17, 2, 50, -1, 0, 0, 0, false },
        { "sword-damage", TV_SWORD, count_weapon_abilities, 23, 15, 19, 18, 4, 50, 0, 0, 0, 0, false },
        { "bow-edge", TV_BOW, count_bow_abilities, 17, 3, 20, -1, 3, 50, 0, 10, 2, 0, true },
        { "bow-super", TV_BOW, count_bow_abilities, 10, 16, 34, 2, 3, 50, 0, 11, 3, 0, false },
        { "bow-quiet", TV_BOW, count_bow_abilities, 14, 8, 19, 0, 3, 50, 0, -1, 0, 0, false },
        { "gloves", TV_GLOVES, count_nonweapon_abilities, 9, 3, 20, -1, 3, 45, 3, 11, 0, 1, true },
        { "boots", TV_BOOTS, count_nonweapon_abilities, 13, -4, 20, -4, 3, 50, 0, 0, 0, 0, false },
        { "shield", TV_SHIELD, count_nonweapon_abilities, 0, 8, 20, 0, 3, 50, 0, 0, 0, 0, false },
        { "helm", TV_HELM, count_nonweapon_abilities, 5, -1, 20, -1, 3, 50, 0, 0, 0, 0, false },
        { "crown", TV_CROWN, count_nonweapon_abilities, 4, -2, 20, -2, 3, 50, 0, 0, 0, 0, false },
        { "cloak", TV_CLOAK, count_nonweapon_abilities, 10, 5, 20, -8, 3, 50, 0, 0, 0, 0, false },
        { "soft-armor", TV_SOFT_ARMOR, count_nonweapon_abilities, 4, -2, 20, 0, 3, 50, 0, 0, 0, 0, false },
        { "hard-armor", TV_HARD_ARMOR, count_nonweapon_abilities, 4, -2, 20, -10, 3, 50, 0, 0, 0, 0, false },
        { "dragon-armor", TV_DRAG_ARMOR, count_nonweapon_abilities, 4, -2, 20, 1, 3, 50, 0, 0, 0, 0, false },
        { "armor-super", TV_HARD_ARMOR, count_nonweapon_abilities, 4, -2, 21, -5, 3, 50, 0, 0, 0, 0, false },
        { "armor-no-super", TV_HARD_ARMOR, count_nonweapon_abilities, 4, -2, 21, 7, 3, 50, 0, 0, 0, 0, false },
        { "generic-ring", TV_RING, count_nonweapon_abilities, 15, 11, 20, -7, 3, 49, -1, -1, -1, -1, false },
    };
    struct object_kind kind = { .sval = 1, .dd = 3, .weight = 50 };
    struct artifact_set_data *data;
    z_info = &constants;
    k_info = &kind;
    data = artifact_set_data_new();
    kind.to_h = (random_value){ .base = 2, .dice = 2, .sides = 9, .m_bonus = 7 };
    kind.to_d = (random_value){ .base = -5, .dice = 3, .sides = 8, .m_bonus = 12 };
    for (i = 0; i < N_ELEMENTS(cases); ++i) {
        struct artifact artifact = {
            .tval = cases[i].tval,
            .sval = 1,
            .to_h = cases[i].to_hit,
            .to_d = cases[i].to_dam,
            .to_a = cases[i].to_ac,
            .dd = cases[i].dice,
            .weight = cases[i].weight,
        };
        int before[ART_IDX_TOTAL];
        kind.tval = artifact.tval;
        kind.to_a = (random_value){ .base = cases[i].min_ac - 1, .dice = 1, .sides = 7, .m_bonus = 11 };
        artifact.modifiers[OBJ_MOD_BLOWS] = cases[i].blows;
        artifact.modifiers[OBJ_MOD_SHOTS] = cases[i].shots;
        artifact.modifiers[OBJ_MOD_MIGHT] = cases[i].might;
        artifact.modifiers[OBJ_MOD_TUNNEL] = cases[i].tunnel;
        if (cases[i].marked) {
            of_on(artifact.flags, OF_AGGRAVATE);
            of_on(artifact.flags, OF_BLESSED);
            of_on(artifact.flags, OF_SEE_INVIS);
            artifact.brands = brands;
            artifact.slays = slays;
        }
        memcpy(before, data->art_probs, sizeof(before));
        cases[i].count(&artifact, data);
        for (ability = 0; ability < ART_IDX_TOTAL; ++ability) {
            printf("artifact-combat %s %zu %d\n", cases[i].label, ability,
                data->art_probs[ability] - before[ability]);
        }
    }
    for (ability = 0; ability < ART_IDX_TOTAL; ++ability) {
        printf("artifact-combat total %zu %d\n", ability, data->art_probs[ability]);
    }
    artifact_set_data_free(data);
    return 0;
}
