/* Exercise pinned map_info with synthetic paired chunks. */
#include <stdio.h>

#include "angband.h"
#include "cave.h"
#include "object.h"
#include "obj-ignore.h"
#include "player.h"
#include "player-timed.h"

static struct object_kind kinds[8];
static struct feature features[FEAT_FLOOR + 1];

static void observe(const char *test, const int *order, bool unignoring,
                    bool hallucinating)
{
    const int actual_kinds[] = { 0, 3, 3, 4, 3, 1, 3, 7 };
    const int remembered_kinds[] = { 0, 6, 3, 4, 3, 2, 3, 5 };
    const int actual_order[] = { 6, 5, 2, 7, 4, 1, 0 };
    struct object actual[8] = { 0 };
    struct object memory[8] = { 0 };
    struct object *actual_slots[8] = { 0 };
    struct object *memory_slots[8] = { 0 };
    struct loc grid = loc(1, 1);

    for (int id = 1; id < 8; ++id) {
        struct object_kind *kind = &kinds[actual_kinds[id]];
        actual[id] = (struct object) {
            .oidx = id, .kind = kind, .tval = kind->tval,
            .grid = id == 3 ? loc(0, 0) : grid
        };
        actual_slots[id] = &actual[id];
    }
    for (int i = 0; actual_order[i]; ++i) {
        struct object *obj = &actual[actual_order[i]];
        obj->prev = i ? &actual[actual_order[i - 1]] : NULL;
        obj->next = actual_order[i + 1] ? &actual[actual_order[i + 1]] : NULL;
    }
    for (int i = 0; order[i]; ++i) {
        int id = order[i];
        struct object_kind *kind = &kinds[remembered_kinds[id]];
        memory[id] = (struct object) {
            .oidx = id, .kind = kind, .tval = kind->tval, .grid = grid,
            .prev = i ? &memory[order[i - 1]] : NULL,
            .next = order[i + 1] ? &memory[order[i + 1]] : NULL,
            .notice = id == 3 ? OBJ_NOTICE_IMAGINED : 0
        };
        actual[id].known = &memory[id];
        memory_slots[id] = &memory[id];
    }

    bitflag actual_info[SQUARE_SIZE] = { 0 };
    struct square actual_grid[3][3] = { 0 };
    struct square memory_grid[3][3] = { 0 };
    actual_grid[1][1].obj = &actual[actual_order[0]];
    actual_grid[1][1].info = actual_info;
    memory_grid[1][1].feat = FEAT_FLOOR;
    memory_grid[1][1].obj = order[0] ? &memory[order[0]] : NULL;
    struct square *actual_rows[] = {
        actual_grid[0], actual_grid[1], actual_grid[2]
    };
    struct square *memory_rows[] = {
        memory_grid[0], memory_grid[1], memory_grid[2]
    };
    struct chunk actual_chunk = {
        .width = 3, .height = 3, .squares = actual_rows, .mon_max = 1,
        .objects = actual_slots, .obj_max = 7
    };
    struct chunk memory_chunk = {
        .width = 3, .height = 3, .squares = memory_rows, .mon_max = 1,
        .objects = memory_slots, .obj_max = 7
    };
    int16_t timed[TMD_MAX] = { 0 };
    timed[TMD_IMAGE] = hallucinating;
    struct player observer = {
        .cave = &memory_chunk, .timed = timed, .unignoring = unignoring
    };
    cave = &actual_chunk;
    player = &observer;
    Rand_quick = true;
    Rand_value = 321;

    struct grid_data info = { 0 };
    map_info(grid, &info);
    printf("map-object-case %s %u %d %d %d %d %u %u %u %d %d %d\n",
           test, info.first_kind ? info.first_kind->kidx : 0,
           info.multiple_objects, info.unseen_object, info.unseen_money,
           info.hallucinate, Rand_value, info.f_idx, info.m_idx,
           info.lighting, info.in_view, info.is_player);
    player = NULL;
    cave = NULL;
}

int main(void)
{
    f_info = features;
    k_info = kinds;
    for (int i = 0; i < 8; ++i) {
        kinds[i].kidx = i;
        kinds[i].tval = i == 5 || i == 7 ? TV_GOLD : TV_FLASK;
    }
    kinds[1].aware = true;
    kinds[1].ignore = IGNORE_IF_AWARE;
    unknown_gold_kind = &kinds[5];
    unknown_item_kind = &kinds[6];

    const int mixed[] = { 5, 2, 7, 3, 1, 0 };
    observe("actual-only", (int[]){ 0 }, false, false);
    observe("ignore", mixed, false, false);
    observe("unignore", mixed, true, false);
    observe("imagined", (int[]){ 3, 0 }, false, false);
    observe("unseen-only", (int[]){ 1, 7, 0 }, false, false);
    observe("same-kind", (int[]){ 7, 1, 2, 4, 0 }, false, false);
    observe("hallucinate-known", (int[]){ 5, 3, 0 }, false, true);
    observe("hallucinate-ignored", (int[]){ 5, 0 }, false, true);
    return 0;
}
