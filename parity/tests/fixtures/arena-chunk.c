#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "generate.h"
#include "init.h"
#include "mon-group.h"
#include "monster.h"
#include "object.h"
#include "player.h"

static void capture(int height, int width, int depth, int slot, bool in_dungeon)
{
    struct player_upkeep upkeep = { 0 };
    struct player p = { .upkeep = &upkeep, .depth = depth };
    struct monster_race race = { 0 };
    struct object carried = { 0 };
    struct monster *opponent, *copy;
    struct chunk *arena;
    struct monster_group *group;
    int x, y;

    character_dungeon = in_dungeon;
    player = &p;
    cave = cave_new(5, 5);
    opponent = &cave->monsters[slot];
    *opponent = (struct monster) {
        .race = &race, .grid = { .x = 2, .y = 3 }, .midx = slot,
        .hp = 25, .maxhp = 33, .mspeed = 117, .energy = 19, .cdis = 21,
        .held_obj = &carried,
    };
    opponent->m_timed[MON_TMD_SLEEP] = 4;
    opponent->group_info[PRIMARY_GROUP].index = 7;
    cave->mon_max = slot + 1;
    cave->mon_cnt = 1;
    upkeep.health_who = opponent;
    upkeep.create_down_stair = true;
    upkeep.create_up_stair = true;

    arena = arena_gen(&p, height, width);
    copy = &arena->monsters[slot];
    group = arena->monster_groups[copy->group_info[PRIMARY_GROUP].index];
    printf("A\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n", arena->name,
        arena->height, arena->width, arena->depth, arena->turn, arena->mon_max,
        arena->mon_cnt, arena->feat_count[FEAT_FLOOR], arena->feat_count[FEAT_PERM]);
    printf("P\t%d\t%d\t%d\t%d\t%d\n", p.grid.x, p.grid.y,
        upkeep.health_who == copy, upkeep.create_down_stair, upkeep.create_up_stair);
    printf("M\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\n", copy->midx,
        copy->grid.x, copy->grid.y, copy->hp, copy->maxhp, copy->mspeed, copy->energy,
        copy->cdis, copy->m_timed[MON_TMD_SLEEP], copy->held_obj != NULL);
    printf("G\t%d\t%d\t%d\t%d\n", group->index, group->leader,
        group->member_list->midx, copy->group_info[PRIMARY_GROUP].role);
    printf("O\t%d\t%d\t%d\t%d\n", opponent->grid.x, opponent->grid.y,
        opponent->group_info[PRIMARY_GROUP].index, opponent->held_obj == &carried);
    for (y = 0; y < arena->height; ++y) {
        for (x = 0; x < arena->width; ++x) {
            const struct square *sq = square(arena, loc(x, y));
            printf("S\t%d\t%d\t%d\t%d\t%d\n", x, y, sq->feat, sq->mon,
                sqinfo_has(sq->info, SQUARE_GLOW) != 0);
        }
    }
    monster_group_free(arena, group);
    cave_free(arena);
    cave_free(cave);
    cave = NULL;
    player = NULL;
}

int main(void)
{
    static struct angband_constants constants = { .level_monster_max = 12 };
    static struct feature features[FEAT_MAX];

    z_info = &constants;
    f_info = features;
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_TRAP);
    flag_on(features[FEAT_PERM].flags, TF_SIZE, TF_BRIGHT);
    turn = 348;
    capture(6, 6, 7, 1, false);
    capture(4, 8, 24, 5, true);
    capture(7, 5, 2, 11, false);
    return 0;
}
