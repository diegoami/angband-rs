#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "mon-lore.h"
#include "mon-timed.h"
#include "mon-util.h"
#include "obj-gear.h"
#include "obj-knowledge.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "obj-slays.h"
#include "obj-util.h"
#include "player-attack.h"
#include "player-birth.h"
#include "project.h"
#include "z-rand.h"
#include "z-virt.h"

enum profile {
    PERCENT = 1, FLOOR = 2, THROW = 4, FLASK = 8, NO_EXPLOSION = 16,
    UNSEEN = 32, CAMOUFLAGE = 64, LOW_HIT = 128, CRITICAL = 256,
    NO_MODIFIERS = 512, FIRE_HOUND = 1024, KNOWN = 2048, PLAIN = 4096, DEBUFF = 8192,
    SLAY_MISSILE = 16384,
};

static const struct loc origin = { .x = 1, .y = 1 };
static const struct loc aim = { .x = 8, .y = 4 };
static char events[2048];

static void observe_event(game_event_type event, game_event_data *data, void *user)
{
    (void)user;
    char field[256];
    switch (event) {
        case EVENT_MESSAGE: strnfmt(field, sizeof(field), "%d:%s", data->message.type, data->message.msg); break;
        case EVENT_INVENTORY: my_strcpy(field, "I", sizeof(field)); break;
        case EVENT_EQUIPMENT: my_strcpy(field, "E", sizeof(field)); break;
        default: abort();
    }
    if (events[0]) my_strcat(events, ";", sizeof(events));
    if (my_strcat(events, field, sizeof(events)) >= sizeof(events)) abort();
}

static int brand_index(const char *code)
{
    for (int i = 1; i < z_info->brand_max; ++i) if (streq(brands[i].code, code)) return i;
    abort();
}

static int slay_index(const char *code)
{
    for (int i = 1; i < z_info->slay_max; ++i) if (streq(slays[i].code, code)) return i;
    abort();
}

static void set_modifiers(struct object *item, const char *brand, const char *slay)
{
    if (!item->brands) item->brands = mem_zalloc(z_info->brand_max * sizeof(bool));
    if (!item->slays) item->slays = mem_zalloc(z_info->slay_max * sizeof(bool));
    item->brands[brand_index(brand)] = true;
    item->slays[slay_index(slay)] = true;
}

static struct object *make_item(int tval, const char *name)
{
    struct object_kind *kind = lookup_kind(tval, lookup_sval(tval, name));
    if (!kind) abort();
    struct object *item = object_new();
    object_prep(item, kind, 0, MAXIMISE);
    item->known = object_new();
    object_set_base_known(player, item);
    item->known->notice |= OBJ_NOTICE_ASSESSED;
    return item;
}

static void place_floor_item(struct object *item)
{
    item->grid = item->known->grid = origin;
    list_object(cave, item);
    list_object(player->cave, item->known);
    if (item->oidx != item->known->oidx) abort();
    square_set_obj(cave, origin, item);
    square_set_obj(player->cave, origin, item->known);
}

static void emit_known(const struct object *known)
{
    printf("\t%d,%d:", known->to_h, known->to_d);
    for (int i = 0; i < z_info->brand_max; ++i) putchar(known->brands && known->brands[i] ? '1' : '0');
    putchar('/');
    for (int i = 0; i < z_info->slay_max; ++i) putchar(known->slays && known->slays[i] ? '1' : '0');
}

int main(int argc, char **argv)
{
    if (argc != 4) return 1;
    unsigned profile = (unsigned)strtoul(argv[2], NULL, 10);
    uint32_t seed = (uint32_t)strtoul(argv[3], NULL, 10);
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();
    player_init(player);
    character_generated = false;
    options_init_defaults(&player->opts);
    player->opts.opt[OPT_birth_randarts] = false;
    player->opts.opt[OPT_birth_start_kit] = true;
    player->opts.opt[OPT_birth_know_runes] = false;
    player->opts.opt[OPT_birth_know_flavors] = false;
    Rand_state_init(17);
    Rand_quick = false;
    if (!player_make_simple(NULL, NULL, "M6Fixture")) return 2;

    cave = cave_new(7, 12);
    player->cave = cave_new(7, 12);
    player->grid = origin;
    for (int y = 1; y < 6; ++y) {
        for (int x = 1; x < 11; ++x) {
            square_set_feat(cave, loc(x, y), FEAT_FLOOR);
            square_set_feat(player->cave, loc(x, y), FEAT_FLOOR);
        }
    }
    player->lev = 25;
    player->state.to_h = profile & CRITICAL ? 2600 : 18;
    player->state.to_d = 8;
    player->state.skills[SKILL_TO_HIT_BOW] = profile & LOW_HIT ? -300 : 120;
    player->state.skills[SKILL_TO_HIT_THROW] = profile & LOW_HIT ? -300 : 140;
    player->state.ammo_mult = 3;
    player->opts.opt[OPT_birth_percent_damage] = (profile & PERCENT) != 0;
    player->upkeep->redraw = 0x80;
    player->upkeep->notice = 0;
    player->upkeep->update = 0;

    struct monster_race *race = lookup_monster(profile & FIRE_HOUND ? "fire hound" : "orc captain");
    if (!race) return 3;
    struct monster *mon = &cave->monsters[1];
    *mon = (struct monster) { .race = race, .midx = 1, .grid = aim };
    if (!(profile & UNSEEN)) mflag_on(mon->mflag, MFLAG_VISIBLE);
    if (profile & CAMOUFLAGE) mflag_on(mon->mflag, MFLAG_CAMOUFLAGE);
    if (profile & DEBUFF) mon->m_timed[MON_TMD_STUN] = 4;
    square_set_mon(cave, aim, 1);
    cave->mon_max = 2;
    cave->mon_cnt = 1;
    if (!projectable(cave, origin, aim, 0)) return 4;
    player->upkeep->monster_race = race;
    struct monster_lore *lore = get_lore(race);
    rf_on(lore->flags, RF_NEVER_MOVE);

    struct object *launcher = make_item(TV_BOW, "Short Bow");
    launcher->to_h = -3;
    launcher->to_d = 6;
    gear_insert_end(player, launcher);
    player->body.slots[slot_by_name(player, "shooting")].obj = launcher;

    struct object *missile;
    if (profile & FLASK) missile = make_item(TV_FLASK, "Flask of oil");
    else if ((profile & THROW) && !(profile & PLAIN)) missile = make_item(TV_SWORD, "Dagger");
    else missile = make_item(TV_ARROW, "Arrow");
    missile->to_h = 4;
    missile->to_d = 2;
    if (profile & NO_EXPLOSION) of_off(missile->flags, OF_EXPLODE);
    if (!(profile & NO_MODIFIERS)) {
        set_modifiers(launcher, "COLD_2", "ORC_3");
        if (profile & SLAY_MISSILE) set_modifiers(missile, "FIRE_2", "ORC_3");
        else set_modifiers(missile, "FIRE_3", "EVIL_2");
    }
    if (profile & FLOOR) place_floor_item(missile);
    else gear_insert_end(player, missile);

    player->obj_k->to_h = player->obj_k->to_d = (profile & KNOWN) != 0;
    if (profile & KNOWN) {
        set_modifiers(player->obj_k, "FIRE_2", "EVIL_2");
        set_modifiers(player->obj_k, "FIRE_3", "ORC_3");
    }

    const game_event_type observed[] = { EVENT_MESSAGE, EVENT_INVENTORY, EVENT_EQUIPMENT };
    for (size_t i = 0; i < N_ELEMENTS(observed); ++i) event_add_handler(observed[i], observe_event, NULL);
    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init(seed);
    Rand_quick = false;
    struct attack_result result = profile & THROW
        ? make_ranged_throw(player, missile, aim) : make_ranged_shot(player, missile, aim);
    int next_first = randint0(100000);
    int next_second = randint0(100000);

    printf("%d,%d,%u:%s", result.success, result.dmg, result.msg_type, result.hit_verb);
    emit_known(player->obj_k);
    emit_known(launcher->known);
    emit_known(missile->known);
    putchar('\t');
    for (size_t i = 0; i < RF_SIZE; ++i) printf("%02x", (unsigned)lore->flags[i]);
    printf("\t%u\t%u\t%u\t%d,%d\t", player->upkeep->redraw, player->upkeep->notice,
        player->upkeep->update, next_first, next_second);
    uint16_t count = messages_num();
    if (!count) putchar('-');
    for (uint16_t age = 0; age < count; ++age) {
        printf("%s%u:%u:%s", age ? ";" : "", message_type(age), message_count(age), message_str(age));
    }
    printf("\t%s\n", events[0] ? events : "-");

    mem_free(result.hit_verb);
    for (size_t i = 0; i < N_ELEMENTS(observed); ++i) event_remove_handler(observed[i], observe_event, NULL);
    cleanup_angband();
    return 0;
}
