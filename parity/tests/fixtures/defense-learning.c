#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "mon-attack.h"
#include "object.h"
#include "obj-curse.h"
#include "obj-gear.h"
#include "obj-knowledge.h"
#include "player-birth.h"
#include "player-util.h"
#include "project.h"
#include "z-rand.h"

int main(int argc, char **argv)
{
    if (argc != 5) return 1;
    int mode = atoi(argv[2]);
    int to_hit = atoi(argv[3]);
    int armor = atoi(argv[4]);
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

    struct object *weapon = equipped_item_by_slot_name(player, "weapon");
    struct object *shield = equipped_item_by_slot_name(player, "body");
    if (!weapon) return 3;
    int vulnerability = lookup_curse("vulnerability");
    int enveloping = lookup_curse("enveloping");
    if (vulnerability < 1 || enveloping < 1) return 4;
    for (struct object *obj = player->gear; obj; obj = obj->next)
        obj->to_a = obj->known->to_a = 0;
    player->obj_k->to_a = (mode == 1);
    player->obj_k->curses[vulnerability].power = 0;
    player->obj_k->curses[enveloping].power = 0;
    if (mode == 2) weapon->to_a = 8;
    if (mode == 3) weapon->to_a = -7;
    if (mode == 4 || mode == 5) {
        append_object_curse(weapon, vulnerability, 15);
        if (mode == 5) append_object_curse(weapon, enveloping, 11);
    }
    if (mode == 6) player->shape = lookup_player_shape("bat");
    if (mode == 7) player->shape = lookup_player_shape("normal");
    if (mode == 8) append_object_curse(weapon, lookup_curse("irritation"), 12);
    if (mode == 9) {
        struct object *pack_item = player->upkeep->inven[0];
        if (!pack_item) return 5;
        pack_item->to_a = 6;
    }
    player->state.ac = armor;
    player->state.to_a = mode - 4;
    player->upkeep->redraw = 0;
    player->upkeep->update = 0;
    player->upkeep->notice = 0;
    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init(0x6712U);
    Rand_quick = false;
    bool hit = check_hit(player, to_hit);

    printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%u\t%u\t%d\t%u",
        mode, to_hit, armor, hit, player->obj_k->to_a, weapon->known->to_a,
        shield ? shield->known->to_a : 0, player->obj_k->curses[vulnerability].power,
        player->obj_k->curses[enveloping].power, player->upkeep->update,
        player->upkeep->redraw, player->upkeep->notice, randint0(100000), messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
    cleanup_angband();
    return 0;
}
