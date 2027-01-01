#include "angband.h"
#include "cave.h"
#include "effects.h"
#include "game-event.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "mon-group.h"
#include "mon-msg.h"
#include "mon-util.h"
#include "obj-gear.h"
#include "player-birth.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "obj-util.h"
#include "player-timed.h"
#include "project.h"
#include "trap.h"
#include "source.h"
#include "trap.h"
#include "z-rand.h"

#define SIDE 40

static struct monster *add_monster(int midx, struct loc grid)
{
    struct monster *mon = cave_monster(cave, midx);
    memset(mon, 0, sizeof(*mon));
    mon->race = lookup_monster("kobold");
    if (!mon->race) exit(5);
    mon->midx = midx;
    mon->grid = grid;
    mon->hp = 200;
    mon->maxhp = 200;
    mon->mspeed = mon->race->speed;
    cave->squares[grid.y][grid.x].mon = midx;
    cave->mon_max = midx + 1;
    cave->mon_cnt++;
    monster_group_start(cave, mon, 0);
    return mon;
}

int main(int argc, char **argv)
{
    if (argc != 4) return 1;
    int mode = atoi(argv[2]);
    int seed = atoi(argv[3]);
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
    player->grid = loc(20, 20);
    cave->squares[20][20].mon = -1;

    add_monster(1, loc(22, 20));
    add_monster(2, loc(23, 20));
    character_generated = true;
    if (mode < 0 || mode >= z_info->trap_max || !trap_info[mode].name) return 0;
    /* Negative seeds: the grid is beside the player, or the player is safe. */
    struct loc grid = loc(seed == 3 ? 21 : 20, 20);
    struct trap *trap = mem_zalloc(sizeof(*trap));
    trap->t_idx = mode;
    trap->kind = &trap_info[mode];
    trap->grid = grid;
    trf_copy(trap->flags, trap->kind->flags);
    cave->squares[grid.y][grid.x].trap = trap;
    sqinfo_on(cave->squares[grid.y][grid.x].info, SQUARE_TRAP);
    player->chp = player->mhp = 500;
    player->msp = player->csp = 30;
    player->au = 1000;
    if (seed == 4) player->timed[TMD_TRAPSAFE] = 10;
    player->upkeep->update = 0;
    player->upkeep->redraw = 0;
    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init(seed == 2 ? 0x1234U : 0x6712U);
    Rand_quick = false;

    hit_trap(grid, seed == 5 ? 0 : -1);
    show_monster_messages();

    printf("%d\t%d\t%d\t%d\t%d,%d\t", mode, seed, player->chp, player->depth,
        player->grid.x, player->grid.y);
    for (int i = 0; i < TMD_MAX; ++i)
        if (player->timed[i]) printf("%d=%d,", i, player->timed[i]);
    printf("\t");
    for (int i = 0; i < STAT_MAX; ++i) printf("%d,", player->stat_cur[i]);
    printf("\t%ld\t%d\t%d\t%d\t", (long)player->exp, player->csp,
        player->upkeep->generate_level, cave->mon_max);
    for (int y = 19; y <= 21; ++y)
        for (int x = 19; x <= 21; ++x) printf("%d,", cave->squares[y][x].feat);
    printf("\t");
    for (struct trap *t = cave->squares[grid.y][grid.x].trap; t; t = t->next)
        printf("%d:%d,", t->t_idx, trf_has(t->flags, TRF_VISIBLE));
    printf("\t%d\t%u", randint0(100000), messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
    return 0;
}
