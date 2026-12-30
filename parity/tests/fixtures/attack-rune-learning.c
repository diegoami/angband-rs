#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "obj-curse.h"
#include "obj-gear.h"
#include "obj-knowledge.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "obj-tval.h"
#include "obj-util.h"
#include "player-birth.h"
#include "player-util.h"
#include "z-rand.h"

enum { WEAPON, BOW, BODY, BACK, AMMO, DETACHED, ITEM_COUNT };

static struct object *make_item(int tval, const char *name, const char *slot,
        bool carried)
{
    struct object_kind *kind = lookup_kind(tval, lookup_sval(tval, name));
    struct object *item = object_new();
    if (!kind) abort();
    object_prep(item, kind, 0, MAXIMISE);
    item->known = object_new();
    object_set_base_known(player, item);
    item->known->notice |= OBJ_NOTICE_ASSESSED;
    if (carried) gear_insert_end(player, item);
    if (slot) player->body.slots[slot_by_name(player, slot)].obj = item;
    return item;
}

static bool apply_setup(struct object *items[ITEM_COUNT], const char *setup,
        const int curses_indices[3])
{
    static const char *const names[ITEM_COUNT] = {
        "weapon", "bow", "body", "back", "ammo", "detached"
    };
    char copy[256], *field, *next;
    if (!strcmp(setup, "-")) return true;
    my_strcpy(copy, setup, sizeof(copy));
    for (field = strtok_r(copy, ";", &next); field; field = strtok_r(NULL, ";", &next)) {
        char name[16], curses[8];
        int hit, damage, target;
        const char *curse;
        if (sscanf(field, "%15[^:]:%d:%d:%7s", name, &hit, &damage, curses) != 4) {
            return false;
        }
        for (target = 0; target < ITEM_COUNT && strcmp(name, names[target]); ++target) { }
        if (target == ITEM_COUNT) return false;
        items[target]->to_h = hit;
        items[target]->to_d = damage;
        if (!strcmp(curses, "-")) continue;
        for (curse = curses; *curse; ++curse) {
            int i = *curse == 'e' ? 0 : *curse == 'i' ? 1 : *curse == 'a' ? 2 : -1;
            if (i < 0 || !append_object_curse(items[target], curses_indices[i], 11 + i)) {
                return false;
            }
        }
    }
    return true;
}

static void write_known(const struct object *known, const int curses_indices[3])
{
    int i;
    printf("\t%d,%d", known->to_h, known->to_d);
    for (i = 0; i < 3; ++i) {
        printf(",%d", known->curses ? known->curses[curses_indices[i]].power : 0);
    }
}

int main(int argc, char **argv)
{
    struct object *items[ITEM_COUNT], *item;
    int curses_indices[3], i;
    uint16_t count, age;
    if (argc != 6) return 1;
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

    for (item = player->gear; item; item = item->next) {
        item->to_h = item->known->to_h = tval_is_body_armor(item) ? item->kind->to_h.base : 0;
        item->to_d = item->known->to_d = 0;
    }
    items[WEAPON] = equipped_item_by_slot_name(player, "weapon");
    if (!items[WEAPON]) return 3;
    items[BOW] = make_item(TV_BOW, "Short Bow", "shooting", true);
    items[BODY] = make_item(TV_HARD_ARMOR, "Chain Mail", "body", true);
    items[BACK] = make_item(TV_CLOAK, "Cloak", "back", true);
    items[AMMO] = make_item(TV_ARROW, "Arrow", NULL, true);
    items[DETACHED] = make_item(TV_ARROW, "Arrow", NULL, false);

    curses_indices[0] = lookup_curse("enveloping");
    curses_indices[1] = lookup_curse("irritation");
    curses_indices[2] = lookup_curse("air swing");
    for (i = 0; i < 3; ++i) if (curses_indices[i] < 1) return 4;
    player->obj_k->to_h = strchr(argv[3], 'h') != NULL;
    player->obj_k->to_d = strchr(argv[3], 'd') != NULL;
    player->obj_k->curses[curses_indices[0]].power = strchr(argv[3], 'e') != NULL;
    if (strcmp(argv[4], "-")) player->shape = lookup_player_shape(argv[4]);
    if (!apply_setup(items, argv[5], curses_indices)) return 5;

    player->upkeep->redraw = 0;
    player->upkeep->update = 0;
    player->upkeep->notice = 0;
    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init(0x6712U);
    Rand_quick = false;
    if (!strcmp(argv[2], "listed")) missile_learn_on_ranged_attack(player, items[AMMO]);
    else if (!strcmp(argv[2], "launcher")) missile_learn_on_ranged_attack(player, items[BOW]);
    else if (!strcmp(argv[2], "detached")) missile_learn_on_ranged_attack(player, items[DETACHED]);
    else if (!strcmp(argv[2], "ranged")) equip_learn_on_ranged_attack(player);
    else if (!strcmp(argv[2], "melee")) equip_learn_on_melee_attack(player);
    else return 6;

    write_known(player->obj_k, curses_indices);
    for (i = 0; i < ITEM_COUNT; ++i) write_known(items[i]->known, curses_indices);
    count = messages_num();
    printf("\t%u\t%u\t%u\t%d\t%u", player->upkeep->update, player->upkeep->redraw,
        player->upkeep->notice, randint0(100000), (unsigned)count);
    for (age = 0; age < count; ++age) {
        printf("\t%u:%u:%s", message_type(age), message_count(age), message_str(age));
    }
    putchar('\n');
    object_free(items[DETACHED]->known);
    object_free(items[DETACHED]);
    cleanup_angband();
    return 0;
}
