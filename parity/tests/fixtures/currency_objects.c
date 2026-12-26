/* Select and materialize synthetic currency records with the pinned C routines. */
#include <inttypes.h>
#include <stdio.h>

#include "angband.h"
#include "init.h"
#include "obj-make.h"
#include "obj-pile.h"

extern struct init_module obj_make_module;

static random_value roll(int base)
{
    return (random_value){ .base = base, .dice = 1, .sides = 6, .m_bonus = 3 };
}

static struct object_kind currency_kind(unsigned kidx, int sval, char *name,
                                       struct object_base *base)
{
    struct object_kind kind = {
        .name = name, .kidx = kidx, .tval = TV_GOLD, .sval = sval, .base = base,
        .to_h = roll(sval), .weight = sval,
    };
    kind.modifiers[0] = roll(sval + 10);
    return kind;
}

int main(void)
{
    struct object_base base = { 0 };
    struct object_kind kinds[] = {
        { 0 },
        currency_kind(1, 7, "Alpha token", &base),
        { .name = "Delta token", .kidx = 2, .tval = TV_POTION },
        currency_kind(3, 2, "Beta token", &base),
        currency_kind(4, 9, "Gamma token", &base),
    };
    struct angband_constants constants = {
        .max_depth = 100, .max_obj_depth = 100, .k_max = N_ELEMENTS(kinds),
    };
    struct player character = { 0 };

    const struct { const char *label; const char *name; int value; } kind_cases[] = {
        { "zero", "", 0 },
        { "below-first-boundary", "", 112 },
        { "first-boundary", "", 113 },
        { "below-second-boundary", "", 221 },
        { "second-boundary", "", 222 },
        { "max-drop", "", 330 },
        { "above-max-drop", "", 660 },
        { "named", "Gamma token", 0 },
        { "named-low-rank", "Alpha token", 660 },
        { "case-mismatch", "gamma token", 0 },
        { "noncurrency-name", "Delta token", 113 },
    };
    const struct {
        const char *label;
        uint32_t seed;
        int lev;
        const char *name;
        bool no_selling;
        int depth;
    } gold_cases[] = {
        { "ordinary", 7693, 40, "", false, 40 },
        { "named", 7693, 40, "Gamma token", false, 40 },
        { "no-selling-town", 7693, 40, "", true, 0 },
        { "no-selling-dungeon", 7693, 40, "", true, 1 },
        { "rare-increase", 66, 100, "", false, 100 },
        { "repeated-increase", 3053, 100, "", false, 100 },
        { "capped", 3053, 100, "", true, 100 },
    };

    z_info = &constants;
    k_info = kinds;
    player = &character;
    Rand_quick = true;
    obj_make_module.init();

    for (size_t i = 0; i < N_ELEMENTS(kind_cases); ++i) {
        struct object_kind *kind = money_kind(kind_cases[i].name, kind_cases[i].value);
        printf("currency-case kind-%s %" PRIu32 " %d\n", kind_cases[i].label, kind->kidx, kind->sval);
    }
    for (size_t i = 0; i < N_ELEMENTS(gold_cases); ++i) {
        Rand_value = gold_cases[i].seed;
        OPT(player, birth_no_selling) = gold_cases[i].no_selling;
        player->depth = gold_cases[i].depth;
        struct object *object = make_gold(gold_cases[i].lev, gold_cases[i].name);
        printf("currency-case gold-%s %" PRIu32 " %d %d %d %d %d %d %" PRIu32 "\n",
               gold_cases[i].label, object->kind->kidx, object->sval, object->pval,
               object->number, object->weight, object->modifiers[0], object->to_h, Rand_value);
        object_free(object);
    }

    obj_make_module.cleanup();
    return 0;
}
