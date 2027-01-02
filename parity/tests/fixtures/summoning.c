#include "angband.h"
#include "cave.h"
#include "effects.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "mon-group.h"
#include "mon-make.h"
#include "mon-msg.h"
#include "mon-summon.h"
#include "mon-util.h"
#include "obj-gear.h"
#include "player-birth.h"
#include "player-timed.h"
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
    mon->hp = 10;
    mon->maxhp = 40;
    mon->mspeed = mon->race->speed;
    cave->squares[grid.y][grid.x].mon = midx;
    cave->mon_max = midx + 1;
    cave->mon_cnt++;
    monster_group_start(cave, mon, 0);
    return mon;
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

    cave = cave_new(SIDE, SIDE);
    player->cave = cave_new(SIDE, SIDE);
    for (int y = 0; y < SIDE; ++y)
        for (int x = 0; x < SIDE; ++x) {
            bool edge = !y || !x || y == SIDE - 1 || x == SIDE - 1;
            cave->squares[y][x].feat = edge ? FEAT_PERM : FEAT_FLOOR;
        }
    cave->depth = player->depth = mode == 8 ? 40 : 10;
    player->grid = loc(20, 20);
    cave->squares[20][20].mon = -1;

    struct monster *caster = add_monster(1, loc(22, 20));
    struct monster *other = add_monster(2, loc(23, 20));
    struct trap trap;
    memset(&trap, 0, sizeof(trap));
    trap.grid = loc(20, 21);

    character_generated = true;
    if (mode == 2) player->timed[TMD_BLIND] = 5;
    if (mode == 5) player->upkeep->arena_level = true;
    /* A called monster must be out of the caster's sight. */
    if (mode == 7)
        for (int y = 1; y < SIDE - 1; ++y) cave->squares[y][21].feat = FEAT_PERM;
    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init(0x6712U + (mode == 9));
    Rand_quick = false;

    struct source from = mode == 3 || mode == 4 ? source_monster(1) : source_trap(&trap);
    int type = summon_name_to_idx(mode == 4 ? "KIN" : mode == 6 ? "UNDEAD" : "MONSTER");
    bool ident = false;
    const char *dice = mode == 6 ? "3" : "1d2";
    if (mode == 3) cave->mon_current = 1;
    if (mode == 7) {
        int level = summon_specific(player->grid, player->depth, summon_name_to_idx("MONSTER"), true, true);
        ident = level > 0;
    } else {
        effect_simple(EF_SUMMON, from, dice, type, 0, mode == 1 ? 5 : 0, 0, 0, &ident);
    }
    show_monster_messages();

    printf("%d\t%d\t%d\t", mode, ident, cave->mon_max);
    for (int i = 1; i < cave->mon_max; ++i) {
        struct monster *mon = cave_monster(cave, i);
        if (!mon->race) continue;
        printf("%s@%d,%d:%d:%d:%d;", mon->race->name, mon->grid.x, mon->grid.y,
            mon->energy, mon->m_timed[MON_TMD_HOLD], mon->m_timed[MON_TMD_SLEEP]);
    }
    printf("\t%d\t%u", randint0(100000), messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
    return 0;
}
