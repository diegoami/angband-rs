/* Exercise the pinned ignore queries with synthetic records. */
#include <stdio.h>

#include "angband.h"
#include "cave.h"
#include "init.h"
#include "obj-ignore.h"
#include "object.h"
#include "player.h"
#include "z-quark.h"

extern struct init_module ignore_module;

static struct object_kind kinds[TV_MAX];
static struct ego_item ego = { .eidx = 1 };
static struct artifact artifact;
static struct angband_constants constants = { .e_max = 2 };

static struct object make_object(int tval)
{
    struct object result = { .tval = tval, .kind = &kinds[tval] };
    return result;
}

static void report(const char *test, int value)
{
    printf("ignore-decision %s %d\n", test, value);
}

static void quality(void)
{
    struct object obj = make_object(TV_SWORD);
    struct object known = make_object(TV_SWORD);
    kinds[TV_SWORD].to_d = (random_value){ .base = -5, .dice = 2, .sides = 4, .m_bonus = 9 };
    kinds[TV_SWORD].to_h.base = 5;
    obj.to_d = known.to_d = -3;
    report("no-knowledge", ignore_level_of(&obj));
    obj.known = &known;
    report("average-at-base", ignore_level_of(&obj));
    obj.to_h = known.to_h = 1;
    report("positive-below-base", ignore_level_of(&obj));
    obj.to_d = known.to_d = -4;
    obj.to_a = known.to_a = 1;
    report("damage-outweighs-hit-and-ac", ignore_level_of(&obj));
    obj.ego = &ego;
    report("fully-known-ego", ignore_level_of(&obj));
    obj.ego = NULL;
    obj.artifact = &artifact;
    report("fully-known-artifact", ignore_level_of(&obj));
    known.to_a = 0;
    known.notice = OBJ_NOTICE_ASSESSED;
    report("assessed-artifact", ignore_level_of(&obj));
    obj.artifact = NULL;
    report("assessed-partial", ignore_level_of(&obj));
    known.notice = 0;
    report("unassessed-partial", ignore_level_of(&obj));
    kinds[TV_SWORD].to_d = (random_value){ 0 };
    kinds[TV_SWORD].to_h.base = 0;
}

static void jewelry(void)
{
    struct object obj = make_object(TV_RING);
    struct object known = make_object(TV_RING);
    obj.known = &known;
    obj.to_a = 8;
    known.modifiers[0] = -1;
    report("jewelry-negative-modifier", ignore_level_of(&obj));
    known.to_h = -1;
    report("jewelry-negative-combat", ignore_level_of(&obj));
    known.modifiers[1] = 1;
    report("jewelry-positive-modifier", ignore_level_of(&obj));
    known.modifiers[1] = 0;
    known.to_d = 1;
    report("jewelry-positive-combat", ignore_level_of(&obj));
}

static void precedence(void)
{
    struct object obj = make_object(TV_SWORD);
    struct object known = make_object(TV_SWORD);
    struct object other = make_object(TV_FLASK);
    struct object known_other = make_object(TV_FLASK);
    ignore_level[ITYPE_SHARP] = IGNORE_ALL;
    report("decision-no-knowledge", object_is_ignored(&obj));
    obj.known = &known;
    obj.artifact = &artifact;
    report("protected-artifact", object_is_ignored(&obj));
    known.notice = OBJ_NOTICE_IGNORE;
    report("marked-artifact", object_is_ignored(&obj));
    known.notice = 0;
    obj.artifact = NULL;
    obj.note = quark_add("test !k");
    report("protected-destroy-inscription", object_is_ignored(&obj));
    obj.note = quark_add("test !*");
    report("protected-all-inscription", object_is_ignored(&obj));
    known.notice = OBJ_NOTICE_IGNORE;
    report("marked-protected-inscription", object_is_ignored(&obj));
    known.notice = 0;
    obj.note = 0;
    ignore_level[ITYPE_SHARP] = IGNORE_NONE;
    kinds[TV_SWORD].ignore = IGNORE_IF_UNAWARE;
    report("kind-unaware", object_is_ignored(&obj));
    kinds[TV_SWORD].aware = true;
    report("kind-aware-excludes-unaware", object_is_ignored(&obj));
    kinds[TV_SWORD].ignore = IGNORE_IF_AWARE;
    report("kind-aware", object_is_ignored(&obj));
    kinds[TV_SWORD].ignore = 0;
    ego_ignore_types[1][ITYPE_SHARP] = true;
    obj.ego = &ego;
    report("ego-preference", ego_is_ignored(1, ITYPE_SHARP));
    report("unknown-ego", object_is_ignored(&obj));
    known.ego = &ego;
    report("known-ego", object_is_ignored(&obj));
    obj.ego = known.ego = NULL;
    obj.to_d = 1;
    ignore_level[ITYPE_SHARP] = IGNORE_ALL;
    report("quality-unassessed", object_is_ignored(&obj));
    known.notice = OBJ_NOTICE_ASSESSED;
    report("quality-all-assessed", object_is_ignored(&obj));
    ignore_level[ITYPE_SHARP] = IGNORE_GOOD;
    report("quality-good-partial", object_is_ignored(&obj));
    known.to_d = obj.to_d;
    report("quality-good-fully-known", object_is_ignored(&obj));
    other.known = &known_other;
    report("uncategorized", object_is_ignored(&other));
}

static void floor_decisions(void)
{
    struct player fixture_player = { 0 };
    struct object real = make_object(TV_SWORD);
    struct object known = make_object(TV_SWORD);
    struct object *objects[] = { NULL, NULL, &real };
    struct chunk chunk = { .objects = objects };
    real.known = &known;
    real.oidx = known.oidx = 2;
    known.notice = OBJ_NOTICE_IGNORE;
    cave = &chunk;
    report("real-eligible", ignore_item_ok(&fixture_player, &real));
    report("remembered-eligible", ignore_known_item_ok(&fixture_player, &known));
    fixture_player.unignoring = true;
    report("real-unignore-mode", ignore_item_ok(&fixture_player, &real));
    report("remembered-unignore-mode", ignore_known_item_ok(&fixture_player, &known));
    cave = NULL;
}

int main(void)
{
    z_info = &constants;
    for (int tval = 0; tval < TV_MAX; ++tval) {
        kinds[tval].name = "Test item";
        kinds[tval].tval = tval;
    }
    ignore_module.init();
    quarks_init();
    quality();
    jewelry();
    precedence();
    floor_decisions();
    quarks_free();
    ignore_module.cleanup();
    return 0;
}
