/* Compare basic observations with the pinned C queries on synthetic objects. */
#include <stdio.h>

#include "angband.h"
#include "effects.h"
#include "obj-knowledge.h"
#include "obj-tval.h"
#include "object.h"
#include "player.h"

static void report_standard(const char *name, const struct object *actual)
{
    printf("observation-case %s %d\n", name, object_has_standard_to_h(actual));
}

static void standard_to_hit(void)
{
    struct object_kind kind = { .to_h = { .base = 3 } };
    struct object actual = { .to_h = 3 };

    report_standard("kindless", &actual);
    actual.kind = &kind;
    actual.tval = TV_POTION;
    report_standard("other-kind-bonus", &actual);
    actual.to_h = 0;
    report_standard("other-kind-zero", &actual);
    actual.tval = TV_SOFT_ARMOR;
    report_standard("fixed-armor-zero", &actual);
    actual.to_h = 3;
    report_standard("fixed-armor-bonus", &actual);
    kind.to_h.dice = 1;
    kind.to_h.sides = 2;
    report_standard("variable-armor-bonus", &actual);
    actual.to_h = 0;
    report_standard("variable-armor-zero", &actual);
}

static void base_knowledge(void)
{
    struct object_kind kind = { .dd = 2, .ds = 4, .ac = 8, .to_h = { .base = -2 } };
    struct object learned = { .dd = 1, .ds = 2, .ac = 1 };
    struct object known = { .dd = 9 };
    struct object actual = {
        .kind = &kind, .known = &known, .tval = TV_SOFT_ARMOR, .sval = 6,
        .number = 2, .weight = 13, .to_h = -2
    };
    struct player player = { .obj_k = &learned };
    struct effect effect = { 0 };
    struct flavor flavor = { 0 };
    const struct {
        const char *name;
        int tval;
        bool aware;
        bool flavored;
        bool kind_effect;
    } cases[] = {
        { "visible-nonwearable", TV_POTION, false, false, false },
        { "unaware-flavor", TV_POTION, false, true, false },
        { "aware-flavor", TV_POTION, true, true, false },
        { "aware-wearable-effect", TV_SOFT_ARMOR, true, false, true },
        { "launcher-multiplier", TV_BOW, false, false, false }
    };

    object_set_base_known(&player, &actual);
    printf("observation-case base-armor %d %d %d %d %d %d %d %d\n",
           known.kind == actual.kind && known.tval == actual.tval,
           known.sval, known.number, known.weight, known.dd, known.ds, known.ac, known.to_h);

    actual.effect = &effect;
    actual.pval = 5;
    actual.to_h = 0;
    for (size_t i = 0; i < sizeof(cases) / sizeof(*cases); ++i) {
        kind = (struct object_kind) {
            .aware = cases[i].aware,
            .flavor = cases[i].flavored ? &flavor : NULL,
            .effect = cases[i].kind_effect ? &effect : NULL
        };
        known = (struct object) { .pval = 13 };
        actual.tval = cases[i].tval;
        object_set_base_known(&player, &actual);
        printf("observation-case %s %d %d\n", cases[i].name,
               known.pval, known.effect == actual.effect);
    }
}

int main(void)
{
    standard_to_hit();
    base_knowledge();
    return 0;
}
