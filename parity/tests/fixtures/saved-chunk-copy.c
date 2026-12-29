#include "angband.h"
#include "cave.h"
#include "generate.h"
#include "init.h"
#include "mon-group.h"
#include "mon-make.h"
#include "monster.h"
#include "obj-pile.h"
#include "player.h"
#include "trap.h"

static struct object *add_object(struct chunk *chunk, int id, struct loc grid)
{
    struct object *object = object_new();
    object->oidx = id;
    object->tval = 5 + id;
    object->grid = grid;
    chunk->objects[id] = object;
    return object;
}

static void add_monster(struct chunk *chunk, int id, int race, struct loc grid, int group)
{
    struct monster *monster = cave_monster(chunk, id);
    monster->midx = id;
    monster->grid = grid;
    monster->race = &r_info[race];
    monster->hp = 10 + id;
    monster->group_info[PRIMARY_GROUP].index = group;
    square_set_mon(chunk, grid, id);
}

static void add_group(struct chunk *chunk, int index, int leader, int member)
{
    struct monster_group *group = mem_zalloc(sizeof(*group));
    group->index = index;
    group->leader = leader;
    group->member_list = mem_zalloc(sizeof(*group->member_list));
    group->member_list->midx = leader;
    if (member) {
        group->member_list->next = mem_zalloc(sizeof(*group->member_list->next));
        group->member_list->next->midx = member;
    }
    chunk->monster_groups[index] = group;
}

static void fill_source(struct chunk *source, bool rich)
{
    for (int y = 0; y < source->height; ++y) {
        for (int x = 0; x < source->width; ++x) {
            struct square *square = &source->squares[y][x];
            square->feat = 1 + x + y * source->width;
            square->info[0] = 9 + x + y;
        }
    }
    source->feat_count[1] = 5;
    source->feat_count[3] = 2;
    source->obj_rating = 15;
    source->mon_rating = 25;
    source->good_item = true;
    if (!rich) return;

    square_set_mon(source, loc(2, 0), -1);
    source->mon_max = 4;
    source->mon_cnt = 2;
    source->num_repro = 3;
    add_monster(source, 1, 1, loc(0, 2), 1);
    add_monster(source, 3, 3, loc(3, 2), 1);
    add_group(source, 1, 1, 3);

    struct object *floor = add_object(source, 1, loc(1, 1));
    struct object *mimic = add_object(source, 2, loc(1, 1));
    floor->next = mimic;
    mimic->prev = floor;
    mimic->mimicking_m_idx = 3;
    source->squares[1][1].obj = floor;
    cave_monster(source, 3)->mimicked_obj = mimic;

    struct object *held = add_object(source, 3, loc(0, 0));
    struct object *tail = add_object(source, 4, loc(0, 0));
    held->held_m_idx = tail->held_m_idx = 1;
    held->next = tail;
    tail->prev = held;
    cave_monster(source, 1)->held_obj = held;

    struct trap *trap = mem_zalloc(sizeof(*trap));
    trap->t_idx = 8;
    trap->grid = loc(2, 1);
    trap->power = 2;
    trap->timeout = 4;
    trap->next = mem_zalloc(sizeof(*trap));
    trap->next->t_idx = 9;
    trap->next->grid = trap->grid;
    trap->next->power = 1;
    trap->next->timeout = 6;
    source->squares[1][2].trap = trap;
}

static void fill_destination(struct chunk *dest, bool rich)
{
    dest->feat_count[1] = 2;
    dest->feat_count[3] = 5;
    dest->obj_rating = UINT32_MAX - 10;
    dest->mon_rating = UINT32_MAX - 10;
    if (!rich) return;
    dest->mon_max = 2;
    dest->mon_cnt = 1;
    dest->num_repro = 1;
    add_monster(dest, 1, 2, loc(1, 0), 3);
    add_group(dest, 3, 1, 0);
    dest->squares[0][2].obj = add_object(dest, 1, loc(2, 0));
}

static unsigned object_id(const struct object *object)
{
    return object ? object->oidx : 0;
}

static void print_chunk(const char *side, struct chunk *chunk, bool groups)
{
    printf("chunk\t%s\t%d\t%d\t%u\t%u\t%u\t%d\t%u\t%u\t%d\t%d\t%d\n", side,
        chunk->width, chunk->height, (unsigned)chunk->obj_max, (unsigned)chunk->mon_max,
        (unsigned)chunk->mon_cnt, chunk->num_repro, chunk->obj_rating, chunk->mon_rating,
        chunk->good_item, chunk->feat_count[1], chunk->feat_count[3]);
    for (int y = 0; y < chunk->height; ++y) {
        for (int x = 0; x < chunk->width; ++x) {
            const struct square *sq = square(chunk, loc(x, y));
            if (!(sq->feat || sq->info[0] || sq->mon || sq->obj || sq->trap)) continue;
            printf("square\t%s\t%d\t%d\t%u\t%u\t%d\t%u", side, x, y,
                (unsigned)sq->feat, (unsigned)sq->info[0], sq->mon, object_id(sq->obj));
            for (const struct trap *trap = sq->trap; trap; trap = trap->next) {
                printf("\t%d,%d,%d,%d,%d", trap->t_idx, trap->grid.x, trap->grid.y, trap->power, trap->timeout);
            }
            putchar('\n');
        }
    }
    for (int i = 0; i < chunk->obj_max; ++i) {
        const struct object *object = chunk->objects[i];
        if (!object) continue;
        printf("object\t%s\t%u\t%u\t%u\t%u\t%d\t%d\t%d\t%d\n", side,
            object_id(object), object_id(object->prev), object_id(object->next), (unsigned)object->tval,
            object->grid.x, object->grid.y, object->held_m_idx, object->mimicking_m_idx);
    }
    for (int i = 1; i < chunk->mon_max; ++i) {
        const struct monster *monster = cave_monster(chunk, i);
        if (!monster->race) continue;
        printf("monster\t%s\t%d\t%u\t%d\t%d\t%d\t%u\t%u\t%d\n", side, monster->midx,
            monster->race->ridx, monster->grid.x, monster->grid.y, monster->hp,
            object_id(monster->held_obj), object_id(monster->mimicked_obj), monster->group_info[PRIMARY_GROUP].index);
    }
    if (!groups) return;
    for (int i = 1; i < z_info->level_monster_max; ++i) {
        const struct monster_group *group = chunk->monster_groups[i];
        if (!group) continue;
        printf("group\t%s\t%d\t%d", side, group->index, group->leader);
        for (const struct mon_group_list_entry *member = group->member_list; member; member = member->next) {
            printf("\t%d", member->midx);
        }
        putchar('\n');
    }
}

static void capture(int index, int y, int x, int rotate, bool reflect, bool rich)
{
    struct chunk *source = cave_new(3, 4);
    struct chunk *dest = cave_new(7, 8);
    fill_source(source, rich);
    fill_destination(dest, rich);
    player->grid = loc(9, 9);
    bool copied = chunk_copy(dest, player, source, y, x, rotate, reflect);
    printf("case\t%d\t%d\t%d\t%d\n", index, copied, player->grid.x, player->grid.y);
    chunk_validate_objects(dest);
    print_chunk("dest", dest, true);
    print_chunk("source", source, !copied);
    if (!copied) wipe_mon_list(source, player);
    cave_free(source);
    wipe_mon_list(dest, player);
    cave_free(dest);
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    capture(0, 1, 2, 0, false, false);
    capture(1, 2, 1, 1, true, true);
    capture(2, 2, 2, 2, false, true);
    capture(3, 1, 3, 3, false, true);
    capture(4, 6, 1, 0, false, true);
    cleanup_angband();
    return 0;
}
