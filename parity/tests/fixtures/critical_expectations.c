#include "obj-info.c"

static struct critical_level m_levels[] = {
    { .next = &m_levels[1], .cutoff = 10, .mult = 2, .add = 3 },
    { .next = &m_levels[2], .cutoff = 15, .mult = 4, .add = 8 },
    { .mult = 5, .add = 11 },
};

static struct critical_level r_levels[] = {
    { .next = &r_levels[1], .cutoff = 7, .mult = 2, .add = -2 },
    { .next = &r_levels[2], .cutoff = 12, .mult = 3, .add = 5 },
    { .mult = 6, .add = 17 },
};

static struct o_critical_level o_m_levels[] = {
    { .next = &o_m_levels[1], .chance = 3, .added_dice = 1 },
    { .next = &o_m_levels[2], .chance = 5, .added_dice = 2 },
    { .added_dice = 4 },
};

static struct o_critical_level o_r_levels[] = {
    { .next = &o_r_levels[1], .chance = 2, .added_dice = 1 },
    { .next = &o_r_levels[2], .chance = 4, .added_dice = 4 },
    { .added_dice = 6 },
};

static struct angband_constants constants = {
    .m_crit_chance_weight_scl = 2,
    .m_crit_chance_toh_scl = 3,
    .m_crit_chance_level_scl = 5,
    .m_crit_chance_toh_skill_scl = 7,
    .m_crit_chance_offset = -10,
    .m_crit_chance_range = 350,
    .m_crit_power_weight_scl = 1,
    .m_crit_power_random = 8,
    .m_crit_level_head = m_levels,
    .r_crit_chance_weight_scl = 1,
    .r_crit_chance_toh_scl = 2,
    .r_crit_chance_level_scl = 3,
    .r_crit_chance_launched_toh_skill_scl = 4,
    .r_crit_chance_thrown_toh_skill_scl = 7,
    .r_crit_chance_offset = -30,
    .r_crit_chance_range = 510,
    .r_crit_power_weight_scl = 2,
    .r_crit_power_random = 5,
    .r_crit_level_head = r_levels,
    .o_m_crit_power_toh_scl_num = 2,
    .o_m_crit_power_toh_scl_den = 3,
    .o_m_crit_chance_power_scl_num = 3,
    .o_m_crit_chance_power_scl_den = 2,
    .o_m_crit_chance_add_den = 23,
    .o_m_crit_level_head = o_m_levels,
    .o_r_crit_power_launched_toh_scl_num = 3,
    .o_r_crit_power_launched_toh_scl_den = 5,
    .o_r_crit_power_thrown_toh_scl_num = 2,
    .o_r_crit_power_thrown_toh_scl_den = 7,
    .o_r_crit_chance_power_scl_num = 2,
    .o_r_crit_chance_power_scl_den = 1,
    .o_r_crit_chance_add_den = 43,
    .o_r_crit_level_head = o_r_levels,
};

static void print_sum(const char *label, const struct o_critical_level *levels)
{
    struct my_rational result = sum_o_criticals(levels);
    printf("critical-case %s %u %u\n", label, result.n, result.d);
}

static void print_standard(const char *label, struct player *p,
    const struct player_state *state, int weight, int plus, bool melee,
    bool launched)
{
    int mult, add, div, mult_round, add_round, scl_round;
    if (melee) {
        calculate_melee_crits(p, state, weight, plus, &mult, &add, &div,
            &mult_round, &add_round, &scl_round);
    } else {
        calculate_missile_crits(p, state, weight, plus, launched, &mult, &add,
            &div, &mult_round, &add_round, &scl_round);
    }
    printf("critical-case %s %d %d %d %d %d %d\n", label, mult, add, div,
        mult_round, add_round, scl_round);
}

static void print_alternate(const char *label, struct player *p,
    struct player_state *state, const struct object *obj,
    const struct object *launcher, bool melee)
{
    unsigned int dice;
    struct my_rational fraction;
    if (melee) {
        o_calculate_melee_crits(p, state, obj, &dice, &fraction);
    } else {
        o_calculate_missile_crits(p, state, obj, launcher, &dice, &fraction);
    }
    printf("critical-case %s %u %u %u\n", label, dice, fraction.n, fraction.d);
}

int main(void)
{
    struct player p = {
        .lev = 6,
        .state = {
            .to_h = 2,
            .skills = {
                [SKILL_TO_HIT_MELEE] = 9,
                [SKILL_TO_HIT_BOW] = 11,
                [SKILL_TO_HIT_THROW] = 5,
            },
        },
    };
    struct player_state override = {
        .to_h = -1,
        .skills = {
            [SKILL_TO_HIT_MELEE] = 3,
            [SKILL_TO_HIT_BOW] = 1,
            [SKILL_TO_HIT_THROW] = 8,
        },
        .bless_wield = true,
    };
    struct o_critical_level tail = { .added_dice = 9 };
    struct o_critical_level certain = { .next = &tail, .chance = 1, .added_dice = 7 };
    const struct {
        const char *label;
        int weight;
        int plus;
        bool melee;
        bool launched;
        bool use_override;
    } standard[] = {
        { "melee-zero", 3, -50, true, false, false },
        { "melee-below", 0, 0, true, false, false },
        { "melee-crossings", 8, 4, true, false, false },
        { "melee-cutoff", 9, 4, true, false, false },
        { "melee-cap", 20, 90, true, false, false },
        { "melee-override", 8, 4, true, false, true },
        { "missile-zero", 3, -200, false, false, false },
        { "missile-negative-add", 0, 0, false, true, false },
        { "missile-launched", 4, 3, false, true, false },
        { "missile-thrown", 4, 3, false, false, false },
        { "missile-cutoff", 3, 3, false, true, false },
        { "missile-cap", 6, 400, false, true, false },
        { "missile-override", 4, 3, false, false, true },
    };
    const struct {
        const char *label;
        int16_t hit;
        int16_t launcher_hit;
        bool melee;
        bool launched;
        bool throwing;
        bool use_override;
        bool cached;
    } alternate[] = {
        { "o-melee-zero", -5, 0, true, false, false, false, false },
        { "o-melee-partial", 3, 0, true, false, false, false, false },
        { "o-melee-override", 3, 0, true, false, false, true, false },
        { "o-melee-cap", 30, 0, true, false, false, false, false },
        { "o-melee-cached", 3, 0, true, false, false, false, true },
        { "o-missile-zero", -40, 0, false, false, true, false, false },
        { "o-missile-launched", 5, 4, false, true, false, false, false },
        { "o-missile-thrown", 5, 0, false, false, true, false, false },
        { "o-missile-unflagged", 5, 0, false, false, false, false, false },
        { "o-missile-override", 5, 0, false, false, true, true, false },
        { "o-missile-cap", 5, 60, false, true, false, false, false },
        { "o-missile-cached", 5, 60, false, true, false, false, true },
    };
    struct object obj = { .to_h = 6 };

    z_info = &constants;
    print_sum("sum-none", NULL);
    print_sum("sum-melee", o_m_levels);
    print_sum("sum-missile", o_r_levels);
    print_sum("sum-certain", &certain);
    for (size_t i = 0; i < N_ELEMENTS(standard); ++i) {
        print_standard(standard[i].label, &p,
            standard[i].use_override ? &override : NULL, standard[i].weight,
            standard[i].plus, standard[i].melee, standard[i].launched);
    }
    constants.m_crit_level_head = NULL;
    constants.r_crit_level_head = NULL;
    print_standard("melee-no-levels", &p, NULL, 8, 4, true, false);
    print_standard("missile-no-levels", &p, NULL, 4, 3, false, true);

    for (size_t i = 0; i < N_ELEMENTS(alternate); ++i) {
        struct object missile = { .to_h = alternate[i].hit };
        struct object launcher = { .to_h = alternate[i].launcher_hit };
        if (alternate[i].throwing) {
            of_on(missile.flags, OF_THROWING);
        }
        constants.o_m_max_added = alternate[i].cached ?
            my_rational_construct(5, 7) : (struct my_rational){ 0 };
        constants.o_r_max_added = alternate[i].cached ?
            my_rational_construct(9, 7) : (struct my_rational){ 0 };
        print_alternate(alternate[i].label, &p,
            alternate[i].use_override ? &override : NULL, &missile,
            alternate[i].launched ? &launcher : NULL, alternate[i].melee);
    }
    constants.o_m_crit_level_head = NULL;
    constants.o_r_crit_level_head = NULL;
    print_alternate("o-melee-no-levels", &p, NULL, &obj, NULL, true);
    print_alternate("o-missile-no-levels", &p, NULL, &obj, NULL, false);
    return p.state.to_h != 2 || p.state.bless_wield ||
        p.state.skills[SKILL_TO_HIT_MELEE] != 9 ||
        p.state.skills[SKILL_TO_HIT_BOW] != 11 ||
        p.state.skills[SKILL_TO_HIT_THROW] != 5;
}
