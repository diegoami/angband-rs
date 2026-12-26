/* Compare stack queries with the pinned C core on synthetic records. */
#include <stdio.h>

#include "angband.h"
#include "init.h"
#include "obj-pile.h"
#include "obj-tval.h"
#include "obj-util.h"
#include "object.h"
#include "player.h"

static struct object_base base = { .max_stack = 12 };
static struct object_kind kinds[TV_MAX];
static struct player fixture_player;
static struct angband_constants constants = {
    .curse_max = 2, .quiver_slot_size = 8, .thrown_quiver_mult = 3
};

static void check(const char *name, bool observed)
{
    printf("stack-compatibility %s %d\n", name, observed);
}

static struct object make_object(int tval, int number)
{
    struct object result = {
        .kind = &kinds[tval], .tval = tval, .number = number, .oidx = 1
    };
    return result;
}

static void identity_and_properties(void)
{
    struct object first = make_object(TV_POTION, 1);
    struct object second = make_object(TV_POTION, 1);
    struct object equipped = make_object(TV_POTION, 1);
    struct equip_slot slots[] = { { 0 }, { .obj = &equipped } };
    struct object other_kind = make_object(TV_WAND, 1);
    struct object known_first = make_object(TV_POTION, 1);
    struct object known_second = make_object(TV_WAND, 1);
    struct artifact artifact = { 0 };
    struct object chest1 = make_object(TV_CHEST, 1);
    struct object chest2 = make_object(TV_CHEST, 1);
    struct object rod1 = make_object(TV_ROD, 1);
    struct object rod2 = make_object(TV_ROD, 1);

    fixture_player.body.count = 2;
    fixture_player.body.slots = slots;
    check("self", object_similar(&first, &first, OSTACK_NONE));
    check("equipped-first", object_similar(&equipped, &second, OSTACK_NONE));
    check("equipped-second", object_similar(&first, &equipped, OSTACK_NONE));
    check("detached-with-same-index", object_similar(&first, &second, OSTACK_NONE));
    second.mimicking_m_idx = 1;
    check("mimic", object_similar(&first, &second, OSTACK_NONE));
    second.mimicking_m_idx = 0;
    check("different-kind", object_similar(&first, &other_kind, OSTACK_NONE));
    first.known = &known_first;
    second.known = &known_second;
    check("unknown-list-kind", object_similar(&first, &second, OSTACK_LIST));

    second.flags[0] = 1;
    check("different-flags", object_similar(&first, &second, OSTACK_NONE));
    second.flags[0] = 0;
    second.el_info[0].flags = EL_INFO_RANDOM;
    check("random-element-flag", object_similar(&first, &second, OSTACK_NONE));
    second.el_info[0].flags = EL_INFO_HATES;
    check("element-hates-flag", object_similar(&first, &second, OSTACK_NONE));
    second.el_info[0].flags = EL_INFO_IGNORE;
    check("element-ignore-flag", object_similar(&first, &second, OSTACK_NONE));
    second.el_info[0].flags = 0;
    second.el_info[0].res_level = 1;
    check("element-resistance", object_similar(&first, &second, OSTACK_NONE));
    second.el_info[0].res_level = 0;
    second.artifact = &artifact;
    check("artifact", object_similar(&first, &second, OSTACK_NONE));

    check("chests", object_similar(&chest1, &chest2, OSTACK_NONE));
    rod2.timeout = 20;
    check("charging-rods", object_similar(&rod1, &rod2, OSTACK_NONE));
    fixture_player.body.count = 0;
    fixture_player.body.slots = NULL;
}

static void charges_and_inscriptions(void)
{
    struct object first = make_object(TV_WAND, 1);
    struct object second = make_object(TV_WAND, 1);

    first.pval = MAX_PVAL - 1;
    second.pval = 1;
    first.note = 7;
    second.note = 9;
    check("charges-at-limit", object_similar(&first, &second, OSTACK_NONE));
    check("different-inscriptions", object_stackable(&first, &second, OSTACK_NONE));
    second.note = first.note;
    check("same-inscription", object_stackable(&first, &second, OSTACK_NONE));
    second.note = 0;
    check("one-uninscribed", object_stackable(&first, &second, OSTACK_NONE));
    second.pval = 2;
    check("charges-over-limit", object_stackable(&first, &second, OSTACK_NONE));
}

static void knowledge_fuel_and_curses(void)
{
    struct object first = make_object(TV_SWORD, 1);
    struct object second = make_object(TV_SWORD, 1);
    struct object known_first = make_object(TV_SWORD, 1);
    struct object known_second = make_object(TV_SWORD, 1);
    struct ego_item ego = { 0 };
    struct curse_data first_curses[] = { { 0, 0 }, { 2, 1 } };
    struct curse_data second_curses[] = { { 0, 0 }, { 3, 2 } };
    struct object light1 = make_object(TV_LIGHT, 1);
    struct object light2 = make_object(TV_LIGHT, 1);

    first.to_h = second.to_h = known_first.to_h = 3;
    first.known = &known_first;
    second.known = &known_second;
    check("mixed-knowledge-list", object_similar(&first, &second, OSTACK_LIST));
    check("mixed-knowledge-pack", object_similar(&first, &second, OSTACK_NONE));
    known_second.to_h = 3;
    check("full-knowledge-list", object_similar(&first, &second, OSTACK_LIST));
    second.ds = 2;
    check("different-dice", object_similar(&first, &second, OSTACK_NONE));
    second.ds = 0;
    second.to_a = 1;
    check("different-bonuses", object_similar(&first, &second, OSTACK_NONE));
    second.to_a = 0;
    second.modifiers[0] = 1;
    check("different-modifiers", object_similar(&first, &second, OSTACK_NONE));
    second.modifiers[0] = 0;
    second.ego = &ego;
    check("different-egos", object_similar(&first, &second, OSTACK_NONE));
    second.ego = NULL;

    first.curses = first_curses;
    second.curses = second_curses;
    check("different-curse-power", object_similar(&first, &second, OSTACK_NONE));
    second.curses[1].power = 2;
    check("different-curse-timeout", object_similar(&first, &second, OSTACK_NONE));
    first.timeout = second.timeout = 2;
    check("recharging-wearable", object_similar(&first, &second, OSTACK_NONE));
    light1.timeout = 10;
    light2.timeout = 11;
    check("different-light-fuel", object_similar(&light1, &light2, OSTACK_NONE));
    light2.timeout = 10;
    check("same-light-fuel", object_similar(&light1, &light2, OSTACK_NONE));
}

static void stack_limits(void)
{
    struct object first = make_object(TV_ARROW, 5);
    struct object second = make_object(TV_ARROW, 7);
    struct object thrown1 = make_object(TV_SWORD, 1);
    struct object thrown2 = make_object(TV_SWORD, 1);

    check("base-at-limit", object_mergeable(&first, &second, OSTACK_NONE));
    second.number = 8;
    check("base-over-limit", object_mergeable(&first, &second, OSTACK_NONE));
    check("store-skips-base", object_mergeable(&first, &second, OSTACK_STORE));
    check("store-skips-quiver", object_mergeable(&first, &second, OSTACK_STORE | OSTACK_QUIVER));
    second.number = 3;
    check("quiver-ammo-at-limit", object_mergeable(&first, &second, OSTACK_QUIVER));
    second.number = 4;
    check("quiver-ammo-over-limit", object_mergeable(&first, &second, OSTACK_QUIVER));
    first.number = 250;
    second.number = 10;
    check("wide-stack-total", object_mergeable(&first, &second, OSTACK_NONE));
    check("quiver-thrown-at-limit", object_mergeable(&thrown1, &thrown2, OSTACK_QUIVER));
    thrown2.number = 2;
    check("quiver-thrown-over-limit", object_mergeable(&thrown1, &thrown2, OSTACK_QUIVER));
}

int main(void)
{
    int tval;
    for (tval = 0; tval < TV_MAX; ++tval) {
        kinds[tval].tval = tval;
        kinds[tval].kidx = tval;
        kinds[tval].base = &base;
    }
    player = &fixture_player;
    z_info = &constants;
    identity_and_properties();
    charges_and_inscriptions();
    knowledge_fuel_and_curses();
    stack_limits();
    return 0;
}
