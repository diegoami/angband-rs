#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "obj-gear.h"
#include "obj-knowledge.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "player-birth.h"
#include "player-timed.h"
#include "player-util.h"
#include "project.h"
#include "z-rand.h"

static struct object *add_wands(void)
{
    struct object_kind *kind = NULL;
    struct object *obj;
    int i;
    for (i = 1; i < z_info->k_max; ++i) {
        if (k_info[i].tval == TV_WAND && k_info[i].name) {
            kind = &k_info[i];
            break;
        }
    }
    if (!kind) quit("fixture wand kind missing");
    obj = object_new();
    object_prep(obj, kind, 0, MINIMISE);
    obj->number = 20;
    obj->pval = 20;
    obj->known = object_new();
    object_set_base_known(player, obj);
    inven_carry(player, obj, false, false);
    obj->el_info[ELEM_FIRE].flags = EL_INFO_HATES;
    return obj;
}

int main(int argc, char **argv)
{
    struct object *gear, *target = NULL;
    uintptr_t target_id = 0;
    struct loc grid = loc(1, 1);
    int mode, seed, remaining = -1;
    uint16_t i;

    if (argc != 4) return 1;
    mode = atoi(argv[2]);
    seed = atoi(argv[3]);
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

    cave = cave_new(3, 3);
    player->cave = cave_new(3, 3);
    player->grid = grid;
    cave->squares[grid.y][grid.x].feat = mode == 0 ? FEAT_FLOOR : FEAT_LAVA;
    square_set_mon(cave, grid, -1);
    for (gear = player->gear; gear; gear = gear->next)
        gear->el_info[ELEM_FIRE].flags = 0;
    if (mode == 4 || mode == 8) {
        target = add_wands();
        target_id = (uintptr_t)target;
        remaining = 0;
    }
    player->mhp = 500;
    player->chp = mode == 6 ? 20 : mode == 7 ? 265 : 500;
    player->opts.hitpoint_warn = 5;
    player->opts.opt[OPT_show_damage] = (mode != 1);
    player->state.el_info[ELEM_FIRE].res_level = mode == 3 ? 3 : mode == 5 ? 1 : mode == 9 ? -1 : 0;
    player->state.dam_red = mode == 2 ? 10 : 0;
    player->state.perc_dam_red = mode == 2 ? 30 : mode == 4 ? 100 : 0;
    if (mode == 5) of_on(player->state.flags, OF_FEATHER);
    if (mode == 8) player->timed[TMD_INVULN] = 3;
    my_strcpy(player->died_from, "old cause", sizeof(player->died_from));
    messages_free();
    messages_init();
    player->upkeep->update = 0;
    player->upkeep->redraw = 0;
    player->upkeep->notice = 0;
    Rand_quick = true;
    Rand_value = seed;

    player_take_terrain_damage(player, grid);
    for (gear = player->gear; gear; gear = gear->next) {
        if (target_id && (uintptr_t)gear == target_id) {
            remaining = gear->number;
            break;
        }
    }
    printf("%d\t%d\t%d\t%d\t%s\t%d\t%u,%u,%u\t%u\t%u", mode, seed,
        player->chp, player->is_dead, player->died_from, remaining,
        player->upkeep->update, player->upkeep->redraw, player->upkeep->notice,
        randint0(100000), messages_num());
    for (i = messages_num(); i > 0; --i)
        printf("\t%u:%s", message_type(i - 1), message_str(i - 1));
    putchar('\n');
    cleanup_angband();
    return 0;
}
