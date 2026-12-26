/* Exercise template materialization on synthetic records in the pinned C. */
#include <inttypes.h>
#include <stdio.h>

#include "angband.h"
#include "init.h"
#include "obj-curse.h"
#include "obj-make.h"
#include "obj-slays.h"

#define SEED 7693

static random_value roll(int base)
{
    return (random_value){ .base = base, .dice = 1, .sides = 4 };
}

static void report(const char *name, const struct object *obj)
{
    const int fields[] = {
        obj->kind->kidx, obj->artifact ? obj->artifact->aidx : 0,
        obj->activation ? obj->activation->index : 0, obj->effect->index,
        obj->number, obj->weight, obj->pval, obj->timeout,
        obj->modifiers[0], obj->modifiers[1], obj->to_h, obj->to_d, obj->to_a,
        obj->time.base, obj->el_info[0].res_level, obj->el_info[0].flags,
        obj->el_info[1].res_level, of_has(obj->flags, OF_BURNS_OUT),
        of_has(obj->flags, OF_TAKES_FUEL), of_has(obj->flags, OF_FREE_ACT),
        of_has(obj->flags, OF_REGEN), obj->brands[1], obj->brands[2],
        obj->slays[1], obj->slays[2], obj->curses[1].power, obj->curses[1].timeout,
    };
    printf("template-case %s [", name);
    for (size_t i = 0; i < N_ELEMENTS(fields); ++i) {
        printf("%s%d", i ? ", " : "", fields[i]);
    }
    printf("] %" PRIu32 "\n", Rand_value);
}

static void release(struct object *obj)
{
    mem_free(obj->brands);
    mem_free(obj->slays);
    mem_free(obj->curses);
}

int main(void)
{
    struct angband_constants constants = {
        .fuel_torch = 30, .default_lamp = 70, .k_max = 2,
        .brand_max = 3, .slay_max = 3, .curse_max = 2,
    };
    struct object_base base = { 0 };
    struct activation kind_activation = { .index = 1 };
    struct activation artifact_activation = { .index = 2 };
    struct effect effect = { .index = 7 };
    bool kind_modifiers[3] = { false, true, false };
    bool artifact_modifiers[3] = { false, false, true };
    int kind_curses[2] = { 0, 7 };
    int artifact_curses[2] = { 0, 9 };
    struct brand brand_templates[3] = {
        { 0 }, { .name = "test brand", .multiplier = 2 },
        { .name = "test brand", .multiplier = 4 },
    };
    struct slay slay_templates[3] = {
        { 0 }, { .race_flag = 1, .multiplier = 2 },
        { .race_flag = 1, .multiplier = 4 },
    };
    struct object curse_template = { .time = roll(80) };
    struct curse curse_templates[2] = { { 0 }, { .obj = &curse_template } };
    struct object_kind kinds[2] = {
        { 0 },
        {
            .kidx = 1, .tval = TV_LIGHT, .sval = 2, .base = &base,
            .ac = 1, .dd = 2, .ds = 3, .weight = 5, .effect = &effect,
            .time = roll(120), .activation = &kind_activation, .charge = roll(20),
            .pval = roll(30), .to_h = roll(40), .to_d = roll(50), .to_a = roll(60),
            .brands = kind_modifiers, .slays = kind_modifiers, .curses = kind_curses,
        },
    };
    struct artifact artifact = {
        .aidx = 2, .tval = TV_LIGHT, .sval = 2,
        .activation = &artifact_activation, .time = roll(160), .weight = 11,
        .to_h = -2, .to_d = 3, .to_a = 4, .brands = artifact_modifiers,
        .slays = artifact_modifiers, .curses = artifact_curses,
    };
    struct object obj = { 0 };
    const struct { const char *name; int tval; bool burnout; aspect as; } cases[] = {
        { "burning", TV_LIGHT, true, MAXIMISE },
        { "refillable", TV_LIGHT, false, MAXIMISE },
        { "charges", TV_WAND, false, MAXIMISE },
        { "multiplier", TV_BOW, false, MAXIMISE },
        { "randomised", TV_WAND, true, RANDOMISE },
    };

    z_info = &constants;
    k_info = kinds;
    brands = brand_templates;
    slays = slay_templates;
    curses = curse_templates;
    Rand_quick = true;

    of_on(base.flags, OF_FREE_ACT);
    base.el_info[0] = (struct element_info){ .res_level = 3, .flags = 1 };
    of_on(kinds[1].flags, OF_BURNS_OUT);
    of_on(kinds[1].flags, OF_TAKES_FUEL);
    kinds[1].modifiers[0] = roll(10);
    kinds[1].modifiers[1] = roll(0);
    kinds[1].el_info[0] = (struct element_info){ .res_level = -1, .flags = 2 };

    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
        struct object_kind kind = kinds[1];
        kind.tval = cases[i].tval;
        if (!cases[i].burnout) of_off(kind.flags, OF_BURNS_OUT);
        Rand_value = SEED;
        object_prep(&obj, &kind, 0, cases[i].as);
        report(cases[i].name, &obj);
        release(&obj);
    }

    artifact.modifiers[1] = 8;
    artifact.el_info[0].flags = 4;
    artifact.el_info[1].res_level = 2;
    of_on(artifact.flags, OF_REGEN);
    of_on(artifact.flags, OF_TAKES_FUEL);
    Rand_value = SEED;
    if (!make_fake_artifact(&obj, &artifact)) return 1;
    report("artifact", &obj);
    artifact.activation = NULL;
    copy_artifact_data(&obj, &artifact);
    report("kind-activation", &obj);

    if (make_fake_artifact(&obj, &(struct artifact){0})) return 1;
    artifact.sval = 99;
    if (make_fake_artifact(&obj, &artifact)) return 1;
    report("failed-lookups", &obj);
    release(&obj);
    return 0;
}
