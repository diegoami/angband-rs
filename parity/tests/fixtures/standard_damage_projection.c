#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "monster.h"
#include "obj-gear.h"
#include "obj-info.h"
#include "obj-slays.h"
#include "option.h"
#include "player.h"
#include "player-timed.h"

#define PROPERTY_COUNT 5
#define UNTOUCHED (-777)

static struct critical_level melee_end = { .mult = 3, .add = 4 };
static struct critical_level melee_first = {
    .cutoff = 70, .mult = 2, .add = 2, .next = &melee_end,
};
static struct critical_level ranged_end = { .mult = 3, .add = 3 };
static struct critical_level ranged_first = {
    .cutoff = 20, .mult = 2, .add = 1, .next = &ranged_end,
};
static struct critical_level rounding = { .mult = 1, .add = 1 };
static struct o_critical_level o_melee_end = { .added_dice = 4 };
static struct o_critical_level o_melee_first = {
    .chance = 3, .added_dice = 1, .next = &o_melee_end,
};
static struct o_critical_level o_ranged_end = { .added_dice = 6 };
static struct o_critical_level o_ranged_first = {
    .chance = 2, .added_dice = 1, .next = &o_ranged_end,
};

static const struct angband_constants defaults = {
    .brand_max = PROPERTY_COUNT, .slay_max = PROPERTY_COUNT, .day_length = 20,
    .m_crit_chance_weight_scl = 1, .m_crit_chance_toh_scl = 3,
    .m_crit_chance_level_scl = 4, .m_crit_chance_toh_skill_scl = 1,
    .m_crit_chance_offset = 11, .m_crit_chance_range = 1000,
    .m_crit_power_weight_scl = 1, .m_crit_power_random = 31,
    .m_crit_level_head = &melee_first,
    .r_crit_chance_weight_scl = 2, .r_crit_chance_toh_scl = 3,
    .r_crit_chance_level_scl = 4, .r_crit_chance_launched_toh_skill_scl = 2,
    .r_crit_chance_thrown_toh_skill_scl = 1, .r_crit_chance_offset = 9,
    .r_crit_chance_range = 1000, .r_crit_power_weight_scl = 1,
    .r_crit_power_random = 15, .r_crit_level_head = &ranged_first,
    .o_m_crit_power_toh_scl_num = 2, .o_m_crit_power_toh_scl_den = 3,
    .o_m_crit_chance_power_scl_num = 1, .o_m_crit_chance_power_scl_den = 2,
    .o_m_crit_chance_add_den = 23, .o_m_crit_level_head = &o_melee_first,
    .o_r_crit_power_launched_toh_scl_num = 3, .o_r_crit_power_launched_toh_scl_den = 5,
    .o_r_crit_power_thrown_toh_scl_num = 2, .o_r_crit_power_thrown_toh_scl_den = 7,
    .o_r_crit_chance_power_scl_num = 1, .o_r_crit_chance_power_scl_den = 1,
    .o_r_crit_chance_add_den = 43, .o_r_crit_level_head = &o_ranged_first,
};

static struct brand brand_data[PROPERTY_COUNT] = {
    { 0 },
    { .name = "pair", .multiplier = 2, .o_multiplier = 13 },
    { .name = "pair", .multiplier = 4, .o_multiplier = 17 },
    { .name = "other", .multiplier = 3, .o_multiplier = 15 },
    { .name = "timed", .multiplier = 5, .o_multiplier = 19 },
};

static struct slay slay_data[PROPERTY_COUNT] = {
    { 0 },
    { .race_flag = RF_ANIMAL, .multiplier = 2, .o_multiplier = 16 },
    { .race_flag = RF_ANIMAL, .multiplier = 4, .o_multiplier = 21 },
    { .race_flag = RF_EVIL, .multiplier = 3, .o_multiplier = 18 },
    { .race_flag = RF_UNDEAD, .multiplier = 5, .o_multiplier = 23 },
};

static bool run_case(const char *label, bool alternate)
{
    struct angband_constants constants = defaults;
    struct player_race race = { .r_skills = { [SKILL_TO_HIT_MELEE] = 8 } };
    struct player_class class = {
        .min_weight = 30, .att_multiply = 4, .max_attacks = 5,
        .c_skills = { [SKILL_TO_HIT_MELEE] = 23 },
    };
    struct player_shape shape = { 0 };
    struct object_kind bow_kind = { 0 };
    bool weak[PROPERTY_COUNT] = { [1] = true };
    bool stronger[PROPERTY_COUNT] = { [2] = true };
    bool other[PROPERTY_COUNT] = { [3] = true };
    bool empty[PROPERTY_COUNT] = { false };
    struct object old_known = { .to_d = 2 };
    struct object bow_known = { .to_d = 3, .brands = stronger, .slays = stronger };
    struct object ring_known = { .to_h = 1, .to_d = 1 };
    struct object armor_known = { .to_h = 1, .to_d = 1 };
    struct object old = { .tval = TV_SWORD, .weight = 150, .to_d = 9, .known = &old_known };
    struct object bow = {
        .kind = &bow_kind, .tval = TV_BOW, .weight = 25, .pval = 4,
        .to_d = 11, .known = &bow_known,
    };
    struct object ring = { .tval = TV_RING, .to_h = 2, .to_d = 4, .known = &ring_known };
    struct object armor = { .tval = TV_SOFT_ARMOR, .to_h = 3, .to_d = 2, .known = &armor_known };
    struct equip_slot slots[] = {
        { .type = EQUIP_WEAPON, .name = "weapon", .obj = &old },
        { .type = EQUIP_BOW, .name = "shooting", .obj = &bow },
        { .type = EQUIP_RING, .name = "ring", .obj = &ring },
        { .type = EQUIP_BODY_ARMOR, .name = "armor", .obj = &armor },
    };
    struct object learned = { 0 };
    struct player_upkeep upkeep = { 0 };
    int16_t timed[TMD_MAX] = { 0 };
    struct player p = {
        .race = &race, .class = &class, .shape = &shape, .lev = 18, .depth = 1,
        .stat_cur = { 18, 13, 16, 17, 10 }, .stat_max = { 18, 13, 16, 17, 10 },
        .msp = 17, .csp = 13, .csp_frac = 44,
        .state = {
            .to_h = 13, .to_d = 80, .num_blows = 900, .num_shots = 17,
            .ammo_tval = TV_ARROW, .ammo_mult = 3,
            .skills = {
                [SKILL_TO_HIT_MELEE] = 38, [SKILL_TO_HIT_BOW] = 27,
                [SKILL_TO_HIT_THROW] = 23,
            },
        },
        .body = { .count = N_ELEMENTS(slots), .slots = slots },
        .obj_k = &learned, .upkeep = &upkeep, .timed = timed,
    };
    bool ammo_type = streq(label, "launched") || streq(label, "thrown") ||
        !strncmp(label, "round-", 6) || streq(label, "deadliness-floor") ||
        streq(label, "deadliness-cap") || streq(label, "no-critical-levels");
    bool throw = ammo_type && !streq(label, "launched");
    struct object known = {
        .tval = ammo_type ? TV_ARROW : TV_SWORD, .dd = 3, .ds = 6,
        .to_h = 2, .to_d = 4, .brands = weak, .slays = weak,
    };
    struct object real = {
        .tval = known.tval, .weight = ammo_type ? 25 : 40, .to_h = 9,
        .to_d = 15, .known = &known,
    };
    int normal = UNTOUCHED, brand_damage[PROPERTY_COUNT], slay_damage[PROPERTY_COUNT];
    bool off_weapon = true, has;

    p.opts.opt[OPT_birth_percent_damage] = alternate;
    z_info = &constants;
    player = &p;
    brands = brand_data;
    slays = slay_data;
    kf_on(bow_kind.kind_flags, KF_SHOOTS_ARROWS);
    learned.modifiers[OBJ_MOD_BLOWS] = 1;
    if (!ammo_type) {
        real.modifiers[OBJ_MOD_BLOWS] = 1;
    }
    if (streq(label, "melee") || streq(label, "melee-listed")) {
        ring_known.brands = ring_known.slays = stronger;
        armor_known.brands = armor_known.slays = other;
        timed[TMD_ATT_FIRE] = 1;
    }
    if (streq(label, "presence-only") || streq(label, "temporary-only")) {
        known.brands = known.slays = NULL;
        if (streq(label, "presence-only")) {
            ring_known.brands = empty;
        } else {
            timed[TMD_ATT_FIRE] = 1;
        }
    }
    if (!strncmp(label, "round-", 6)) {
        real.weight = 5;
        known.dd = 1;
        known.ds = 4;
        known.to_d = 0;
        int offset = streq(label, "round-below") ? 49 :
            streq(label, "round-half") ? 50 : 51;
        if (alternate) {
            p.stat_cur[STAT_STR] = p.stat_max[STAT_STR] = 10;
            armor_known.to_d = ring_known.to_d = 0;
            brand_data[1].o_multiplier = slay_data[1].o_multiplier = 10;
            constants.o_r_crit_chance_add_den = 0;
            constants.o_r_max_added = (struct my_rational){
                .n = offset + 50, .d = 10000
            };
        } else {
            constants.r_crit_chance_weight_scl = 0;
            constants.r_crit_chance_toh_scl = 0;
            constants.r_crit_chance_level_scl = 0;
            constants.r_crit_chance_thrown_toh_skill_scl = 0;
            constants.r_crit_chance_offset = offset;
            constants.r_crit_power_random = 1;
            constants.r_crit_level_head = &rounding;
        }
    }
    if (streq(label, "unknown-dice")) known.dd = 0;
    if (streq(label, "unknown-sides")) known.ds = 0;
    if (streq(label, "deadliness-floor")) known.to_d = -200;
    if (streq(label, "deadliness-cap")) known.to_d = 200;
    if (streq(label, "no-critical-levels")) constants.o_r_crit_level_head = NULL;
    if (streq(label, "melee-listed")) {
        p.gear = &old;
        old.next = &real;
        real.prev = &old;
    }
    for (size_t i = 0; i < PROPERTY_COUNT; ++i) {
        brand_damage[i] = slay_damage[i] = UNTOUCHED;
    }

    if (alternate) {
        has = o_obj_known_damage(&real, &normal, brand_damage, slay_damage, &off_weapon, throw);
    } else {
        has = obj_known_damage(&real, &normal, brand_damage, slay_damage, &off_weapon, throw);
    }
    brand_data[1].o_multiplier = 13;
    slay_data[1].o_multiplier = 16;
    printf("damage-case %s%s %d %d %d", alternate ? "o-" : "", label, has, off_weapon, normal);
    for (size_t i = 0; i < PROPERTY_COUNT; ++i) printf(" %d", brand_damage[i]);
    for (size_t i = 0; i < PROPERTY_COUNT; ++i) printf(" %d", slay_damage[i]);
    printf(" %d %d %d\n", p.msp, p.csp, p.csp_frac);

    player = NULL;
    z_info = NULL;
    return slots[0].obj == &old && p.state.to_h == 13 && p.state.to_d == 80 &&
        p.state.num_blows == 900 && p.state.num_shots == 17;
}

int main(void)
{
    const char *cases[] = {
        "melee", "melee-listed", "presence-only", "temporary-only", "launched",
        "thrown", "round-below", "round-half", "round-above", "unknown-dice",
    };
    const char *additional_alternate_cases[] = {
        "unknown-sides", "deadliness-floor", "deadliness-cap", "no-critical-levels",
    };
    timed_effects[TMD_ATT_FIRE].temp_brand = 4;
    timed_effects[TMD_ATT_FIRE].temp_slay = 4;
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
        if (!run_case(cases[i], false) || !run_case(cases[i], true)) return 1;
    }
    for (size_t i = 0; i < N_ELEMENTS(additional_alternate_cases); ++i) {
        if (!run_case(additional_alternate_cases[i], true)) return 1;
    }
    return 0;
}
