/* Exercise pinned ordering and inventory rebuild with synthetic gear. */
#include <stdio.h>

#include "angband.h"
#include "game-event.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "obj-gear.h"
#include "obj-pile.h"
#include "object.h"
#include "player-calcs.h"
#include "player.h"
#include "z-quark.h"

enum kind_index {
    ARROW, BOLT, LIGHT, FLASK, CHEAP_FOOD, PRICEY_FOOD, AWARE_POTION,
    UNAWARE_POTION, READABLE_BOOK, OTHER_BOOK, WAND
};

static struct object_kind kinds[] = {
    [ARROW] = { .tval = TV_ARROW, .sval = 1, .aware = true },
    [BOLT] = { .tval = TV_BOLT, .sval = 1, .aware = true },
    [LIGHT] = { .tval = TV_LIGHT, .sval = 1, .aware = true },
    [FLASK] = { .tval = TV_FLASK, .sval = 1, .cost = 5, .aware = true },
    [CHEAP_FOOD] = { .tval = TV_FOOD, .sval = 1, .cost = 5, .aware = true },
    [PRICEY_FOOD] = { .tval = TV_FOOD, .sval = 1, .cost = 30, .aware = true },
    [AWARE_POTION] = { .tval = TV_POTION, .sval = 2, .cost = 5, .aware = true },
    [UNAWARE_POTION] = { .tval = TV_POTION, .sval = 1, .cost = 5 },
    [READABLE_BOOK] = { .tval = TV_MAGIC_BOOK, .sval = 1, .cost = 5, .aware = true },
    [OTHER_BOOK] = { .tval = TV_OTHER_BOOK, .sval = 1, .cost = 5, .aware = true },
    [WAND] = { .tval = TV_WAND, .sval = 1, .cost = 10, .aware = true },
};

static struct obj_property properties[OF_MAX - 1 + OBJ_MOD_MAX];
static struct class_book book = { .tval = TV_MAGIC_BOOK, .sval = 1 };
static struct player_class actor_class = { .magic = { .num_books = 1, .books = &book } };

struct pair {
    struct object real;
    struct object known;
};

struct fixture {
    struct angband_constants constants;
    struct player actor;
    struct player_upkeep upkeep;
    struct equip_slot body[2];
    struct pair gear[7];
    size_t gear_count;
    struct object *old_pack[8];
    struct object *old_quiver[3];
    char notices[2][80];
    size_t notice_count;
};

static void init_pair(struct pair *pair, enum kind_index index, int tag, int number)
{
    struct object_kind *kind = &kinds[index];
    pair->known = (struct object) {
        .kind = kind, .tval = kind->tval, .sval = kind->sval, .number = number,
        .origin_depth = tag,
    };
    pair->real = pair->known;
    pair->real.known = &pair->known;
}

static struct object *append(struct fixture *fixture, enum kind_index kind, int tag, int number)
{
    struct pair *pair = &fixture->gear[fixture->gear_count++];
    init_pair(pair, kind, tag, number);
    gear_insert_end(&fixture->actor, &pair->real);
    return &pair->real;
}

static void init_fixture(struct fixture *fixture, int pack, int quiver, int capacity)
{
    *fixture = (struct fixture){ 0 };
    fixture->constants = (struct angband_constants) {
        .pack_size = pack, .quiver_size = quiver, .quiver_slot_size = capacity,
        .thrown_quiver_mult = 2, .property_max = N_ELEMENTS(properties),
    };
    fixture->body[0] = (struct equip_slot){ .type = EQUIP_LIGHT, .name = "light" };
    fixture->body[1] = (struct equip_slot){ .type = EQUIP_BOW, .name = "shooting" };
    fixture->upkeep.inven = fixture->old_pack;
    fixture->upkeep.quiver = fixture->old_quiver;
    fixture->actor = (struct player) {
        .class = &actor_class, .body = { .slots = fixture->body, .count = 2 },
        .upkeep = &fixture->upkeep, .state = { .ammo_tval = TV_ARROW },
    };
    z_info = &fixture->constants;
    player = &fixture->actor;
    character_dungeon = false;
}

static void check_ordering(void)
{
    struct fixture fixture;
    init_fixture(&fixture, 1, 1, 4);
    struct pair arrow, bolt, stored, readable, aware, unaware, cheap, pricey;
    struct pair torch, full_torch, known_pricey, known_cheap;
    init_pair(&arrow, ARROW, 0, 1);
    init_pair(&bolt, BOLT, 0, 1);
    init_pair(&stored, OTHER_BOOK, 0, 1);
    init_pair(&readable, READABLE_BOOK, 0, 1);
    init_pair(&aware, AWARE_POTION, 0, 1);
    init_pair(&unaware, UNAWARE_POTION, 0, 1);
    init_pair(&cheap, CHEAP_FOOD, 0, 1);
    init_pair(&pricey, PRICEY_FOOD, 0, 1);
    init_pair(&torch, LIGHT, 0, 1);
    init_pair(&full_torch, LIGHT, 0, 1);
    torch.real.pval = 2;
    full_torch.real.pval = 3;
    init_pair(&known_pricey, ARROW, 0, 1);
    known_pricey.known.to_d = 20;
    init_pair(&known_cheap, ARROW, 0, 1);
    known_cheap.real.to_d = 20;

    const struct {
        const char *label;
        struct object *orig;
        struct object *new;
        bool store;
    } cases[] = {
        { "empty", NULL, NULL, false },
        { "first", NULL, &arrow.real, false },
        { "missing-new", &arrow.real, NULL, false },
        { "readable", &stored.real, &readable.real, false },
        { "store-type", &stored.real, &readable.real, true },
        { "usable", &bolt.real, &arrow.real, false },
        { "store-usable", &bolt.real, &arrow.real, true },
        { "aware", &unaware.real, &aware.real, false },
        { "unaware", &aware.real, &unaware.real, false },
        { "store-sval", &aware.real, &unaware.real, true },
        { "fuel", &torch.real, &full_torch.real, false },
        { "store-fuel-tie", &torch.real, &full_torch.real, true },
        { "price", &cheap.real, &pricey.real, false },
        { "ammo-known-price", &known_pricey.real, &known_cheap.real, false },
        { "ammo-known-price-reverse", &known_cheap.real, &known_pricey.real, false },
        { "stable-tie", &arrow.real, &arrow.real, false },
    };
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
        printf("inventory-case %s %d\n", cases[i].label,
               earlier_object(cases[i].orig, cases[i].new, cases[i].store));
    }
}

static void record_reorder(game_event_type event, game_event_data *data, void *user)
{
    (void)event;
    struct fixture *fixture = user;
    if (fixture->notice_count >= N_ELEMENTS(fixture->notices)) abort();
    snprintf(fixture->notices[fixture->notice_count], sizeof(fixture->notices[0]),
             "%s", data->message.msg);
    ++fixture->notice_count;
}

static int position(const struct player *p, const struct object *item)
{
    if (!item) return 0;
    int index = 1;
    for (const struct object *obj = p->gear; obj; obj = obj->next, ++index) {
        if (obj == item) return index;
    }
    abort();
}

static void report_slots(const struct player *p, struct object **slots, int count)
{
    for (int i = 0; i < count; ++i) {
        printf("%s%d", i ? "," : "", position(p, slots[i]));
    }
    putchar('|');
}

static void rebuild(const char *label, struct fixture *fixture)
{
    struct player *p = &fixture->actor;
    fixture->notice_count = 0;
    messages_init();
    event_add_handler(EVENT_MESSAGE, record_reorder, fixture);
    calc_inventory(p);
    printf("inventory-case %s %d %d |", label, p->upkeep->quiver_cnt, p->upkeep->inven_cnt);
    report_slots(p, p->upkeep->quiver, z_info->quiver_size);
    report_slots(p, p->upkeep->inven, z_info->pack_size + 1);
    const struct object *prev = NULL;
    const struct object *known_prev = NULL;
    const struct object *known = p->gear_k;
    for (const struct object *obj = p->gear; obj; obj = obj->next) {
        if (!known || obj->known != known || obj->prev != prev ||
            known->prev != known_prev || obj->number != known->number ||
            obj->origin_depth != known->origin_depth) abort();
        printf("%s%d:%d:%d", prev ? "," : "", obj->origin_depth, obj->number, known->number);
        prev = obj;
        known_prev = known;
        known = known->next;
    }
    if (known || messages_num() != fixture->notice_count) abort();
    putchar('|');
    for (size_t i = 0; i < fixture->notice_count; ++i) {
        printf("%s%s", i ? "|" : "", fixture->notices[i]);
    }
    puts("|");
    event_remove_handler(EVENT_MESSAGE, record_reorder, fixture);
    messages_free();
}

static void cleanup_fixture(struct fixture *fixture)
{
    struct object *obj = fixture->actor.gear;
    while (obj) {
        struct object *next = obj->next;
        bool original = false;
        for (size_t i = 0; i < fixture->gear_count; ++i) {
            if (obj == &fixture->gear[i].real) original = true;
        }
        if (!original) {
            object_free(obj->known);
            object_free(obj);
        }
        obj = next;
    }
    player = NULL;
    z_info = NULL;
}

static void mixed(void)
{
    struct fixture fixture;
    init_fixture(&fixture, 7, 3, 5);
    fixture.body[0].obj = append(&fixture, LIGHT, 1, 1);
    struct object *thrown = append(&fixture, FLASK, 2, 4);
    thrown->note = quark_add("@v1");
    of_on(thrown->flags, OF_THROWING);
    append(&fixture, ARROW, 3, 8);
    struct object *wanted = append(&fixture, ARROW, 4, 2);
    wanted->note = quark_add("@f1");
    wanted->known->to_d = 20;
    append(&fixture, ARROW, 5, 2)->known->to_d = 20;
    append(&fixture, CHEAP_FOOD, 6, 1);
    append(&fixture, PRICEY_FOOD, 7, 1);
    rebuild("mixed", &fixture);
    cleanup_fixture(&fixture);
}

static void natural_budget(void)
{
    struct fixture fixture;
    init_fixture(&fixture, 2, 3, 4);
    append(&fixture, ARROW, 1, 9);
    append(&fixture, ARROW, 2, 9);
    rebuild("natural-budget", &fixture);
    cleanup_fixture(&fixture);
}

static void overflow(void)
{
    struct fixture fixture;
    init_fixture(&fixture, 1, 2, 4);
    append(&fixture, ARROW, 1, 8)->note = quark_add("@f1");
    append(&fixture, ARROW, 2, 7);
    append(&fixture, AWARE_POTION, 3, 1);
    rebuild("overflow", &fixture);
    cleanup_fixture(&fixture);
}

static void notifications(void)
{
    struct fixture fixture;
    init_fixture(&fixture, 2, 2, 6);
    character_dungeon = true;
    struct object *first = append(&fixture, ARROW, 1, 2);
    struct object *second = append(&fixture, ARROW, 2, 2);
    struct object *cheap = append(&fixture, CHEAP_FOOD, 3, 1);
    struct object *pricey = append(&fixture, PRICEY_FOOD, 4, 1);
    fixture.upkeep.quiver[0] = second;
    fixture.upkeep.quiver[1] = first;
    fixture.upkeep.inven[0] = cheap;
    fixture.upkeep.inven[1] = pricey;
    fixture.upkeep.inven_cnt = 2;
    rebuild("reorder", &fixture);
    rebuild("stable", &fixture);
    fixture.upkeep.inven[0] = cheap;
    fixture.upkeep.inven[1] = pricey;
    fixture.upkeep.inven_cnt = 1;
    rebuild("count-change", &fixture);

    character_dungeon = false;
    fixture.upkeep.inven[0] = cheap;
    fixture.upkeep.inven[1] = pricey;
    fixture.upkeep.quiver[0] = second;
    fixture.upkeep.quiver[1] = first;
    rebuild("off-dungeon", &fixture);
    cleanup_fixture(&fixture);
}

static void equipped_previous(void)
{
    struct fixture fixture;
    init_fixture(&fixture, 1, 0, 6);
    character_dungeon = true;
    struct object *equipped = append(&fixture, LIGHT, 1, 1);
    append(&fixture, PRICEY_FOOD, 2, 1);
    fixture.body[0].obj = equipped;
    fixture.upkeep.inven[0] = equipped;
    fixture.upkeep.inven_cnt = 1;
    rebuild("now-equipped", &fixture);
    cleanup_fixture(&fixture);
}

int main(void)
{
    for (int i = 1; i < OF_MAX; ++i) {
        properties[i - 1].type = OBJ_PROPERTY_FLAG;
        properties[i - 1].index = i;
    }
    for (int i = 0; i < OBJ_MOD_MAX; ++i) {
        properties[OF_MAX - 1 + i].type = OBJ_PROPERTY_MOD;
        properties[OF_MAX - 1 + i].index = i;
    }
    obj_properties = properties;
    quarks_init();
    check_ordering();
    mixed();
    natural_budget();
    overflow();
    notifications();
    equipped_previous();
    quarks_free();
    return 0;
}
