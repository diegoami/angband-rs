#include "angband.h"
#include "init.h"
#include "game-world.h"
#include "message.h"
#include "object.h"
#include "obj-gear.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "player-birth.h"
#include "z-rand.h"

static struct object *add_equipment(int tval)
{
    for (int i = 1; i < z_info->k_max; ++i) {
        if (k_info[i].tval != tval || !k_info[i].name) continue;
        struct object *obj = object_new();
        object_prep(obj, &k_info[i], 0, MINIMISE);
        obj->known = object_new();
        obj->known->kind = obj->kind;
        inven_carry(player, obj, false, false);
        return obj;
    }
    quit("fixture equipment missing");
    return NULL;
}

static void configure_armour(struct object *obj, int ac, bool ignored)
{
    obj->ac = ac;
    obj->to_a = -2;
    obj->known->to_a = 5;
    obj->el_info[ELEM_ACID].flags = ignored ? EL_INFO_IGNORE : 0;
    obj->kind->aware = true;
    obj->kind->everseen = false;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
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
    state_i = 0;
    Rand_state_init(17);
    Rand_quick = false;
    if (!player_make_simple(NULL, NULL, "M6Fixture")) return 3;

    struct object *body = equipped_item_by_slot_name(player, "body");
    if (!body) body = add_equipment(TV_SOFT_ARMOR);
    struct object *cloak = add_equipment(TV_CLOAK);
    struct object *gear = player->gear;
    const int body_slot = slot_by_name(player, "body");
    const int cloak_slot = slot_by_name(player, "back");
    struct object *saved_body = player->body.slots[body_slot].obj;
    struct object *saved_cloak = player->body.slots[cloak_slot].obj;
    puts("mode\tseed\thit\tbody\tknown_body\tseen_body\tcloak\tknown_cloak\tseen_cloak\tupdate\tredraw\tnext_rng\tmessages");
    for (int mode = 0; mode < 8; ++mode) {
        for (int seed = 0; seed < 24; ++seed) {
            configure_armour(body, mode == 4 ? 2 : 5, mode == 3);
            configure_armour(cloak, 4, mode == 6);
            player->gear = mode == 0 ? NULL : gear;
            player->body.slots[body_slot].obj = mode == 1 || mode == 7 ? NULL : body;
            player->body.slots[cloak_slot].obj = mode == 6 || mode == 7 ? cloak : NULL;
            player->obj_k->to_a = mode != 5;
            player->upkeep->update = 0x200;
            player->upkeep->redraw = 0x20;
            messages_free();
            messages_init();
            state_i = 0;
            Rand_state_init(1234U + seed);
            Rand_quick = false;
            const bool hit = minus_ac(player);
            printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%u\t%d\t%u",
                mode, seed, hit, body->to_a, body->known->to_a, body->kind->everseen,
                cloak->to_a, cloak->known->to_a, cloak->kind->everseen, player->upkeep->update,
                player->upkeep->redraw, randint0(100000), messages_num());
            for (uint16_t i = 0; i < messages_num(); ++i)
                printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
            putchar('\n');
        }
    }
    player->gear = gear;
    player->body.slots[body_slot].obj = saved_body;
    player->body.slots[cloak_slot].obj = saved_cloak;
    cleanup_angband();
    return 0;
}
