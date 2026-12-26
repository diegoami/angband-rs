/* Apply synthetic ego templates through the pinned C routine. */
#include <inttypes.h>
#include <stdio.h>

#include "angband.h"
#include "init.h"
#include "obj-curse.h"
#include "obj-make.h"
#include "obj-slays.h"

#define SEED 7693
#define LEVEL 27

static random_value roll(int base)
{
    return (random_value){ .base = base, .dice = 1, .sides = 4, .m_bonus = 5 };
}

static void report(const char *name, const struct object *obj)
{
    const int fields[] = {
        obj->to_h, obj->to_d, obj->to_a, obj->activation->index, obj->time.base,
        obj->brands[1], obj->brands[2], obj->slays[1], obj->slays[2],
        obj->curses[1].power, obj->curses[1].timeout,
    };
    printf("ego-case %s", name);
    for (size_t i = 0; i < N_ELEMENTS(fields); ++i) printf(" %d", fields[i]);
    for (size_t i = 0; i < OF_SIZE; ++i) printf(" %d", obj->flags[i]);
    for (size_t i = 0; i < OBJ_MOD_MAX; ++i) printf(" %d", obj->modifiers[i]);
    for (size_t i = 0; i < ELEM_MAX; ++i) {
        printf(" %d %d", obj->el_info[i].res_level, obj->el_info[i].flags);
    }
    printf(" %" PRIu32 "\n", Rand_value);
}

int main(void)
{
    struct obj_property properties[] = {
        { .type = OBJ_PROPERTY_FLAG },
        { .type = OBJ_PROPERTY_FLAG, .index = OF_SUST_INT, .subtype = OFT_SUST },
        { .type = OBJ_PROPERTY_FLAG, .index = OF_SUST_WIS, .subtype = OFT_SUST },
        { .type = OBJ_PROPERTY_FLAG, .index = OF_SUST_STR, .subtype = OFT_SUST },
        { .type = OBJ_PROPERTY_FLAG, .index = OF_REGEN, .subtype = OFT_MISC },
        { .type = OBJ_PROPERTY_FLAG, .index = OF_FREE_ACT, .subtype = OFT_PROT },
        { .type = OBJ_PROPERTY_FLAG, .index = OF_FEATHER, .subtype = OFT_MISC },
    };
    struct brand brand_templates[] = {
        { 0 }, { .name = "test brand", .multiplier = 2 },
        { .name = "test brand", .multiplier = 4 },
    };
    struct slay slay_templates[] = {
        { 0 }, { .race_flag = 1, .multiplier = 2 }, { .race_flag = 1, .multiplier = 4 },
    };
    struct object curse_template = { .time = roll(80) };
    struct curse curse_templates[] = { { 0 }, { .obj = &curse_template } };
    struct angband_constants constants = {
        .property_max = N_ELEMENTS(properties), .brand_max = N_ELEMENTS(brand_templates),
        .slay_max = N_ELEMENTS(slay_templates), .curse_max = N_ELEMENTS(curse_templates),
    };
    struct activation existing_activation = { .index = 1 };
    struct activation new_activation = { .index = 2 };
    bool ego_selected[] = { false, false, true };
    int ego_curses[] = { 0, 3 };
    struct ego_item ego = {
        .eidx = 1, .to_h = roll(1), .to_d = roll(11), .to_a = roll(21),
        .brands = ego_selected, .slays = ego_selected, .curses = ego_curses,
        .activation = &new_activation, .time = roll(60),
    };

    const struct { const char *name; int flags[3]; uint32_t seed; bool full_resists; } cases[] = {
        { "overlay", { 0 }, SEED, false },
        { "sustain-priority", { KF_RAND_SUSTAIN, KF_RAND_POWER, KF_RAND_RES_POWER }, SEED, false },
        { "power", { KF_RAND_POWER }, SEED, false },
        { "base", { KF_RAND_BASE_RES, KF_RAND_HI_RES }, SEED, false },
        { "high", { KF_RAND_HI_RES }, SEED, false },
        { "pick-power", { KF_RAND_RES_POWER }, 1, false },
        { "pick-base", { KF_RAND_RES_POWER }, SEED, false },
        { "base-full", { KF_RAND_BASE_RES }, SEED, true },
        { "high-full", { KF_RAND_HI_RES }, SEED, true },
    };

    z_info = &constants;
    obj_properties = properties;
    brands = brand_templates;
    slays = slay_templates;
    curses = curse_templates;
    Rand_quick = true;

    ego.modifiers[0] = roll(-1);
    ego.modifiers[1] = roll(31);
    ego.el_info[ELEM_DARK].res_level = 2;
    ego.el_info[ELEM_DARK].flags = EL_INFO_IGNORE;
    of_on(ego.flags, OF_SEE_INVIS);
    of_on(ego.flags, OF_SLOW_DIGEST);
    of_on(ego.flags_off, OF_SLOW_DIGEST);

    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
        bool obj_brands[] = { false, true, false };
        bool obj_slays[] = { false, true, false };
        struct object obj = {
            .ego = &ego, .activation = &existing_activation, .time = roll(50),
            .to_h = 2, .to_d = 3, .to_a = 4, .brands = obj_brands, .slays = obj_slays,
        };

        if (i > 0) ego.activation = NULL;
        kf_wipe(ego.kind_flags);
        for (size_t j = 0; j < N_ELEMENTS(cases[i].flags); ++j) {
            if (cases[i].flags[j]) kf_on(ego.kind_flags, cases[i].flags[j]);
        }
        obj.modifiers[0] = 2;
        obj.modifiers[1] = 3;
        if (cases[i].full_resists) {
            for (int j = ELEM_BASE_MIN; j < ELEM_HIGH_MAX; ++j) obj.el_info[j].res_level = 1;
        }
        obj.el_info[ELEM_ACID].res_level = -1;
        obj.el_info[ELEM_ACID].flags = EL_INFO_HATES;
        obj.el_info[ELEM_FIRE].res_level = 3;
        of_on(obj.flags, OF_SUST_STR);
        of_on(obj.flags, OF_FREE_ACT);
        of_on(obj.flags, OF_SLOW_DIGEST);
        Rand_value = cases[i].seed;
        ego_apply_magic(&obj, LEVEL);
        report(cases[i].name, &obj);
        mem_free(obj.curses);
    }
    return 0;
}
