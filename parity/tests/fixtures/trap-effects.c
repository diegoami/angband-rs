#include "angband.h"
#include "cave.h"
#include "effects.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "mon-msg.h"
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
    cave->depth = player->depth = (mode == 10 || mode == 12) ? 0 : 1;
    player->grid = loc(20, 20);
    cave->squares[20][20].mon = -1;

    struct monster *caster = add_monster(1, loc(22, 20));
    struct monster *other = add_monster(2, loc(23, 20));
    mflag_on(caster->mflag, MFLAG_VISIBLE);
    if (mode == 5 || mode == 17) caster->target.midx = 2;

    struct trap trap;
    memset(&trap, 0, sizeof(trap));
    trap.grid = loc(20, 21);

    struct object *light = equipped_item_by_slot_name(player, "light");
    if (!light) return 3;
    light->timeout = 500;
    player->msp = 30;
    player->csp = mode == 2 ? 0 : mode == 4 ? 5 : 20;
    player->csp_frac = 9;
    player->chp = player->mhp = 100;
    if (mode == 1) player->timed[TMD_BLIND] = 3;
    if (mode == 7) of_on(player->state.flags, OF_SUST_STR);
    if (mode == 8) player->opts.opt[OPT_show_damage] = true;
    if (mode == 14) player->timed[TMD_CONFUSED] = 4;
    if (mode == 15 || mode == 16) of_on(player->state.flags, OF_PROT_CONF);

    player->upkeep->update = 0;
    player->upkeep->redraw = 0;
    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init(0x6712U);
    Rand_quick = false;

    struct source from_trap = source_trap(&trap);
    struct source from_monster = source_monster(1);
    bool ident = false;
    int index = 0, subtype = 0, other_value = 0;
    const char *dice = "7";
    struct source from = from_trap;
    if (mode < 2) { index = EF_DRAIN_LIGHT; dice = mode ? "1000" : "100"; }
    else if (mode < 6) { index = EF_DRAIN_MANA; if (mode >= 4) from = from_monster; }
    else if (mode < 9) { index = EF_DRAIN_STAT; subtype = STAT_STR; dice = "2d4"; }
    else if (mode < 11) index = EF_GRANITE;
    else if (mode < 13) index = EF_RUBBLE;
    else {
        index = mode == 16 ? EF_TIMED_INC_NO_RES : EF_TIMED_INC;
        subtype = TMD_CONFUSED;
        dice = "5+1d4";
        if (mode == 14) other_value = 3;
        if (mode == 17) from = from_monster;
    }
    effect_simple(index, from, dice, subtype, 0, other_value, 0, 0, &ident);
    show_monster_messages();

    printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d,%d\t%d", mode, ident, light->timeout,
        player->csp, player->csp_frac, caster->hp, other->m_timed[MON_TMD_DISEN],
        player->stat_cur[STAT_STR], player->stat_max[STAT_STR], player->chp);
    printf("\t%d\t%d\t", player->timed[TMD_CONFUSED], other->m_timed[MON_TMD_CONF]);
    for (int y = 19; y <= 22; ++y)
        for (int x = 19; x <= 21; ++x)
            printf("%d,", cave->squares[y][x].feat);
    printf("\t%u\t%u\t%d\t%u", player->upkeep->update, player->upkeep->redraw,
        randint0(100000), messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
    return 0;
}
