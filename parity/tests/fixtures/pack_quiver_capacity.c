/* Compare pack capacity and inscription queries using synthetic objects. */
#include <stdio.h>

#include "angband.h"
#include "init.h"
#include "obj-gear.h"
#include "obj-tval.h"
#include "z-quark.h"

static void capacity_case(const char *label, const struct player *p)
{
    printf("pack-quiver %s %d %d %d\n", label,
           pack_slots_used(p), pack_is_full(), pack_is_overfull());
}

static void capacity_cases(void)
{
    static struct angband_constants constants = {
        .pack_size = 6, .quiver_size = 4, .quiver_slot_size = 20, .thrown_quiver_mult = 4
    };
    struct object objects[] = {
        { 0 },
        { .tval = TV_SWORD, .number = 1 },
        { .tval = TV_POTION, .number = 11 },
        { .tval = TV_ARROW, .number = 17 },
        { .tval = TV_BOLT, .number = 9 },
        { .tval = TV_HAFTED, .number = 3 },
        { .tval = TV_HAFTED, .number = 3 },
        { .tval = TV_SWORD, .number = 3 },
        { .tval = TV_ARROW, .number = 60 },
    };
    struct equip_slot slots[] = {
        { .obj = &objects[2] },
        { .obj = &objects[1] },
    };
    struct object *quiver[] = {
        &objects[3], &objects[4], &objects[5], &objects[7], &objects[6], &objects[8],
    };
    struct player_upkeep upkeep = { .quiver = quiver };
    struct player packer = {
        .gear = &objects[1], .body = { .count = 1, .slots = &slots[1] }, .upkeep = &upkeep
    };
    size_t i;

    z_info = &constants;
    player = &packer;
    for (i = 1; i < 7; ++i) {
        objects[i].next = &objects[i + 1];
        objects[i + 1].prev = &objects[i];
    }
    of_on(objects[4].flags, OF_THROWING);
    of_on(objects[5].flags, OF_THROWING);
    of_on(objects[6].flags, OF_THROWING);
    capacity_case("shared-partial-quiver", &packer);
    constants.pack_size = 5;
    objects[3].number = 19;
    capacity_case("exact-full-boundary", &packer);
    objects[3].number = 20;
    capacity_case("one-unit-over", &packer);

    objects[3].number = 17;
    quiver[3] = &objects[8];
    capacity_case("unlinked-quiver-alias", &packer);
    quiver[1] = &objects[3];
    capacity_case("duplicate-quiver-alias", &packer);

    constants.quiver_size = 0;
    capacity_case("no-quiver", &packer);

    packer.gear = NULL;
    constants.quiver_size = 4;
    capacity_case("empty-gear", &packer);
    player = NULL;
}

static void inscription_cases(void)
{
    struct player reader = { 0 };
    const struct {
        const char *label;
        int tval;
        bool throwing;
        bool rogue;
        const char *note;
    } cases[] = {
        { "without-note", TV_ARROW, false, false, NULL },
        { "ineligible", TV_SWORD, false, false, "@f6" },
        { "plain-note", TV_ARROW, false, false, "packed" },
        { "standard-fire", TV_ARROW, false, false, "@f4" },
        { "standard-throw", TV_ARROW, false, false, "@v6" },
        { "throwing-item", TV_HAFTED, true, false, "@v8" },
        { "throwing-item-fire", TV_HAFTED, true, false, "@f5" },
        { "ignore-rogue-key", TV_BOLT, false, false, "@t4 @f5" },
        { "rogue-fire", TV_BOLT, false, true, "@t4 @f5" },
        { "rogue-throw", TV_BOLT, false, true, "@f2 @v7" },
        { "ignore-standard-key", TV_BOLT, false, true, "@f3" },
        { "first-fire", TV_ARROW, false, false, "@f4 @v5" },
        { "first-throw", TV_ARROW, false, false, "@v2 @f7" },
        { "adjacent-markers", TV_ARROW, false, false, "@@v7" },
        { "case-sensitive-key", TV_ARROW, false, false, "@F9 @v6" },
        { "bare-marker", TV_ARROW, false, false, "@" },
        { "terminal-command", TV_ARROW, false, false, "@f" },
        { "first-nondigit", TV_ARROW, false, false, "@fx @f3" },
        { "negative-first-match", TV_ARROW, false, false, "@f/ @v7" },
        { "single-digit", TV_ARROW, false, false, "@f99" },
        { "high-byte", TV_ARROW, false, false, "@f\200" },
    };
    size_t i;

    player = &reader;
    quarks_init();
    for (i = 0; i < sizeof(cases) / sizeof(*cases); ++i) {
        struct object obj = { .tval = cases[i].tval, .number = 1 };
        if (cases[i].throwing) of_on(obj.flags, OF_THROWING);
        if (cases[i].note) obj.note = quark_add(cases[i].note);
        reader.opts.opt[OPT_rogue_like_commands] = cases[i].rogue;
        printf("pack-quiver %s %d\n", cases[i].label, preferred_quiver_slot(&obj));
    }
    quarks_free();
    player = NULL;
}

int main(void)
{
    capacity_cases();
    inscription_cases();
    return 0;
}
