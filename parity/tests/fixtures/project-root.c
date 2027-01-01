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

static void on_bolt(game_event_type type, game_event_data *data, void *user)
{
    printf("b%d:%d,%d>%d,%d:%d%d;", data->bolt.proj_type, data->bolt.ox, data->bolt.oy,
        data->bolt.x, data->bolt.y, data->bolt.seen, data->bolt.beam);
}

static void on_blast(game_event_type type, game_event_data *data, void *user)
{
    printf("e%d@%d,%d:", data->explosion.proj_type, data->explosion.centre.x,
        data->explosion.centre.y);
    for (int i = 0; i < data->explosion.num_grids; ++i)
        printf("%d,%d/%d%d ", data->explosion.blast_grid[i].x,
            data->explosion.blast_grid[i].y, data->explosion.distance_to_grid[i],
            data->explosion.player_sees_grid[i]);
    putchar(';');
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
    cave->depth = player->depth = 5;
    player->grid = loc(20, 20);
    cave->squares[20][20].mon = -1;

    struct monster *caster = add_monster(1, loc(22, 20));
    struct monster *other = add_monster(2, loc(23, 20));
    mflag_on(caster->mflag, MFLAG_VISIBLE);
    mflag_on(other->mflag, MFLAG_VISIBLE);
    if (mode == 4) caster->target.midx = 2;
    struct trap trap;
    memset(&trap, 0, sizeof(trap));
    trap.grid = loc(20, 21);
    trap.kind = &trap_info[10];
    trap.t_idx = 10;

    character_generated = true;
    for (int y = 0; y < SIDE; ++y)
        for (int x = 0; x < SIDE; ++x)
            sqinfo_on(cave->squares[y][x].info, SQUARE_VIEW);
    /* A wall stub, so that blasts have something to stop at. */
    cave->squares[19][21].feat = FEAT_GRANITE;
    cave->squares[21][21].feat = FEAT_GRANITE;
    struct object *potion = object_new();
    object_prep(potion, lookup_kind(TV_POTION, lookup_sval(TV_POTION, "Cure Light Wounds")), 0,
        MINIMISE);
    potion->grid = loc(21, 20);
    list_object(cave, potion);
    pile_insert_end(&cave->squares[20][21].obj, potion);
    player->chp = player->mhp = 500;
    if (mode == 11) player->timed[TMD_BLIND] = 5;
    player->upkeep->update = 0;
    player->upkeep->redraw = 0;
    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init(0x6712U);
    Rand_quick = false;
    event_add_handler(EVENT_BOLT, on_bolt, NULL);
    event_add_handler(EVENT_EXPLOSION, on_blast, NULL);

    struct source from_trap = source_trap(&trap);
    struct source from_monster = source_monster(1);
    struct source from_player = source_player();
    bool ident = false;
    printf("%d\t", mode);
    if (mode < 3 || mode == 11) {
        effect_simple(EF_SPOT, from_trap, "20", mode == 1 ? PROJ_POIS : PROJ_FIRE,
            mode == 1 ? 0 : 2, 0, 0, 0, &ident);
        if (mode == 2)
            effect_simple(EF_BALL, from_trap, "30", PROJ_ACID, 3, 0, 0, 0, &ident);
    } else if (mode < 5) {
        effect_simple(EF_BALL, from_monster, "30", PROJ_COLD, 2, 0, 0, 0, &ident);
    } else if (mode == 5) {
        effect_simple(EF_BALL, from_player, "30", PROJ_ELEC, 2, 0, 0, 0, &ident);
    } else if (mode == 6) {
        effect_simple(EF_PROJECT_LOS, from_player, "5", PROJ_FIRE, 0, 0, 0, 0, &ident);
    } else if (mode == 7) {
        ident = project(from_player, 0, loc(30, 20), 25, PROJ_LIGHT_WEAK,
            PROJECT_BEAM | PROJECT_THRU | PROJECT_KILL | PROJECT_GRID, 0, 0, NULL);
    } else if (mode == 8) {
        ident = project(from_player, 6, loc(26, 20), 40, PROJ_FIRE,
            PROJECT_ARC | PROJECT_KILL | PROJECT_ITEM | PROJECT_GRID, 60, 0, NULL);
    } else if (mode == 9) {
        ident = project(from_trap, 4, loc(22, 21), 50, PROJ_FIRE,
            PROJECT_KILL | PROJECT_PLAY | PROJECT_GRID, 0, 3, NULL);
    } else {
        ident = project(from_player, 0, loc(30, 20), 25, PROJ_ARROW,
            PROJECT_STOP | PROJECT_KILL, 0, 0, NULL);
    }
    show_monster_messages();

    printf("\t%d\t%d\t%d\t%d\t", ident, player->chp, caster->race ? caster->hp : -999,
        other->race ? other->hp : -999);
    for (int y = 18; y <= 22; ++y)
        for (int x = 19; x <= 23; ++x)
            printf("%d%s,", cave->squares[y][x].feat,
                cave->squares[y][x].obj ? "o" : "");
    printf("\t%d\t%u\t%u", randint0(100000), player->upkeep->redraw, messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
    return 0;
}
