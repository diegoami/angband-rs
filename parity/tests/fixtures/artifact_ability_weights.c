/* Exercise the pinned frequency stages with synthetic numeric observations. */
#include <stdio.h>

/* Build this in place of the oracle test core's obj-randart.c.o. */
#include "obj-randart.c"

static void print_abilities(const char *label, const char *stage, const int *weights)
{
    size_t i;
    for (i = 0; i < ART_IDX_TOTAL; ++i) {
        printf("artifact-frequency %s-%s %zu %d\n", label, stage, i, weights[i]);
    }
}

static void run_case(const char *label, int *abilities, int *types)
{
    size_t i;
    int cumulative[TV_MAX] = { 0 };
    struct artifact_set_data data = {
        .art_probs = abilities,
        .tv_probs = types,
        .tv_freq = cumulative,
        .total = 73,
        .bow_total = 3,
        .melee_total = 10,
        .armor_total = 11,
        .shield_total = 7,
        .cloak_total = 5,
        .headgear_total = 6,
        .glove_total = 4,
        .boot_total = 2,
        .other_total = 24,
    };
    rescale_freqs(&data);
    print_abilities(label, "scaled", abilities);
    adjust_freqs(&data);
    print_abilities(label, "adjusted", abilities);

    /* With zero loaded templates, the collector leaves the supplied type observations alone. */
    parse_frequencies(&data);
    print_abilities(label, "parsed", abilities);
    for (i = 0; i < TV_MAX; ++i) {
        printf("artifact-frequency %s-type %zu %d %d\n", label, i, types[i], cumulative[i]);
    }
}

int main(void)
{
    size_t i;
    struct angband_constants constants = { 0 };
    int abilities[ART_IDX_TOTAL];
    int types[TV_MAX];
    int zero_abilities[ART_IDX_TOTAL] = { 0 };
    int zero_types[TV_MAX] = { [TV_SWORD] = 1, [TV_POLEARM] = -1 };

    z_info = &constants;
    for (i = 0; i < ART_IDX_TOTAL; ++i) {
        abilities[i] = ((int)i * 13 + 5) % 31 - 15;
    }
    abilities[ART_IDX_WEAPON_AGGR] = 1;
    abilities[ART_IDX_NONWEAPON_AGGR] = -3;
    abilities[ART_IDX_BOW_BRAND] = 0;
    abilities[ART_IDX_NONWEAPON_BRAND] = -1;
    abilities[ART_IDX_NONWEAPON_SLAY] = 1;
    abilities[ART_IDX_GEN_RFEAR] = 4;
    abilities[ART_IDX_GEN_SPEED_SUPER] = 5;
    abilities[ART_IDX_GEN_PSTUN] = 4;
    abilities[ART_IDX_MELEE_AC] = 0;
    for (i = 0; i < TV_MAX; ++i) {
        types[i] = ((int)i * 3) % 7 - 2;
    }
    types[TV_SWORD] = 5;
    types[TV_POLEARM] = -5;
    types[TV_HAFTED] = 7;

    run_case("mixed", abilities, types);
    run_case("zero", zero_abilities, zero_types);
    return 0;
}
