#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "game-world.h"
#include "init.h"
#include "mon-lore.h"
#include "mon-predicate.h"
#include "mon-util.h"
#include "player-timed.h"
#include "trap.h"

struct observations {
    struct loc points[32];
    size_t count;
};

static void record_map(game_event_type event, game_event_data *data, void *user)
{
    struct observations *obs = user;
    if (obs->count < N_ELEMENTS(obs->points)) obs->points[obs->count++] = data->point;
}

static void place_creature(struct loc where, int id, struct monster_race *race)
{
    cave->monsters[id].midx = id;
    cave->monsters[id].race = race;
    cave->monsters[id].grid = where;
    cave->monsters[id].cdis = 99;
    square_set_mon(cave, where, id);
}

static void place_ground_trap(struct loc where, int kind, int timeout)
{
    struct trap *trap = mem_zalloc(sizeof(*trap));
    trap->grid = where;
    trap->t_idx = kind;
    trap->kind = &trap_info[kind];
    trap->timeout = timeout;
    trf_on(trap->flags, TRF_VISIBLE);
    square_set_trap(cave, where, trap);
    sqinfo_on(square(cave, where)->info, SQUARE_TRAP);
}

static void probe(int mode)
{
    struct monster_race races[] = { { .ridx = 0 }, { .ridx = 1, .light = 1 } };
    struct monster_lore lore[N_ELEMENTS(races)] = { { 0 } };
    struct player_upkeep upkeep = { 0 };
    int16_t timed[TMD_MAX] = { 0 };
    struct player p = { .grid = { .x = 1, .y = 1 }, .upkeep = &upkeep, .timed = timed };
    struct observations obs = { 0 };
    struct loc a = loc(1, 2), b = loc(4, 2);
    struct loc decoy = loc(1, 1);
    int x, y, id;
    size_t i;

    l_list = lore;
    player = &p;
    cave = cave_new(5, 7);
    p.cave = cave_new(5, 7);
    for (y = 0; y < cave->height; ++y)
        for (x = 0; x < cave->width; ++x)
            cave->squares[y][x].feat = (mode == 6 || mode == 10) ? FEAT_PERM : FEAT_FLOOR;
    cave->squares[a.y][a.x].feat = FEAT_FLOOR;
    cave->squares[b.y][b.x].feat = FEAT_FLOOR;
    cave->squares[p.grid.y][p.grid.x].feat = FEAT_FLOOR;

    if (mode == 3 || mode == 7 || mode == 8) {
        p.grid = a;
        square_set_mon(cave, a, -1);
    } else if (mode == 4) {
        p.grid = b;
        square_set_mon(cave, b, -1);
    } else {
        square_set_mon(cave, p.grid, -1);
    }
    if (mode == 1 || mode == 2 || mode == 4 || mode == 5 || mode == 6 || mode == 9 || mode == 10)
        place_creature(a, 1, &races[0]);
    if (mode == 2 || mode == 3)
        place_creature(b, 2, &races[1]);
    if (mode == 2)
        mflag_on(cave->monsters[1].mflag, MFLAG_VISIBLE);
    if (mode == 5 || mode == 6 || mode == 10)
        mflag_on(cave->monsters[1].mflag, MFLAG_CAMOUFLAGE);
    if (mode == 10)
        mflag_on(cave->monsters[1].mflag, MFLAG_VIEW);
    if (mode == 7) {
        place_ground_trap(a, 1, 3);
        sqinfo_on(square(cave, a)->info, SQUARE_SEEN);
    }
    if (mode == 8) {
        cave->decoy = decoy;
        place_ground_trap(decoy, 2, 0);
    }
    if (mode == 9) b = a;

    messages_init();
    event_add_handler(EVENT_MAP, record_map, &obs);
    monster_swap(a, b);
    event_remove_handler(EVENT_MAP, record_map, &obs);
    printf("%d\t%d,%d\t%d,%d\t%u,%u\t%d,%d\t%d,%d",
        mode, square(cave, a)->mon, square(cave, b)->mon, p.grid.x, p.grid.y,
        p.upkeep->update, p.upkeep->redraw, cave->decoy.x, cave->decoy.y,
        square_trap(cave, a) != NULL, square_trap(p.cave, a) != NULL);
    for (id = 1; id <= 2; ++id) {
        struct monster *mon = &cave->monsters[id];
        printf("\t%d,%d,%u,%d,%d", mon->grid.x, mon->grid.y, mon->cdis,
            monster_is_camouflaged(mon), monster_is_visible(mon));
    }
    printf("\t%s\t%zu", messages_num() ? message_str(0) : "-", obs.count);
    for (i = 0; i < obs.count; ++i) printf("|%d,%d", obs.points[i].x, obs.points[i].y);
    putchar('\n');

    messages_free();
    cave_free(cave);
    cave = NULL;
    cave_free(p.cave);
    player = NULL;
}

int main(void)
{
    static struct angband_constants constants = { .level_monster_max = 6, .max_sight = 2, .trap_max = 3 };
    static struct feature features[FEAT_MAX];
    static struct trap_kind kinds[] = {
        { .tidx = 0 }, { .tidx = 1 }, { .tidx = 2, .name = "Decoy", .desc = "decoy" }
    };
    int mode;

    z_info = &constants;
    f_info = features;
    trap_info = kinds;
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_LOS);
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_PROJECT);
    trf_on(kinds[1].flags, TRF_TRAP);
    trf_on(kinds[1].flags, TRF_DELAY);
    character_dungeon = true;
    for (mode = 0; mode < 11; ++mode) probe(mode);
    return 0;
}
