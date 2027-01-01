#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "mon-msg.h"
#include "mon-util.h"
#include "obj-chest.h"
#include "obj-init.h"
#include "obj-gear.h"
#include "player-birth.h"
#include "player-timed.h"
#include "project.h"
#include "source.h"
#include "trap.h"
#include "z-rand.h"

#define SIDE 40

/* The list of obj-chest.c, which no header declares. */
extern struct chest_trap *chest_traps;

int main(int argc, char **argv)
{
    if (argc != 5) return 1;
    int typ = atoi(argv[2]);
    int variant = atoi(argv[3]);
    unsigned long seed = strtoul(argv[4], NULL, 10);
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

    cave = cave_new(SIDE, SIDE);
    player->cave = cave_new(SIDE, SIDE);
    for (int y = 0; y < SIDE; ++y)
        for (int x = 0; x < SIDE; ++x) {
            bool edge = !y || !x || y == SIDE - 1 || x == SIDE - 1;
            cave->squares[y][x].feat = edge ? FEAT_PERM : FEAT_FLOOR;
        }
    cave->depth = player->depth = 5;
    player->max_depth = 5;
    player->grid = loc(20, 20);
    cave->squares[20][20].mon = -1;

    struct monster *mon = cave_monster(cave, 1);
    memset(mon, 0, sizeof(*mon));
    mon->race = lookup_monster("kobold");
    if (!mon->race) return 3;
    mon->midx = 1;
    mon->grid = loc(23, 20);
    mon->hp = mon->maxhp = 40;
    mon->mspeed = mon->race->speed;
    cave->squares[20][23].mon = 1;
    cave->mon_max = 2;
    cave->mon_cnt = 1;
    if (variant != 3) mflag_on(mon->mflag, MFLAG_VISIBLE);

    player->chp = player->mhp = variant == 7 ? 5 : 30000;
    player->msp = player->csp = 100;
    player->exp = player->max_exp = 5000;
    player->lev = player->max_lev = 10;
    player->energy = 50;
    for (struct object *obj = player->gear; obj; obj = obj->next)
        if (object_is_equipped(player->body, obj)) {
            obj->to_h = obj->to_d = obj->to_a = 8;
            obj->known->to_h = obj->known->to_d = obj->known->to_a = 8;
        }
    if (variant == 1) {
        if (typ < ELEM_MAX) player->state.el_info[typ].res_level = 1;
        of_on(player->state.flags, OF_HOLD_LIFE);
        of_on(player->state.flags, OF_PROT_STUN);
    }
    if (variant == 4 && typ < ELEM_MAX) player->state.el_info[typ].res_level = 3;
    if (variant == 3) {
        player->timed[TMD_BLIND] = 5;
        player->opts.opt[OPT_show_damage] = true;
    }

    player->upkeep->update = 0;
    player->upkeep->redraw = 0;
    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init((uint32_t)seed);
    Rand_quick = false;

    struct trap trap;
    memset(&trap, 0, sizeof(trap));
    trap.kind = &trap_info[5];
    trap.grid = player->grid;
    struct source origin = source_trap(&trap);
    int dam = variant == 2 || variant == 3 ? 600 : 1600;
    bool self = false;
    if (variant == 2 || variant == 3) origin = source_monster(1);
    if (variant == 5 || variant == 6) { origin = source_player(); self = variant == 5; }
    if (variant == 9) origin = source_object(equipped_item_by_slot_name(player, "weapon"));
    if (variant == 10) origin = source_chest_trap(chest_traps->next);
    if (variant == 11) origin = source_none();
    struct loc grid = variant == 8 ? loc(21, 20) : player->grid;

    bool obvious = project_p(origin, grid, 0, grid, dam, typ, 100, self);
    show_monster_messages();

    printf("%d\t%d\t%lu\t%d\t%d\t%d\t%ld\t%ld\t%d\t%d", typ, variant, seed, obvious,
        player->chp, player->csp, (long)player->exp, (long)player->max_exp,
        player->lev, player->energy);
    printf("\t");
    for (int i = 0; i < STAT_MAX; ++i)
        printf("%d:%d,", player->stat_cur[i], player->stat_max[i]);
    printf("\t");
    for (int i = 0; i < TMD_MAX; ++i)
        if (player->timed[i]) printf("%d=%d,", i, player->timed[i]);
    printf("\t");
    for (struct object *obj = player->gear; obj; obj = obj->next)
        printf("%d:%d:%d:%d:%d,", obj->tval, obj->number, obj->to_h, obj->to_d, obj->to_a);
    printf("\t%d,%d\t%d\t%d\t%d\t%s", player->grid.x, player->grid.y, player->depth,
        player->upkeep->generate_level, player->is_dead,
        player->is_dead ? player->died_from : "-");
    printf("\t%d\t%u", randint0(100000), messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
    return 0;
}
