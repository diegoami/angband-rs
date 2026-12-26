/* Query synthetic object records through the pinned C implementation. */
#include <inttypes.h>
#include <stdio.h>

#include "angband.h"
#include "cave.h"
#include "effects.h"
#include "game-event.h"
#include "init.h"
#include "message.h"
#include "obj-curse.h"
#include "obj-ignore.h"
#include "obj-knowledge.h"
#include "obj-pile.h"
#include "obj-slays.h"
#include "object.h"
#include "player-calcs.h"
#include "player-history.h"
#include "player.h"
#include "project.h"
#include "store.h"
#include "z-quark.h"

extern struct init_module rune_module;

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

static int first_rune(enum rune_variety variety)
{
    for (int i = 0; i < max_runes(); ++i) {
        if (rune_variety(i) == variety) return i;
    }
    abort();
}

static void set_fixture_rune_properties(void)
{
    static struct obj_property properties[OF_MAX - 1 + OBJ_MOD_MAX];
    static struct projection elements[ELEM_HIGH_MAX];
    for (int i = 1; i < OF_MAX; ++i) {
        properties[i - 1].type = OBJ_PROPERTY_FLAG;
        properties[i - 1].index = i;
    }
    for (int i = 0; i < OBJ_MOD_MAX; ++i) {
        properties[OF_MAX - 1 + i].type = OBJ_PROPERTY_MOD;
        properties[OF_MAX - 1 + i].index = i;
    }
    obj_properties = properties;
    projections = elements;
}

static void rune_matching(void)
{
    static struct brand brand_table[3] = { { 0 }, { .name = "test" }, { .name = "test" } };
    static struct slay slay_table[3] = {
        { 0 }, { .name = "test", .race_flag = 1 }, { .name = "alias", .race_flag = 1 }
    };
    static struct curse curse_table[2] = { { 0 }, { .name = "test" } };
    static struct angband_constants limits = {
        .brand_max = 3, .slay_max = 3, .curse_max = 2,
        .property_max = OF_MAX - 1 + OBJ_MOD_MAX,
        .ordinary_kind_max = 2,
    };
    z_info = &limits;
    set_fixture_rune_properties();
    brands = brand_table;
    slays = slay_table;
    curses = curse_table;
    rune_module.init();

    bool selected[3] = { false, false, true };
    struct curse_data curse_data[2] = { { 0 }, { .power = 2 } };
    struct object_kind armor = { .to_h = { .base = 3 } };
    struct object actual = { .kind = &armor, .tval = TV_SOFT_ARMOR, .to_h = 3 };
    struct object learned = { .to_h = 1, .brands = selected, .slays = selected, .curses = curse_data };
    struct player player = { .obj_k = &learned };
    int brand = first_rune(RUNE_VAR_BRAND);
    int slay = first_rune(RUNE_VAR_SLAY);
    int curse = first_rune(RUNE_VAR_CURSE);

    report("rune-standard-hit", object_has_rune(&actual, COMBAT_RUNE_TO_H));
    report("rune-learned-hit", player_knows_rune(&player, COMBAT_RUNE_TO_H));
    actual.to_h = 4;
    report("rune-extra-hit", object_has_rune(&actual, COMBAT_RUNE_TO_H));
    report("rune-no-brand-table", object_has_rune(&actual, brand));
    actual.brands = selected;
    actual.slays = selected;
    report("rune-brand-alias", object_has_rune(&actual, brand));
    report("rune-slay-alias", object_has_rune(&actual, slay));
    report("rune-brand-representative-unknown", player_knows_rune(&player, brand));
    report("rune-slay-representative-unknown", player_knows_rune(&player, slay));
    report("rune-brand-index-known", player_knows_brand(&player, 2));
    report("rune-slay-index-known", player_knows_slay(&player, 2));
    report("rune-curse-nonzero", player_knows_rune(&player, curse));
    report("rune-curse-not-learned", player_knows_curse(&player, 1));
    curse_data[1].power = 1;
    report("rune-curse-learned", player_knows_curse(&player, 1));
    rune_module.cleanup();
}

static void ego_knowledge(void)
{
    struct object learned = { 0 };
    struct player player = { .obj_k = &learned };
    struct ego_item ego = { 0 };
    struct object actual = { 0 };
    int cursed[2] = { 0, 5 };
    struct curse_data curse_data[2] = { { 0 }, { .power = 5 } };

    ego.modifiers[0] = (random_value) { .base = -1, .dice = 1, .sides = 2 };
    report("ego-unknown-roll", player_knows_ego(&player, &ego, NULL));
    report("ego-possible-zero", player_knows_ego(&player, &ego, &actual));
    actual.modifiers[0] = 1;
    report("ego-nonzero-roll", player_knows_ego(&player, &ego, &actual));
    actual.modifiers[0] = 0;
    ego.modifiers[0].base = -3;
    report("ego-impossible-zero", player_knows_ego(&player, &ego, &actual));
    ego.modifiers[0] = (random_value) { .m_bonus = 65535 };
    report("ego-narrowed-bonus", player_knows_ego(&player, &ego, NULL));
    learned.modifiers[0] = 1;
    ego.curses = cursed;
    learned.curses = curse_data;
    report("ego-curse-not-learned", player_knows_ego(&player, &ego, NULL));
    curse_data[1].power = 1;
    report("ego-curse-learned", player_knows_ego(&player, &ego, NULL));
}

static void project_knowledge(void)
{
    bool brands_here[3] = { false, true, true };
    bool brands_learned[3] = { false, false, true };
    bool slays_here[3] = { false, true, false };
    bool slays_learned[3] = { false, false, false };
    struct curse_data curse_here[2] = { { 0 }, { .power = 5 } };
    struct curse_data curse_learned[2] = { { 0 }, { .power = 2 } };
    struct object_kind kind = { .kidx = 1, .tval = TV_CHEST };
    struct object learned = {
        .dd = 1, .ac = 1, .to_h = 1, .to_d = 1, .brands = brands_learned,
        .slays = slays_learned, .curses = curse_learned,
    };
    struct player player = { .obj_k = &learned };
    struct object known = { .pval = 17, .notice = OBJ_NOTICE_ASSESSED, .modifiers = { 0, 3 } };
    struct object actual = {
        .kind = &kind, .known = &known, .tval = TV_CHEST, .number = 2,
        .pval = 9, .dd = 4, .ds = 7, .ac = 6, .to_a = 5, .to_h = 2, .to_d = 3,
        .modifiers = { 4, 7 }, .brands = brands_here, .slays = slays_here, .curses = curse_here,
    };
    player_know_object(&player, &actual);
    report("projection-mismatched-kind", known.modifiers[1] == 3);

    known.kind = &kind;
    known.brands = mem_zalloc(3 * sizeof(bool));
    known.slays = mem_zalloc(3 * sizeof(bool));
    known.curses = mem_zalloc(2 * sizeof(struct curse_data));
    known.brands[1] = known.slays[1] = true;
    known.curses[1].timeout = 11;
    learned.modifiers[0] = 1;
    learned.el_info[ELEM_ACID].res_level = 1;
    learned.el_info[ELEM_FIRE].res_level = -1;
    actual.el_info[ELEM_ACID] = (struct element_info) { .res_level = -1, .flags = 4 };
    actual.el_info[ELEM_FIRE].res_level = 2;
    known.el_info[ELEM_FIRE].res_level = 5;
    of_on(learned.flags, OF_FREE_ACT);
    of_on(actual.flags, OF_FREE_ACT);
    of_on(actual.flags, OF_REGEN);
    of_on(known.flags, OF_REGEN);
    player_know_object(&player, &actual);
    report("projection-dice-armor", known.dd == 4 && known.ds == 0 && known.ac == 6);
    report("projection-chest-value", known.pval == 17);
    report("projection-combat", known.to_a == 0 && known.to_h == 2 && known.to_d == 3);
    report("projection-modifiers", known.modifiers[0] == 4 && known.modifiers[1] == 0);
    report("projection-resistance", known.el_info[ELEM_ACID].res_level == -1 &&
        known.el_info[ELEM_ACID].flags == 4 && known.el_info[ELEM_FIRE].res_level == 0);
    report("projection-flags", of_has(known.flags, OF_FREE_ACT) && !of_has(known.flags, OF_REGEN));
    report("projection-brand", known.brands && !known.brands[1] && known.brands[2]);
    report("projection-no-known-slay", known.slays == NULL);
    report("projection-known-curse", known.curses && known.curses[1].power == 5 &&
        known.curses[1].timeout == 11);

    actual.curses = NULL;
    player_know_object(&player, &actual);
    report("projection-absent-curse", known.curses == NULL);

    known.notice = 0;
    known.modifiers[1] = 3;
    player_know_object(&player, &actual);
    report("projection-distant-base", known.number == 2 && known.modifiers[1] == 3);

    actual.kind = known.kind = NULL;
    actual.brands = NULL;
    actual.to_d = 7;
    player_know_object(&player, &actual);
    report("projection-curse-template", known.to_d == 7 && known.brands[2]);
    mem_free(known.brands);
}

static void propagate_flavor_awareness(void)
{
    static struct angband_constants limits = { .store_max = 2, .ordinary_kind_max = 2 };
    struct flavor flavor = { 0 };
    struct object_kind kind = { .kidx = 1, .flavor = &flavor, .dd = 2, .ds = 3, .ac = 4,
        .ignore = IGNORE_IF_UNAWARE };
    struct object_kind other_kind = { .kidx = 2 };
    struct effect effect = { 0 };
    struct object learned = { .dd = 1, .ds = 1, .ac = 1 };
    struct object known = { .weight = 31 };
    struct object obj = { .kind = &kind, .known = &known, .tval = TV_POTION,
        .effect = &effect, .weight = 7 };
    struct object carried_known = { 0 };
    struct object other_carried_known = { 0 };
    struct object other_carried = { .kind = &other_kind, .known = &other_carried_known,
        .tval = TV_POTION, .number = 4 };
    struct object carried = { .kind = &kind, .known = &carried_known, .next = &other_carried,
        .tval = TV_POTION, .number = 3, .pval = 11, .effect = &effect };
    struct object stock_known = { 0 };
    struct object other_stock_known = { 0 };
    struct object stock = { .kind = &kind, .known = &stock_known, .tval = TV_POTION,
        .number = 5, .pval = 13, .effect = &effect };
    struct object other_stock = { .kind = &other_kind, .known = &other_stock_known,
        .tval = TV_POTION, .number = 6 };
    struct store stores_here[2] = { { .stock = &stock }, { .stock = &other_stock } };
    struct player_upkeep upkeep = { .notice = PN_COMBINE };
    struct player player_here = { .gear = &carried, .obj_k = &learned, .upkeep = &upkeep };

    z_info = &limits;
    player = &player_here;
    stores = stores_here;
    cave = NULL;
    object_flavor_aware(&player_here, &obj);
    report("awareness-target-effect", kind.aware && known.effect == &effect && known.weight == 31);
    report("awareness-ignores", kind_is_ignored_aware(&kind) && kind_is_ignored_unaware(&kind) &&
        upkeep.notice == (PN_COMBINE | PN_IGNORE));
    report("awareness-carried", carried_known.kind == &kind && carried_known.number == 3 &&
        carried_known.pval == 11 && carried_known.effect == &effect && carried_known.dd == 2 &&
        carried_known.ds == 3 && carried_known.ac == 4);
    report("awareness-other-carried", other_carried_known.kind == &other_kind &&
        other_carried_known.number == 4 && !other_kind.aware);
    report("awareness-stores", stock_known.kind == &kind && stock_known.number == 5 &&
        stock_known.pval == 13 && stock_known.effect == &effect &&
        other_stock_known.kind == &other_kind && other_stock_known.number == 6);

    known.effect = NULL;
    carried_known.number = 1;
    stock_known.number = 1;
    upkeep.notice = PN_COMBINE;
    object_flavor_aware(&player_here, &obj);
    report("awareness-idempotent", !known.effect && carried_known.number == 1 &&
        stock_known.number == 1 && upkeep.notice == PN_COMBINE);

    object_flavor_tried(&obj);
    object_flavor_tried(&other_carried);
    report("awareness-ordinary-tried", kind.tried);
    report("awareness-special-tried", other_kind.tried);
    player = NULL;
    stores = NULL;
}

static void report_applied(const char *label, const struct object *actual)
{
    const struct object *known = actual->known;
    printf("knowledge-case %s %d %d %d %d %d %d %d %u |%s|\n",
           label, known->ego != NULL, actual->ego && actual->ego->everseen,
           actual->kind->aware, actual->kind->everseen, known->effect != NULL,
           known->el_info[ELEM_ACID].flags, object_fully_known(actual),
           messages_num(), message_str(0));
}

static bool apply_knowledge(void)
{
    static struct angband_constants limits = {
        .ordinary_kind_max = 3, .pack_size = 1, .curse_max = 2,
    };
    struct effect effect = { 0 };
    struct flavor flavor = { .text = "ash gray" };
    struct ego_item ego = { .eidx = 1, .name = "of Calibration" };
    ego.modifiers[0] = (random_value) { .base = -1, .dice = 1, .sides = 2 };
    struct object_kind gizmo = { .kidx = 1, .tval = TV_FLASK, .name = "& Gizmo~" };
    struct object_kind tracing = {
        .kidx = 2, .tval = TV_RING, .name = "Tracing", .flavor = &flavor,
    };
    struct object_kind tabard = {
        .kidx = 3, .tval = TV_SOFT_ARMOR, .name = "& Tabard~", .effect = &effect,
    };
    struct curse_data learned_curses[2] = { 0 };
    struct object learned = { .curses = learned_curses };
    struct object known = {
        .kind = &gizmo, .tval = TV_FLASK, .number = 1, .notice = OBJ_NOTICE_ASSESSED,
    };
    struct object carried = {
        .kind = &gizmo, .tval = TV_FLASK, .number = 1, .effect = &effect,
        .ego = &ego, .known = &known,
    };
    struct object *pack[] = { &carried };
    struct player_upkeep upkeep = { .inven = pack };
    struct player p = { .obj_k = &learned, .gear = &carried, .upkeep = &upkeep };
    carried.el_info[ELEM_ACID].flags = 4;
    z_info = &limits;
    player = &p;
    messages_init();
    player_know_object(&p, &carried);
    report_applied("apply-ego-carried", &carried);
    player_know_object(&p, &carried);
    report_applied("apply-ego-repeat", &carried);
    if (message_count(0) != 1) return false;

    messages_free();
    messages_init();
    ego.everseen = false;
    known = (struct object) {
        .kind = &tabard, .tval = TV_SOFT_ARMOR, .number = 1,
        .notice = OBJ_NOTICE_ASSESSED,
    };
    carried.kind = &tabard;
    carried.tval = TV_SOFT_ARMOR;
    player_know_object(&p, &carried);
    report_applied("apply-special", &carried);

    struct curse_data unknown_curses[2] = { { 0 }, { .power = 5 } };
    struct object ring_known = {
        .kind = &tracing, .tval = TV_RING, .number = 1, .notice = OBJ_NOTICE_ASSESSED,
        .oidx = 1,
    };
    struct object ring = {
        .kind = &tracing, .tval = TV_RING, .number = 1, .effect = &effect, .known = &ring_known,
        .oidx = 1, .curses = unknown_curses,
    };
    ring.el_info[ELEM_ACID].flags = 4;
    p.grid = ring.grid = loc(1, 1);
    struct square squares[3][3] = { 0 };
    squares[1][1].obj = &ring;
    struct square *rows[] = { squares[0], squares[1], squares[2] };
    struct chunk active = { .width = 3, .height = 3, .squares = rows };
    struct chunk remembered = { .width = 3, .height = 3 };
    p.cave = &remembered;
    p.gear = NULL;
    cave = &active;
    player_know_object(&p, &ring);
    report_applied("apply-jewelry-ground", &ring);

    messages_free();
    messages_init();
    p.grid.x = 2;
    tracing.everseen = false;
    player_know_object(&p, &ring);
    report_applied("apply-jewelry-away", &ring);

    struct artifact artifact = { 0 };
    p.grid.x = 1;
    ring.artifact = &artifact;
    player_know_object(&p, &ring);
    report_applied("apply-jewelry-artifact", &ring);
    messages_free();
    player = NULL;
    cave = NULL;
    return true;
}

struct refresh_item {
    struct object real;
    struct object known;
};

static void init_refresh_item(struct refresh_item *item, struct object_kind *kind,
                              struct effect *effect, int pval, bool modifier)
{
    item->known = (struct object) {
        .kind = kind, .tval = kind->tval, .number = 1,
        .notice = OBJ_NOTICE_ASSESSED,
    };
    item->real = (struct object) {
        .kind = kind, .tval = kind->tval, .number = 1, .known = &item->known,
        .effect = effect, .pval = pval, .modifiers = { modifier },
    };
    item->real.el_info[ELEM_ACID].flags = 4;
}

static void report_refreshed(const char *label, const struct refresh_item *item)
{
    const struct object *real = &item->real;
    const struct object *known = &item->known;
    const char *note = quark_str(real->note);
    printf("knowledge-case refresh-%s %d %d %d %d %zu |%s|\n",
           label, known->pval, known->modifiers[0],
           real->effect && known->effect == real->effect,
           known->el_info[ELEM_ACID].flags, (size_t)real->note, note ? note : "");
}

static void report_refresh_event(game_event_type event, game_event_data *data, void *user)
{
    unsigned *sequence = user;
    printf("knowledge-case refresh-event-%02u ", (*sequence)++);
    switch (event) {
    case EVENT_MAP:
        printf("map %d %d\n", data->point.x, data->point.y);
        break;
    case EVENT_MESSAGE:
        printf("message %s\n", data->message.msg);
        break;
    case EVENT_INVENTORY:
        puts("inventory");
        break;
    case EVENT_EQUIPMENT:
        puts("equipment");
        break;
    default:
        abort();
    }
}

static void refresh_knowledge(void)
{
    static struct angband_constants limits = {
        .pack_size = 2, .ordinary_kind_max = 9, .store_max = 2, .curse_max = 3,
        .property_max = OF_MAX - 1 + OBJ_MOD_MAX,
    };
    struct effect effect = { 0 };
    struct flavor shared_flavor = { .text = "ash gray" };
    struct object_kind kinds[10] = { 0 };
    char *ring_names[] = { "Bank", "Pillar", "Clip", "Latch", "Jar", "Vial", "Thread" };
    for (int i = 1; i <= 7; ++i) {
        kinds[i] = (struct object_kind) {
            .kidx = i, .tval = TV_RING, .name = ring_names[i - 1],
            .flavor = &shared_flavor,
        };
    }
    kinds[8] = (struct object_kind) { .kidx = 8, .tval = TV_FLASK };
    kinds[9] = (struct object_kind) { .kidx = 9 };

    quarks_init();
    quark_t lo = quark_add("lo");
    quark_t hi = quark_add("hi");
    quark_t gear_note = quark_add("gear");
    kinds[4].note_aware = quark_add("stow");
    messages_init();

    struct refresh_item floor_first, arena_only, floor_second;
    init_refresh_item(&floor_first, &kinds[1], &effect, 11, true);
    init_refresh_item(&arena_only, &kinds[8], &effect, 22, false);
    init_refresh_item(&floor_second, &kinds[2], &effect, 33, true);
    floor_first.real.oidx = floor_first.known.oidx = 1;
    arena_only.real.oidx = arena_only.known.oidx = 2;
    floor_second.real.oidx = floor_second.known.oidx = 3;
    floor_first.real.note = lo;
    floor_second.real.note = hi;
    floor_second.real.next = &floor_first.real;
    floor_first.real.prev = &floor_second.real;
    floor_first.real.grid = floor_second.real.grid = loc(1, 1);

    struct square squares[3][5] = { 0 };
    squares[1][1].obj = &floor_second.real;
    struct object witnesses[] = {
        { .kind = &kinds[5], .oidx = 5, .grid = { .x = 2, .y = 1 } },
        { .kind = &kinds[6], .oidx = 6, .grid = { .x = 3, .y = 1 } },
        { .kind = &kinds[7], .oidx = 7, .grid = { .x = 4, .y = 1 } },
        { .kind = &kinds[9], .oidx = 8, .grid = { .x = 4, .y = 2 } },
    };
    for (size_t i = 0; i < N_ELEMENTS(witnesses); ++i) {
        struct loc grid = witnesses[i].grid;
        squares[grid.y][grid.x].obj = &witnesses[i];
    }
    struct square *rows[] = { squares[0], squares[1], squares[2] };
    struct object *objects[] = {
        NULL, &floor_first.real, &arena_only.real, &floor_second.real, NULL,
        &witnesses[0], &witnesses[1], &witnesses[2], &witnesses[3],
    };
    struct chunk active = {
        .width = 5, .height = 3, .squares = rows,
        .objects = objects, .obj_max = N_ELEMENTS(objects),
    };
    struct chunk remembered = { .width = 5, .height = 3 };

    struct refresh_item gear_first, gear_tail;
    init_refresh_item(&gear_first, &kinds[3], &effect, 41, true);
    init_refresh_item(&gear_tail, &kinds[4], &effect, 42, false);
    gear_first.real.next = &gear_tail.real;
    gear_tail.real.prev = &gear_first.real;
    gear_first.real.note = gear_note;
    struct object *pack[] = { &gear_first.real, &gear_tail.real };
    struct player_upkeep upkeep = { .inven = pack };
    struct curse_data learned_curses[3] = { 0 };
    struct object learned = { .modifiers = { 1 }, .curses = learned_curses };
    struct player actor = {
        .cave = &remembered, .grid = { .x = 1, .y = 1 }, .gear = &gear_first.real,
        .obj_k = &learned, .upkeep = &upkeep,
    };

    struct refresh_item stock_first, stock_tail, stock_next_store;
    init_refresh_item(&stock_first, &kinds[5], &effect, 51, false);
    init_refresh_item(&stock_tail, &kinds[6], &effect, 52, false);
    init_refresh_item(&stock_next_store, &kinds[7], &effect, 53, false);
    stock_first.real.next = &stock_tail.real;
    stock_tail.real.prev = &stock_first.real;
    struct store stock_at[] = { { .stock = &stock_first.real }, { .stock = &stock_next_store.real } };

    struct refresh_item curse_first, curse_second, skipped;
    init_refresh_item(&curse_first, &kinds[9], &effect, 61, false);
    init_refresh_item(&curse_second, &kinds[9], &effect, 62, true);
    init_refresh_item(&skipped, &kinds[9], &effect, 90, false);
    curse_first.real.sval = curse_first.known.sval = 42;
    struct curse curse_records[] = {
        { .obj = &skipped.real },
        { .name = "first template", .obj = &curse_first.real },
        { .name = "second template", .obj = &curse_second.real },
    };

    z_info = &limits;
    player = &actor;
    cave = &active;
    stores = stock_at;
    curses = curse_records;
    set_fixture_rune_properties();
    rune_module.init();
    rune_set_note(first_rune(RUNE_VAR_MOD), "+rune");

    unsigned sequence = 0;
    const game_event_type observed[] = { EVENT_MAP, EVENT_MESSAGE, EVENT_INVENTORY, EVENT_EQUIPMENT };
    for (size_t i = 0; i < N_ELEMENTS(observed); ++i) {
        event_add_handler(observed[i], report_refresh_event, &sequence);
    }
    update_player_object_knowledge(&actor);

    report_refreshed("floor-first", &floor_first);
    report_refreshed("arena-only", &arena_only);
    report_refreshed("floor-second", &floor_second);
    report_refreshed("gear-first", &gear_first);
    report_refreshed("gear-tail", &gear_tail);
    report_refreshed("stock-first", &stock_first);
    report_refreshed("stock-tail", &stock_tail);
    report_refreshed("stock-next-store", &stock_next_store);
    report_refreshed("curse-zero", &curse_first);
    report_refreshed("curse-next", &curse_second);
    report("refresh-curse-record-zero-skipped", skipped.known.pval == 0);

    for (size_t i = 0; i < N_ELEMENTS(observed); ++i) {
        event_remove_handler(observed[i], report_refresh_event, &sequence);
    }
    rune_module.cleanup();
    messages_free();
    quarks_free();
    player = NULL;
    cave = NULL;
    stores = NULL;
    curses = NULL;
}

static void store_membership(void)
{
    struct object first = { 0 }, tail = { 0 }, unlinked = { 0 }, known = { 0 };
    struct object home = { 0 }, second = { 0 }, outsider = { 0 };
    struct angband_constants limits = { .store_max = 3 };
    struct store stock[] = {
        { .feat = FEAT_STORE_GENERAL, .stock = &first, .stock_k = &known },
        { .feat = FEAT_HOME, .stock = &home },
        { .feat = FEAT_STORE_ARMOR, .stock = &second },
    };
    first.next = &tail;
    tail.prev = &first;
    z_info = &limits;
    stores = stock;
    report("store-linked-head", object_is_in_store(&first));
    report("store-linked-tail", object_is_in_store(&tail));
    report("store-unlinked-slot", object_is_in_store(&unlinked));
    report("store-known-slot", object_is_in_store(&known));
    report("store-home-slot", object_is_in_store(&home));
    report("store-second-shop", object_is_in_store(&second));
    report("store-equal-outside", object_is_in_store(&outsider));
    report("store-no-object", object_is_in_store(NULL));
    stores = NULL;
}

static struct object discovery_record(struct object_kind *kind, uint16_t id,
        struct artifact *artifact)
{
    return (struct object) {
        .oidx = id, .artifact = artifact, .kind = kind, .tval = TV_LIGHT, .sval = 1,
        .number = 1, .weight = 12, .pval = 17, .to_d = 7, .effect = kind->effect,
    };
}

static void report_discovery(const char *label, const struct player *p,
        const struct object *known)
{
    const struct history_info *entry = &p->hist.entries[p->hist.next - 1];
    printf("knowledge-case %s %u %u %u %u %u %d %d %d %d %d %d %zu %u %d %d %d %" PRIu32 " %d\n",
        label, (unsigned)known->oidx, (unsigned)known->kind->kidx,
        known->artifact ? (unsigned)known->artifact->aidx : 0u,
        (unsigned)known->notice, (unsigned)known->number, known->weight,
        known->pval, known->to_d, known->grid.x, known->grid.y, known->effect != NULL,
        p->hist.next, (unsigned)entry->a_idx, entry->dlev, entry->clev, entry->turn,
        Rand_value, hist_has(entry->type, HIST_ARTIFACT_KNOWN));
    if (messages_num() != 0) abort();
}

static void discover_objects(void)
{
    struct angband_constants limits = {
        .ordinary_kind_max = 2, .k_max = 2, .a_max = 3, .curse_max = 2,
    };
    struct object_base base = { 0 };
    struct effect effect = { 0 };
    struct object_kind kinds[] = {
        { 0 },
        { .kidx = 1, .tval = TV_LIGHT, .sval = 1, .name = "& Test lamp~",
          .base = &base, .effect = &effect, .aware = true },
    };
    int artifact_curses[] = { 0, 9 };
    struct artifact artifacts[] = {
        { 0 },
        { .aidx = 1, .name = "Quartz token", .tval = TV_LIGHT, .sval = 1,
          .curses = artifact_curses },
        { .aidx = 2, .name = "Linen token", .tval = TV_LIGHT, .sval = 1,
          .curses = artifact_curses },
    };
    struct object curse_object = { .time = { .base = 20, .dice = 1, .sides = 4 } };
    struct curse curse_templates[] = { { 0 }, { .obj = &curse_object } };
    struct object learned = { .to_d = 1 };
    struct object worn = discovery_record(&kinds[1], 0, &artifacts[1]);
    struct object known_worn = {
        .kind = &kinds[1], .tval = TV_LIGHT, .sval = 1, .number = 1,
        .weight = 12, .notice = OBJ_NOTICE_WORN,
    };
    struct player actor = {
        .depth = 7, .lev = 12, .total_energy = 1299, .gear = &worn,
        .gear_k = &known_worn, .obj_k = &learned,
    };

    z_info = &limits;
    k_info = kinds;
    a_info = artifacts;
    curses = curse_templates;
    player = &actor;
    messages_init();
    worn.known = &known_worn;

    Rand_quick = true;
    Rand_value = 7693;
    object_touch(&actor, &worn);
    report_discovery("touch-new-artifact", &actor, &known_worn);
    actor.depth = 16;
    actor.lev = 22;
    actor.total_energy = 2569;
    Rand_value = 411;
    object_touch(&actor, &worn);
    report_discovery("touch-repeat", &actor, &known_worn);

    struct object held_artifact = discovery_record(&kinds[1], 2, &artifacts[2]);
    struct object held_old = discovery_record(&kinds[1], 3, NULL);
    struct object before = { .oidx = 4, .grid = { .x = 1, .y = 1 } };
    struct object after = { .oidx = 5, .grid = { .x = 1, .y = 1 } };
    struct object known_old = {
        .artifact = &artifacts[1], .oidx = 3, .grid = { .x = 1, .y = 1 },
        .number = 1, .notice = OBJ_NOTICE_WORN, .prev = &before, .next = &after,
    };
    struct square squares[3][3] = { 0 };
    struct square *rows[] = { squares[0], squares[1], squares[2] };
    struct object *objects[] = { NULL, NULL, &held_artifact, &held_old, NULL, NULL };
    struct object *memories[] = { NULL, NULL, NULL, &known_old, &before, &after };
    struct chunk active = { .width = 3, .height = 3, .objects = objects, .obj_max = 6 };
    struct chunk remembered = {
        .width = 3, .height = 3, .squares = rows, .objects = memories, .obj_max = 6,
    };
    cave = &active;
    actor.cave = &remembered;
    held_artifact.held_m_idx = 1;
    held_old.known = &known_old;
    held_old.held_m_idx = 1;
    held_old.number = 5;
    held_old.pval = 33;
    held_old.to_d = 9;
    before.next = &known_old;
    after.prev = &known_old;
    squares[1][1].obj = &before;

    Rand_value = 7693;
    object_grab(&actor, &held_artifact);
    report_discovery("grab-new-artifact", &actor, memories[2]);
    if (held_artifact.known != memories[2]) abort();

    Rand_value = 269;
    object_grab(&actor, &held_old);
    report_discovery("grab-old-floor", &actor, &known_old);
    object_grab(&actor, &held_old);
    report_discovery("grab-old-repeat", &actor, &known_old);
    report("grab-old-pile-links", squares[1][1].obj == &before && before.next == &after &&
        after.prev == &before && !known_old.prev && !known_old.next);

    object_free(memories[2]);
    history_clear(&actor);
    messages_free();
    player = NULL;
    cave = NULL;
    curses = NULL;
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
    rune_matching();
    ego_knowledge();
    project_knowledge();
    propagate_flavor_awareness();
    if (!apply_knowledge()) return 1;
    refresh_knowledge();
    store_membership();
    discover_objects();
    return 0;
}
