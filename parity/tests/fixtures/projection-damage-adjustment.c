#include "angband.h"
#include "init.h"
#include "game-world.h"
#include "message.h"
#include "obj-gear.h"
#include "player-birth.h"
#include "project.h"
#include "z-rand.h"

static void seed_rng(unsigned int seed)
{
    state_i = 0;
    Rand_state_init(seed);
    Rand_quick = false;
}

static void numerical_cases(void)
{
    const int types[] = { PROJ_ACID, PROJ_COLD, PROJ_ICE, PROJ_NETHER, PROJ_MANA, PROJ_LIGHT_WEAK };
    const int damage[] = { 0, 1, 37, 220 };
    for (size_t t = 0; t < N_ELEMENTS(types); ++t) {
        for (int resist = -1; resist <= 3; ++resist) {
            for (int a = MINIMISE; a <= RANDOMISE; ++a) {
                for (size_t d = 0; d < N_ELEMENTS(damage); ++d) {
                    seed_rng(1234U + d);
                    int adjusted = adjust_dam(NULL, types[t], damage[d], a, resist, false);
                    printf("number\t%d\t%d\t%d\t%d\t%d\t%d\n", types[t], resist, a, damage[d],
                           adjusted, randint0(100000));
                }
            }
        }
    }
}

static void live_case(int mode)
{
    player_init(player);
    character_generated = false;
    options_init_defaults(&player->opts);
    player->opts.opt[OPT_birth_randarts] = false;
    player->opts.opt[OPT_birth_start_kit] = true;
    player->opts.opt[OPT_birth_know_runes] = false;
    player->opts.opt[OPT_birth_know_flavors] = false;
    seed_rng(17);
    if (!player_make_simple(NULL, NULL, "M6Fixture")) quit("birth failed");
    struct object *body = equipped_item_by_slot_name(player, "body");
    if (!body) quit("body armour missing from stock birth");
    body->ac = 5;
    body->to_a = -2;
    body->known->to_a = 5;
    body->el_info[ELEM_ACID].flags = mode == 3 ? EL_INFO_IGNORE : 0;
    body->el_info[ELEM_COLD].res_level = mode >= 4 ? 1 : 0;
    player->obj_k->to_a = 1;
    player->obj_k->el_info[ELEM_COLD].res_level = 0;
    player->state.el_info[ELEM_ACID].res_level = (int[]){ 0, 3, -1, 2 }[mode < 4 ? mode : 0];
    player->state.el_info[ELEM_COLD].res_level = 2;
    player->state.el_info[ELEM_ICE].res_level = 3;
    player->upkeep->update = 0;
    player->upkeep->redraw = 0;
    messages_free();
    messages_init();
    seed_rng(1239);
    int type = mode < 4 ? PROJ_ACID : mode < 6 ? PROJ_ICE : PROJ_LIGHT_WEAK;
    int adjusted = adjust_dam(player, type, 37, RANDOMISE, 3, mode >= 5);
    printf("live\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%u\t%u", mode, adjusted,
           randint0(100000), body->to_a, body->known->to_a, body->known->el_info[ELEM_COLD].res_level,
           player->obj_k->el_info[ELEM_COLD].res_level, player->upkeep->update, player->upkeep->redraw,
           messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
}

int main(int argc, char **argv)
{
    if (argc != 2 && argc != 3) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();
    if (argc == 2) numerical_cases();
    else live_case(atoi(argv[2]));
    cleanup_angband();
    return 0;
}
