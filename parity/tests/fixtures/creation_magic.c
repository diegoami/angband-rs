/* Exercise pinned creation magic with synthetic numeric templates. */
#include <inttypes.h>
#include <limits.h>
#include <stdio.h>

#include "angband.h"
#include "init.h"
#include "message.h"
#include "obj-curse.h"
#include "obj-make.h"
#include "object.h"
#include "player.h"

extern struct init_module obj_make_module;
extern struct chest_trap *chest_traps;

#define CASE_ALLOW (1u << 0)
#define CASE_GOOD (1u << 1)
#define CASE_GREAT (1u << 2)
#define CASE_EXTRA (1u << 3)
#define CASE_DISABLED (1u << 4)
#define CASE_PLURAL (1u << 5)
#define CASE_CREATED (1u << 6)
#define CASE_PREASSIGNED (1u << 7)
#define CASE_EGO (1u << 8)
#define CASE_BLESSED (1u << 9)
#define CASE_WIDTH (1u << 10)

static struct object_kind kinds[] = {
    { 0 },
    { .tval = TV_SWORD, .sval = 1 },
    { .tval = TV_SOFT_ARMOR, .sval = 1 },
    { .tval = TV_ARROW, .sval = 1 },
    { .tval = TV_CHEST, .sval = 1, .level = 48 },
    { .tval = TV_RING, .sval = 1, .name = "Speed" },
    { .tval = TV_POTION, .sval = 1 },
    { .tval = TV_SWORD, .sval = 2 },
    { .tval = TV_RING, .sval = 2, .name = "plain" },
    { .tval = TV_BOW, .sval = 1 },
};
static int artifact_curses[] = { 0, 6, 0 };
static struct artifact artifacts[] = {
    { 0 },
    { .aidx = 1, .tval = TV_SWORD, .sval = 2, .name = "first sample", .alloc_max = 40, .alloc_prob = 100 },
    { .aidx = 2, .tval = TV_RING, .sval = 99 },
    { .aidx = 3, .tval = TV_SWORD, .sval = 1, .name = "depth sample",
      .alloc_min = 20, .alloc_max = 4, .alloc_prob = 100 },
    { .aidx = 4, .tval = TV_SWORD, .sval = 1, .name = "second sample", .alloc_max = 40,
      .alloc_prob = 100, .to_h = 27, .to_d = 19, .to_a = -2, .ac = 3, .dd = 4, .ds = 6,
      .weight = 13, .modifiers = { 3 }, .curses = artifact_curses },
    { .aidx = 5, .tval = TV_SWORD, .sval = 1, .name = "third sample", .alloc_max = 40,
      .alloc_prob = 100, .to_h = -4, .to_d = 32, .to_a = 3, .ac = 2, .dd = 6, .ds = 8,
      .weight = 18, .modifiers = { -3 } },
};
static struct artifact_upkeep upkeep[N_ELEMENTS(artifacts)];
static struct poss_item sword = { .kidx = 1 };
static struct poss_item armor = { .kidx = 2 };
static struct ego_item egos[] = {
    { 0 },
    { .eidx = 1, .alloc_max = 40, .alloc_prob = 5, .poss_items = &sword,
      .to_h.base = 1, .min_to_h = 12, .min_to_d = 255, .min_to_a = 13, .min_modifiers = { 6 } },
    { .eidx = 2, .alloc_min = 3, .alloc_max = 40, .alloc_prob = 5, .poss_items = &armor,
      .to_a.base = 2, .min_to_h = 255, .min_to_d = 255, .min_to_a = 17, .min_modifiers = { 9 } },
};
static bool first_eligible[TV_MAX] = { [TV_SWORD] = true, [TV_SOFT_ARMOR] = true, [TV_RING] = true };
static bool second_eligible[TV_MAX] = { [TV_SOFT_ARMOR] = true };
static struct object curse_template = { .time = { .base = 3, .dice = 1, .sides = 5 } };
static struct curse curse_records[] = {
    { 0 },
    { .name = "first", .poss = first_eligible, .obj = &curse_template },
    { .name = "second", .poss = second_eligible, .obj = &curse_template },
};
static struct chest_trap traps[] = {
    { .pval = 1 }, { .level = 1, .pval = 2 }, { .level = 30, .pval = 4 },
    { .level = 48, .pval = 8 }, { .level = 49, .pval = 16 },
};

static void report(const char *label, uint32_t seed, int power, struct object *obj)
{
    const struct curse_data zero = { 0 };
    struct curse_data first = obj->curses ? obj->curses[1] : zero;
    struct curse_data second = obj->curses ? obj->curses[2] : zero;
    const int values[] = {
        power, obj->artifact ? (int)obj->artifact->aidx : -1,
        obj->ego ? (int)obj->ego->eidx : -1, obj->to_h, obj->to_d, obj->to_a,
        obj->ac, obj->dd, obj->ds, obj->weight, obj->pval, obj->number,
        obj->modifiers[0], obj->modifiers[OBJ_MOD_SPEED], obj->timeout,
        first.power, first.timeout, second.power, second.timeout,
        of_has(obj->flags, OF_TAKES_FUEL), upkeep[4].created, upkeep[5].created,
        messages_num(),
    };
    printf("creation-magic %s %" PRIu32, label, seed);
    for (size_t i = 0; i < N_ELEMENTS(values); ++i) {
        printf(" %d", values[i]);
    }
    printf(" %" PRIu32 "\n", Rand_value);
}

int main(void)
{
    static struct angband_constants constants = {
        .k_max = N_ELEMENTS(kinds), .a_max = N_ELEMENTS(artifacts), .e_max = N_ELEMENTS(egos),
        .max_depth = 40, .max_obj_depth = 40, .great_ego = 5, .curse_max = N_ELEMENTS(curse_records),
    };
    struct player character = { 0 };
    const struct { const char *label; int kind; int depth; int level; unsigned settings; } cases[] = {
        { "rolled", 1, 12, 12, 0 },
        { "excellent", 1, 12, 12, CASE_GOOD | CASE_GREAT },
        { "existing-ego", 1, 12, 12, CASE_GOOD | CASE_GREAT | CASE_EGO },
        { "blessed", 1, 12, 12, CASE_GOOD | CASE_GREAT | CASE_BLESSED },
        { "weapon-width", 9, 12, 12, CASE_GOOD | CASE_GREAT | CASE_WIDTH },
        { "artifact", 1, 8, 12, CASE_ALLOW | CASE_GOOD | CASE_GREAT },
        { "special-kind", 7, 8, 12, CASE_ALLOW | CASE_GOOD | CASE_GREAT },
        { "town", 1, 0, 12, CASE_ALLOW | CASE_GOOD | CASE_GREAT },
        { "disabled", 1, 8, 12, CASE_ALLOW | CASE_GOOD | CASE_GREAT | CASE_DISABLED },
        { "plural", 1, 8, 12, CASE_ALLOW | CASE_GOOD | CASE_GREAT | CASE_PLURAL },
        { "already-created", 1, 8, 12, CASE_ALLOW | CASE_GOOD | CASE_GREAT | CASE_CREATED },
        { "preassigned", 1, 8, 12, CASE_ALLOW | CASE_GOOD | CASE_GREAT | CASE_PREASSIGNED },
        { "preassigned-no-roll", 1, 8, 12, CASE_GOOD | CASE_GREAT | CASE_PREASSIGNED },
        { "forced-great", 1, 8, -33, CASE_ALLOW | CASE_GREAT },
        { "extra", 1, 8, -33, CASE_ALLOW | CASE_EXTRA },
        { "armour", 2, 12, 12, CASE_GOOD | CASE_GREAT },
        { "missile", 3, 12, 12, CASE_GOOD | CASE_GREAT },
        { "chest", 4, 12, 12, 0 },
        { "speed", 5, 12, 12, 0 },
        { "potion", 6, 12, 12, 0 },
        { "plain-ring", 8, 12, 12, 0 },
    };
    for (size_t i = 0; i < N_ELEMENTS(kinds); ++i) {
        kinds[i].kidx = i;
    }
    for (size_t i = 0; i + 1 < N_ELEMENTS(traps); ++i) {
        traps[i].next = &traps[i + 1];
    }
    kf_on(kinds[7].kind_flags, KF_INSTA_ART);
    k_info = kinds;
    a_info = artifacts;
    aup_info = upkeep;
    e_info = egos;
    curses = curse_records;
    chest_traps = traps;
    z_info = &constants;
    player = &character;
    Rand_quick = true;
    obj_make_module.init();
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
        unsigned settings = cases[i].settings;
        struct object_kind *kind = &kinds[cases[i].kind];
        character.depth = cases[i].depth;
        OPT(player, birth_no_artifacts) = (settings & CASE_DISABLED) != 0;
        for (uint32_t seed = 0; seed < 32; ++seed) {
            struct object obj = {
                .kind = kind, .tval = kind->tval, .sval = kind->sval,
                .number = (settings & CASE_PLURAL) ? 2 : 1, .dd = 2, .ds = 4,
                .timeout = 17, .to_h = (settings & CASE_WIDTH) ? INT16_MAX - 1 : 0,
                .artifact = (settings & CASE_PREASSIGNED) ? &artifacts[5] : NULL,
                .ego = (settings & CASE_EGO) ? &egos[1] : NULL, .modifiers = { -4 },
            };
            of_on(obj.flags, OF_TAKES_FUEL);
            if (settings & CASE_BLESSED) {
                of_on(obj.flags, OF_BLESSED);
            }
            for (size_t j = 0; j < N_ELEMENTS(upkeep); ++j) {
                upkeep[j] = (struct artifact_upkeep){ .aidx = j, .created = j == 4 && (settings & CASE_CREATED) };
            }
            messages_init();
            Rand_value = seed;
            int power = apply_magic(&obj, cases[i].level, settings & CASE_ALLOW,
                settings & CASE_GOOD, settings & CASE_GREAT, settings & CASE_EXTRA);
            report(cases[i].label, seed, power, &obj);
            messages_free();
            mem_free(obj.curses);
        }
    }
    obj_make_module.cleanup();
    return 0;
}
