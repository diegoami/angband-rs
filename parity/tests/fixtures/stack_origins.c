/* Exercise stack provenance on synthetic source records. */
#include <stdio.h>

#include "angband.h"
#include "monster.h"
#include "obj-pile.h"
#include "object.h"

struct origin {
    int type;
    int depth;
    int race;
};

static struct monster_race fixture_races[5];

static struct object make_object(struct origin origin)
{
    struct object result = {
        .origin = origin.type,
        .origin_depth = origin.depth,
        .origin_race = origin.race ? &fixture_races[origin.race] : NULL
    };
    return result;
}

int main(void)
{
    const struct origin floor = { ORIGIN_FLOOR, 2, 0 };
    const struct origin common = { ORIGIN_DROP, 7, 1 };
    const struct origin unique = { ORIGIN_DROP_SPECIAL, 16, 3 };
    const struct {
        const char *name;
        struct origin first;
        struct origin second;
    } cases[] = {
        { "same-floor", floor, floor },
        { "different-floor-depth", floor, { ORIGIN_FLOOR, 6, 0 } },
        { "chest-and-floor", floor, { ORIGIN_CHEST, 2, 0 } },
        { "same-common-source", common, common },
        { "same-race-different-depth", common, { ORIGIN_DROP, 8, 1 } },
        { "two-common-sources", common, { ORIGIN_DROP, 9, 2 } },
        { "common-and-floor", common, floor },
        { "unique-over-common", common, unique },
        { "unique-over-floor", floor, unique },
        { "keep-unique-destination", unique, common },
        { "two-unique-sources", unique, { ORIGIN_DROP, 12, 4 } },
        { "same-unique-different-drop", unique, { ORIGIN_DROP, 16, 3 } },
        { "unique-over-mixed", { ORIGIN_MIXED, 7, 1 }, unique },
    };
    for (size_t i = 1; i < N_ELEMENTS(fixture_races); ++i) fixture_races[i].ridx = i;
    rf_on(fixture_races[3].flags, RF_UNIQUE);
    rf_on(fixture_races[4].flags, RF_UNIQUE);
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
        struct object first = make_object(cases[i].first);
        struct object second = make_object(cases[i].second);
        object_origin_combine(&first, &second);
        printf("stack-origin %s %d %d %u\n", cases[i].name,
            first.origin, first.origin_depth, first.origin_race ? first.origin_race->ridx : 0U);
    }
    return 0;
}
