#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "init.h"
#include "message.h"
#include "mon-lore.h"
#include "obj-knowledge.h"
#include "obj-properties.h"
#include "obj-slays.h"
#include "object.h"
#include "player.h"
#include "player-timed.h"
#include "project.h"
#include "z-quark.h"
#include "z-virt.h"

extern struct init_module rune_module;

enum { BRAND_COUNT = 7, SLAY_COUNT = 7 };

static struct brand brand_table[BRAND_COUNT] = {
    [1] = { .name = "fire", .resist_flag = RF_IM_FIRE, .vuln_flag = RF_HURT_FIRE },
    [2] = { .name = "frost", .resist_flag = RF_IM_COLD, .vuln_flag = RF_HURT_COLD },
    [3] = { .name = "fire", .resist_flag = RF_IM_FIRE, .vuln_flag = RF_HURT_FIRE },
    [4] = { .name = "acid", .resist_flag = RF_IM_ACID },
    [5] = { .name = "lightning", .resist_flag = RF_IM_ELEC },
    [6] = { .name = "force" },
};

static struct slay slay_table[SLAY_COUNT] = {
    [1] = { .name = "orcs", .race_flag = RF_ORC },
    [2] = { .name = "trolls", .race_flag = RF_TROLL },
    [3] = { .name = "dragons", .base = "fixture dragon" },
    [4] = { .name = "strong orc slay", .race_flag = RF_ORC },
    [5] = { .name = "undead", .race_flag = RF_UNDEAD },
    [6] = { .name = "evil", .race_flag = RF_EVIL },
};

enum attack { MELEE, UNARMED, LAUNCH_LISTED, LAUNCH_DETACHED, THROW_LISTED, THROW_DETACHED };
enum profile {
    SEEN = 1, TRACKED = 2, TIMED = 4, COLD_IMMUNE = 8, NOT_ORC = 16,
    KNOW_COLD_ORC = 32, ACID_IMMUNE = 64, KNOW_ACID = 128,
    NOT_DRAGON = 256, NOT_EVIL = 512, KNOW_EVIL = 1024, CAMOUFLAGED = 2048,
    REPEAT = 4096, COMPLETE_LORE = 8192, ELEC_IMMUNE = 16384, KNOW_ELEC = 32768,
};

struct scenario { const char *name; enum attack attack; unsigned profile; };

static const struct scenario scenarios[] = {
    { "melee-visible", MELEE, SEEN | TRACKED | TIMED },
    { "melee-invisible", MELEE, TRACKED | TIMED },
    { "unarmed-timed", UNARMED, SEEN | TRACKED | TIMED },
    { "unarmed-equipment-only", UNARMED, SEEN | TRACKED },
    { "unarmed-unknown-immune-timed", UNARMED, SEEN | TRACKED | TIMED | ELEC_IMMUNE },
    { "unarmed-known-immune-timed", UNARMED, SEEN | TRACKED | TIMED | ELEC_IMMUNE | KNOW_ELEC },
    { "melee-unknown-ineffective", MELEE, SEEN | TRACKED | COLD_IMMUNE | NOT_ORC },
    { "melee-known-ineffective", MELEE, SEEN | TRACKED | COLD_IMMUNE | NOT_ORC | KNOW_COLD_ORC },
    { "melee-untracked", MELEE, SEEN },
    { "melee-repeated", MELEE, SEEN | TRACKED | TIMED | REPEAT },
    { "launch-listed", LAUNCH_LISTED, SEEN | TRACKED | TIMED },
    { "launch-detached", LAUNCH_DETACHED, SEEN | TRACKED | TIMED },
    { "launch-invisible", LAUNCH_DETACHED, TRACKED | TIMED },
    { "throw-listed", THROW_LISTED, SEEN | TRACKED | TIMED },
    { "throw-detached", THROW_DETACHED, SEEN | TRACKED | TIMED },
    { "throw-unknown-ineffective", THROW_DETACHED, SEEN | TRACKED | ACID_IMMUNE | NOT_DRAGON },
    { "throw-known-immune", THROW_DETACHED, SEEN | TRACKED | ACID_IMMUNE | NOT_DRAGON | KNOW_ACID },
    { "throw-known-unaffected", THROW_LISTED, SEEN | TRACKED | NOT_EVIL | KNOW_EVIL },
    { "throw-camouflaged", THROW_LISTED, SEEN | TRACKED | CAMOUFLAGED },
    { "throw-complete-lore", THROW_LISTED, SEEN | TRACKED | COMPLETE_LORE },
};

enum equipment { WEAPON, OTHER_WEAPON, LAUNCHER, HELMET, FLOOR_ARROW, FLOOR_THROWN, DETACHED_ARROW, ITEM_COUNT };

struct item {
    struct object real;
    struct object known;
    struct object_kind kind;
    bool brands[BRAND_COUNT];
    bool slays[SLAY_COUNT];
};

static void init_item(struct item *item, int tval, int brand, int slay)
{
    item->kind = (struct object_kind) { .name = "fixture item", .kidx = 1, .tval = tval };
    item->brands[brand] = true;
    item->slays[slay] = true;
    item->real = (struct object) {
        .kind = &item->kind, .known = &item->known, .tval = tval,
        .brands = item->brands, .slays = item->slays, .number = 1,
    };
    item->known = (struct object) {
        .kind = &item->kind, .tval = tval, .notice = OBJ_NOTICE_ASSESSED, .number = 1,
    };
}

static void emit_flags(const bitflag *flags)
{
    for (size_t j = 0; j < RF_SIZE; ++j) printf("%02x", (unsigned)flags[j]);
}

static unsigned property_mask(const bool *properties, size_t count)
{
    unsigned mask = 0;
    if (properties) {
        for (size_t j = 0; j < count; ++j) if (properties[j]) mask |= 1U << j;
    }
    return mask;
}

static void emit_properties(const struct object *known)
{
    if (known->brands) printf("%02x", property_mask(known->brands, BRAND_COUNT));
    else putchar('-');
    putchar('/');
    if (known->slays) printf("%02x", property_mask(known->slays, SLAY_COUNT));
    else putchar('-');
}

static void observe_event(game_event_type event, game_event_data *data, void *user)
{
    bool *started = user;
    if (*started) putchar(';');
    *started = true;
    switch (event) {
        case EVENT_MESSAGE: printf("M%d:%s", data->message.type, data->message.msg); break;
        case EVENT_INVENTORY: putchar('I'); break;
        case EVENT_EQUIPMENT: putchar('E'); break;
        default: abort();
    }
}

static void learn_from_attack(enum attack attack, struct player *actor, struct item *items,
                              const struct monster *monster)
{
    switch (attack) {
        case MELEE: learn_brand_slay_from_melee(actor, &items[WEAPON].real, monster); break;
        case UNARMED: learn_brand_slay_from_melee(actor, NULL, monster); break;
        case LAUNCH_LISTED:
            learn_brand_slay_from_launch(actor, &items[FLOOR_ARROW].real, &items[LAUNCHER].real, monster);
            break;
        case LAUNCH_DETACHED:
            learn_brand_slay_from_launch(actor, &items[DETACHED_ARROW].real, &items[LAUNCHER].real, monster);
            break;
        case THROW_LISTED: learn_brand_slay_from_throw(actor, &items[FLOOR_THROWN].real, monster); break;
        case THROW_DETACHED: learn_brand_slay_from_throw(actor, &items[DETACHED_ARROW].real, monster); break;
    }
}

static void run(const struct scenario *scenario)
{
    const unsigned profile = scenario->profile;
    struct item items[ITEM_COUNT] = { 0 };
    init_item(&items[WEAPON], TV_SWORD, 3, 4);
    init_item(&items[OTHER_WEAPON], TV_SWORD, 4, 5);
    init_item(&items[LAUNCHER], TV_BOW, 5, 5);
    init_item(&items[HELMET], TV_HELM, 2, 2);
    init_item(&items[FLOOR_ARROW], TV_ARROW, 4, 3);
    init_item(&items[FLOOR_THROWN], TV_FLASK, 6, 6);
    init_item(&items[DETACHED_ARROW], TV_ARROW, 4, 3);

    struct equip_slot slots[4] = { 0 };
    for (size_t j = WEAPON; j <= HELMET; ++j) {
        slots[j].obj = &items[j].real;
        if (j < HELMET) {
            items[j].real.next = &items[j + 1].real;
            items[j + 1].real.prev = &items[j].real;
        }
    }

    struct square square = { 0 };
    struct square *rows[] = { &square };
    struct object *floor[] = { NULL, &items[FLOOR_ARROW].real, &items[FLOOR_THROWN].real };
    items[FLOOR_ARROW].real.oidx = items[FLOOR_ARROW].known.oidx = 1;
    items[FLOOR_THROWN].real.oidx = items[FLOOR_THROWN].known.oidx = 2;
    struct chunk active = { .height = 1, .width = 1, .squares = rows, .objects = floor, .obj_max = 3 };
    struct chunk remembered = { .height = 1, .width = 1 };
    cave = &active;

    struct monster_base dragon = { .name = "fixture dragon" };
    struct monster_base other = { .name = "fixture other" };
    struct monster_race race = { .ridx = 1, .base = profile & NOT_DRAGON ? &other : &dragon };
    if (!(profile & NOT_EVIL)) rf_on(race.flags, RF_EVIL);
    if (!(profile & COMPLETE_LORE)) {
        if (!(profile & NOT_ORC)) rf_on(race.flags, RF_ORC);
        rf_on(race.flags, RF_TROLL);
        rf_on(race.flags, RF_UNDEAD);
        rf_on(race.flags, RF_HURT_FIRE);
    }
    if (profile & COLD_IMMUNE) rf_on(race.flags, RF_IM_COLD);
    if (profile & ACID_IMMUNE) rf_on(race.flags, RF_IM_ACID);
    if (profile & ELEC_IMMUNE) rf_on(race.flags, RF_IM_ELEC);
    struct monster target = { .race = &race };
    if (profile & SEEN) mflag_on(target.mflag, MFLAG_VISIBLE);
    if (profile & CAMOUFLAGED) mflag_on(target.mflag, MFLAG_CAMOUFLAGE);
    struct monster_lore lore[2] = { 0 };
    rf_on(lore[1].flags, RF_NEVER_MOVE);
    if (profile & COMPLETE_LORE) lore[1].armour_known = lore[1].drop_known = lore[1].sleep_known = true;
    l_list = lore;

    bool learned_brands[BRAND_COUNT] = { 0 };
    bool learned_slays[SLAY_COUNT] = { 0 };
    if (profile & KNOW_COLD_ORC) learned_brands[2] = learned_slays[1] = learned_slays[4] = true;
    if (profile & KNOW_ACID) learned_brands[4] = true;
    if (profile & KNOW_ELEC) learned_brands[5] = true;
    if (profile & KNOW_EVIL) learned_slays[6] = true;
    struct object learned = { .brands = learned_brands, .slays = learned_slays };
    int16_t timed[TMD_MAX] = { 0 };
    if (profile & TIMED) timed[TMD_FAST] = 4;
    struct player_upkeep upkeep = { .monster_race = profile & TRACKED ? &race : NULL, .redraw = 0x80 };
    struct player actor = {
        .gear = &items[WEAPON].real, .timed = timed, .obj_k = &learned, .upkeep = &upkeep,
        .body = { .count = N_ELEMENTS(slots), .slots = slots }, .cave = &remembered,
    };
    player = &actor;
    messages_init();

    bool started = false;
    static const game_event_type events[] = { EVENT_MESSAGE, EVENT_INVENTORY, EVENT_EQUIPMENT };
    for (size_t j = 0; j < N_ELEMENTS(events); ++j) event_add_handler(events[j], observe_event, &started);
    printf("%s\t%d\t%u\t", scenario->name, scenario->attack, profile);
    learn_from_attack(scenario->attack, &actor, items, &target);
    if (profile & REPEAT) learn_from_attack(scenario->attack, &actor, items, &target);
    for (size_t j = 0; j < N_ELEMENTS(events); ++j) event_remove_handler(events[j], observe_event, &started);

    putchar('\t');
    emit_properties(&learned);
    putchar('\t');
    emit_flags(lore[1].flags);
    printf("\t%d\t%u\t%u", lore[1].all_known, upkeep.redraw, messages_num());
    for (size_t j = 0; j < N_ELEMENTS(items); ++j) {
        struct object *known = &items[j].known;
        putchar('\t');
        emit_properties(known);
        mem_free(known->brands);
        mem_free(known->slays);
    }
    putchar('\n');
    messages_free();
    player = NULL;
    cave = NULL;
    l_list = NULL;
}

int main(void)
{
    static struct angband_constants constants = {
        .brand_max = BRAND_COUNT, .slay_max = SLAY_COUNT, .ordinary_kind_max = 2,
        .property_max = OF_MAX - 1 + OBJ_MOD_MAX,
    };
    static struct obj_property properties[OF_MAX - 1 + OBJ_MOD_MAX];
    static struct projection elements[ELEM_HIGH_MAX];
    for (int j = 1; j < OF_MAX; ++j) {
        properties[j - 1].type = OBJ_PROPERTY_FLAG;
        properties[j - 1].index = j;
    }
    for (int j = 0; j < OBJ_MOD_MAX; ++j) {
        properties[OF_MAX - 1 + j].type = OBJ_PROPERTY_MOD;
        properties[OF_MAX - 1 + j].index = j;
    }
    z_info = &constants;
    brands = brand_table;
    slays = slay_table;
    obj_properties = properties;
    projections = elements;
    timed_effects[TMD_FAST].temp_brand = 5;
    timed_effects[TMD_FAST].temp_slay = 6;
    quarks_init();
    rune_module.init();

    puts("case\tattack\tprofile\tevents\tplayer\tlore\tall_known\tredraw\tmessages\tweapon\tother_weapon\tlauncher\thelmet\tfloor_arrow\tfloor_thrown\tdetached_arrow");
    for (size_t j = 0; j < N_ELEMENTS(scenarios); ++j) run(&scenarios[j]);

    rune_module.cleanup();
    quarks_free();
    return 0;
}
