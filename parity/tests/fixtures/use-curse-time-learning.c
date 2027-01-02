#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "object.h"
#include "obj-curse.h"
#include "obj-gear.h"
#include "obj-knowledge.h"
#include "obj-properties.h"
#include "player-birth.h"
#include "player-util.h"
#include "z-rand.h"

static void flags(const bitflag *f)
{
    putchar('\t');
    for (size_t i = 0; i < OF_SIZE; ++i) printf("%02x", f[i]);
}

int main(int argc, char **argv)
{
    if (argc != 3) return 1;
    int mode = atoi(argv[2]);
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
    struct object *used = player->upkeep->inven[mode >= 20 ? mode % 2 : 0];
    if (!weapon || !used) return 3;
    int vulnerability = lookup_curse("vulnerability");
    int mana = lookup_curse("impair mana recovery");
    if (vulnerability < 1 || mana < 1) return 4;
    player->obj_k->curses[vulnerability].power = 0;
    player->obj_k->curses[mana].power = 0;
    of_off(player->obj_k->flags, OF_AGGRAVATE);
    of_off(player->obj_k->flags, OF_IMPAIR_HP);
    of_off(player->obj_k->flags, OF_IMPAIR_MANA);
    of_off(player->obj_k->flags, OF_REGEN);

    if (mode == 1 || mode == 4 || mode == 7) {
        of_on(weapon->flags, OF_AGGRAVATE);
        of_on(weapon->flags, OF_IMPAIR_HP);
    }
    if (mode == 2 || mode == 3) {
        append_object_curse(weapon, vulnerability, 15);
        append_object_curse(weapon, mana, 11);
    }
    if (mode == 4) {
        bitflag timed[OF_SIZE];
        create_obj_flag_mask(timed, true, OFID_TIMED, OFT_MAX);
        of_union(player->obj_k->flags, timed);
    }
    if (mode == 5) player->shape = lookup_player_shape("werewolf");
    if (mode == 6) of_on(used->flags, OF_AGGRAVATE);
    if (mode == 7) of_on(player->obj_k->flags, OF_AGGRAVATE);
    if (mode >= 10 && mode < 12) append_object_curse(weapon, vulnerability, 15);
    if (mode >= 20) {
        used->kind->aware = (mode == 24 || mode == 25);
        used->kind->level = (mode < 22) ? 0 : (mode < 24) ? 40 : 12;
        used->known->effect = NULL;
        if (mode >= 24) player->lev = 5;
    }
    player->upkeep->playing = (mode != 3);
    player->upkeep->redraw = 0;
    player->upkeep->update = 0;
    player->upkeep->notice = 0;
    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init(0x6712U);
    Rand_quick = false;

    if (mode < 10) {
        equip_learn_after_time(player);
    } else if (mode < 20) {
        player_learn_curse(player, &curses[vulnerability]);
        if (mode == 11) player_learn_curse(player, &curses[vulnerability]);
    } else {
        object_learn_on_use(player, used);
    }

    printf("%d", mode);
    flags(player->obj_k->flags);
    flags(weapon->known->flags);
    flags(used->known->flags);
    printf("\t%d\t%d", player->obj_k->curses[vulnerability].power,
        player->obj_k->curses[mana].power);
    printf("\t%d\t%d", weapon->known->curses ? weapon->known->curses[vulnerability].power : 0,
        weapon->known->curses ? weapon->known->curses[mana].power : 0);
    printf("\t%ld\t%d\t%d\t%d\t%u\t%u\t%u\t%d\t%u", (long)player->exp, player->lev,
        used->kind->aware, used->known->effect != NULL, player->upkeep->update,
        player->upkeep->redraw, player->upkeep->notice, randint0(100000), messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
    cleanup_angband();
    return 0;
}
