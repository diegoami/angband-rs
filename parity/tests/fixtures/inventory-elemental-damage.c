#include "angband.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "object.h"
#include "obj-gear.h"
#include "obj-knowledge.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "player-birth.h"
#include "player-calcs.h"
#include "project.h"
#include "z-rand.h"

static struct object *add_to_pack(int tval)
{
    struct object_kind *kind = NULL;
    for (int i = 1; i < z_info->k_max; ++i) {
        if (k_info[i].tval == tval && k_info[i].name) {
            kind = &k_info[i];
            break;
        }
    }
    if (!kind) quit("fixture object kind missing");
    struct object *obj = object_new();
    object_prep(obj, kind, 0, MINIMISE);
    obj->number = (tval == TV_WAND || tval == TV_ROD || tval == TV_ARROW) ? 5 : 1;
    obj->pval = 12;
    obj->timeout = 45;
    obj->to_h = 7;
    obj->to_d = 6;
    obj->to_a = 5;
    obj->known = object_new();
    object_set_base_known(player, obj);
    obj->known->to_h = 2;
    obj->known->to_d = 3;
    obj->known->to_a = 4;
    inven_carry(player, obj, false, false);
    return obj;
}

int main(int argc, char **argv)
{
    if (argc != 4) return 1;
    const int mode = atoi(argv[2]);
    const int chance = atoi(argv[3]);
    const int tvals[] = {TV_WAND, TV_ROD, TV_SWORD, TV_SOFT_ARMOR, TV_SWORD, TV_ROD, TV_WAND, TV_ARROW};
    if (mode < 0 || mode >= (int)N_ELEMENTS(tvals)) return 2;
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

    for (struct object *obj = player->gear; obj; obj = obj->next)
        obj->el_info[ELEM_ACID].flags = 0;
    struct object *target = mode == 4 ? equipped_item_by_slot_name(player, "weapon") : add_to_pack(tvals[mode]);
    if (!target || !target->known) return 4;
    uintptr_t target_id = (uintptr_t)target;
    target->el_info[ELEM_ACID].flags = EL_INFO_HATES | (mode == 6 ? EL_INFO_IGNORE : 0);
    if (mode == 5) target->artifact = &a_info[1];
    player->obj_k->to_h = 1;
    player->obj_k->to_d = 0;
    player->obj_k->to_a = 1;
    messages_free();
    messages_init();
    player->upkeep->update = 0;
    player->upkeep->redraw = 0;
    player->upkeep->notice = 0;
    state_i = 0;
    Rand_state_init(0x2712U + 17 * mode);
    Rand_quick = false;
    int destroyed = inven_damage(player, ELEM_ACID, chance);
    target = NULL;
    for (struct object *obj = player->gear; obj; obj = obj->next) {
        if ((uintptr_t)obj == target_id) {
            target = obj;
            break;
        }
    }
    printf("%d\t%d\t%d\t%u\t%u\t%u\t%d\t%d\t", mode, chance, destroyed,
        player->upkeep->update, player->upkeep->redraw, player->upkeep->notice,
        player->upkeep->total_weight, randint0(100000));
    if (target) {
        printf("%d,%d,%d,%d,%d,%d,%d,%d,%d", target->number, target->pval,
            target->timeout, target->to_h, target->to_d, target->to_a,
            target->known->to_h, target->known->to_d, target->known->to_a);
    } else {
        putchar('-');
    }
    printf("\t%u", messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
    cleanup_angband();
    return 0;
}
