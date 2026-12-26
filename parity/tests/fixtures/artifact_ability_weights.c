/* Exercise the pinned frequency stages with synthetic numeric observations. */
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

/* Build this in place of the oracle test core's obj-randart.c.o. */
#include "obj-randart.c"

static void print_abilities(const char *label, const char *stage, const int *weights)
{
    size_t i;
    for (i = 0; i < ART_IDX_TOTAL; ++i) {
        printf("artifact-frequency %s-%s %zu %d\n", label, stage, i, weights[i]);
    }
}

static struct artifact_set_data frequency_data(int *abilities, int *types, int *cumulative)
{
    return (struct artifact_set_data) {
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
}

static void run_case(const char *label, int *abilities, int *types)
{
    size_t i;
    int cumulative[TV_MAX] = { 0 };
    struct artifact_set_data data = frequency_data(abilities, types, cumulative);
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

static int report_selection(const char *label, int category, int step, int *table)
{
    size_t i;
    int selected = choose_ability(table);
    printf("artifact-ability-choice %s %d %d %d %u %" PRIu32 " %" PRIu32,
        label, category, step, selected, (unsigned int)Rand_quick, Rand_value, state_i);
    for (i = 0; i < RAND_DEG; ++i) printf(" %" PRIu32, STATE[i]);
    putchar('\n');
    return selected;
}

static void run_selection_cases(void)
{
    int abilities[ART_IDX_TOTAL];
    struct artifact_set_data data = frequency_data(abilities, NULL, NULL);
    int table[ART_IDX_TOTAL], limits[ART_IDX_TOTAL] = { 0 };
    const int signed_prefix[] = { 0, 1, 1, -1, 2, 2, 1, 3 };
    const int fixed_choices[] = { 1, 4, 7 };
    size_t i;
    int tval, step;

    for (i = 0; i < ART_IDX_TOTAL; ++i) {
        abilities[i] = ((int)i * 11 + 3) % 19 - 4;
    }
    abilities[ART_IDX_WEAPON_HIT] = -12;
    /* Calibrate the supplied observations without collecting over templates. */
    rescale_freqs(&data);
    adjust_freqs(&data);

    Rand_quick = false;
    Rand_value = 17;
    state_i = 0;
    Rand_state_init(23063);
    for (tval = 0; tval < TV_MAX; ++tval) {
        struct artifact artifact = { .tval = tval };
        build_freq_table(&artifact, table, &data);
        printf("artifact-ability-table normalized %d", tval);
        for (i = 0; i < ART_IDX_TOTAL; ++i) printf(" %d", table[i]);
        putchar('\n');
        for (step = 0; step < 2; ++step) report_selection("well", tval, step, table);
    }

    limits[ART_IDX_TOTAL - 1] = 0x10000000;
    report_selection("maximum", -1, 0, limits);
    limits[ART_IDX_TOTAL - 1] = 0x08000001;
    for (step = 0; step < 5; ++step) report_selection("rejection", -1, step, limits);
    limits[ART_IDX_TOTAL - 1] = 1;
    report_selection("unit", -1, 0, limits);
    limits[ART_IDX_TOTAL - 1] = 0;
    limits[2] = 2;
    /* With total zero, randint1 returns one and the scan finds this prefix. */
    if (report_selection("zero", -1, 0, limits) != 2) abort();

    for (i = 0; i < ART_IDX_TOTAL; ++i) {
        table[i] = i < N_ELEMENTS(signed_prefix) ? signed_prefix[i] : 3;
    }
    Rand_quick = true;
    Rand_value = 99;
    for (step = 0; step < 8; ++step) report_selection("quick", -1, step, table);
    for (step = 0; step < 3; ++step) {
        rand_fix(50 * step);
        if (report_selection("exact", -1, step, table) != fixed_choices[step]) abort();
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
    run_selection_cases();
    return 0;
}
