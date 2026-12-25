/* Query synthetic object records through the pinned C implementation. */
#include <stdio.h>

#include "angband.h"
#include "effects.h"
#include "init.h"
#include "obj-knowledge.h"
#include "object.h"
#include "player.h"

static void report(const char *name, bool known)
{
    printf("knowledge-case %s %d\n", name, known);
}

static void remembered_properties(void)
{
    struct object actual = { .to_h = 2 };
    struct object known = { 0 };
    struct artifact artifact = { 0 };
    struct effect effect = { 0 };
    bool brands[] = { false, true };
    bool known_brands[] = { false, false };
    bool slays[] = { false, true };
    bool known_slays[] = { false, false };
    struct curse_data curses[2] = { { 0 }, { .power = 5, .timeout = 1 } };
    struct curse_data known_curses[2] = { { 0 }, { .power = 4, .timeout = 8 } };

    actual.artifact = &artifact;
    actual.effect = &effect;
    report("no-record", object_runes_known(&actual));
    actual.known = &known;
    report("artifact-hidden", object_is_known_artifact(&actual));
    report("effect-hidden", object_effect_is_known(&actual));
    report("combat-hidden", object_runes_known(&actual));
    known.to_h = actual.to_h;
    actual.modifiers[0] = 4;
    report("modifier-hidden", object_runes_known(&actual));
    known.modifiers[0] = actual.modifiers[0];

    actual.el_info[ELEM_FIRE].res_level = -1;
    report("resistance-hidden", object_runes_known(&actual));
    known.el_info[ELEM_FIRE].res_level = 1;

    actual.brands = brands;
    report("brand-table-absent", object_runes_known(&actual));
    known.brands = known_brands;
    report("brand-hidden", object_runes_known(&actual));
    known_brands[1] = true;
    actual.slays = slays;
    known.slays = known_slays;
    report("slay-hidden", object_runes_known(&actual));
    known_slays[1] = true;

    of_on(actual.flags, OF_FREE_ACT);
    of_on(known.flags, OF_REGEN);
    report("flag-hidden", object_runes_known(&actual));
    of_on(known.flags, OF_FREE_ACT);
    report("extra-observed-flag", object_runes_known(&actual));

    actual.curses = curses;
    known.curses = known_curses;
    report("curse-power-hidden", object_runes_known(&actual));
    known_curses[1].power = 5;
    report("curse-timeout-differs", object_runes_known(&actual));
    report("runes-known-effect-hidden", object_fully_known(&actual));
    known.effect = actual.effect;
    known.artifact = actual.artifact;
    report("fully-known", object_fully_known(&actual));
    report("artifact-known", object_is_known_artifact(&actual));
}

static void learned_properties(void)
{
    struct object known = { 0 };
    struct object actual = { .to_h = 2, .known = &known };
    struct object learned = { 0 };
    struct player player = { .obj_k = &learned };

    report("flag-unobserved", object_flag_is_known(&player, &actual, OF_FREE_ACT));
    of_on(learned.flags, OF_FREE_ACT);
    report("flag-learned", object_flag_is_known(&player, &actual, OF_FREE_ACT));
    of_on(known.flags, OF_REGEN);
    report("flag-observed", object_flag_is_known(&player, &actual, OF_REGEN));

    report("element-unobserved", object_element_is_known(&player, &actual, ELEM_FIRE));
    learned.el_info[ELEM_FIRE].res_level = 1;
    report("element-learned", object_element_is_known(&player, &actual, ELEM_FIRE));
    learned.el_info[ELEM_FIRE].res_level = 0;
    known.el_info[ELEM_FIRE].res_level = -1;
    report("element-observed", object_element_is_known(&player, &actual, ELEM_FIRE));
    known.to_h = actual.to_h;
    known.el_info[ELEM_FIRE].res_level = 0;
    report("element-fully-known", object_element_is_known(&player, &actual, ELEM_FIRE));
    report("element-out-of-range", object_element_is_known(&player, &actual, ELEM_MAX));
    report("element-negative", object_element_is_known(&player, &actual, -1));
}

static void flavor_knowledge(void)
{
    struct object_kind kind = { 0 };
    struct object actual = { .kind = &kind };

    kf_on(kind.kind_flags, KF_EASY_KNOW);
    report("flavor-before-try", object_flavor_was_tried(&actual));
    report("easy-kind-unaware", easy_know(&actual));
    kind.tried = true;
    report("flavor-tried", object_flavor_was_tried(&actual));
    report("flavor-unaware", object_flavor_is_aware(&actual));
    kind.aware = true;
    report("flavor-aware", object_flavor_is_aware(&actual));
    report("easy-kind-aware", easy_know(&actual));
}

int main(void)
{
    static struct angband_constants limits = {
        .brand_max = 2,
        .slay_max = 2,
        .curse_max = 2,
    };
    z_info = &limits;
    remembered_properties();
    learned_properties();
    flavor_knowledge();
    return 0;
}
