/* Report synthetic acquisition and floor drop checkpoints from the pinned C. */
#include <inttypes.h>
#include <stdio.h>

#include "angband.h"
#include "cave.h"
#include "init.h"
#include "message.h"
#include "obj-make.h"
#include "option.h"

extern struct init_module obj_make_module;

static struct angband_constants bounds = {
    .k_max = 2, .ordinary_kind_max = 2, .floor_size = 2,
    .max_obj_depth = 40, .max_depth = 40, .great_obj = 20, .great_ego = 20,
    .level_monster_max = 8,
};
static struct object_base base = { .max_stack = 20 };
static struct object_kind kinds[2];
static struct feature features[FEAT_FLOOR + 1];
static struct player actor;
static struct player_upkeep upkeep;
static struct object learned;
static const struct loc start = { 4, 4 }, right = { 5, 4 };

static void run(const char *label, uint32_t seed, int player_depth, int count,
                bool great, int weight, bool floor)
{
    kinds[1] = (struct object_kind) {
        .kidx = 1, .tval = TV_POTION, .base = &base, .aware = true,
        .name = "Test Item", .alloc_max = 40, .alloc_prob = weight,
        .gen_mult_prob = 100, .stack_size = { .base = 2, .dice = 1, .sides = 2 },
    };
    kf_on(kinds[1].kind_flags, KF_GOOD);
    (*obj_make_module.init)();
    cave = cave_new(9, 9);
    cave->depth = 8;
    actor = (struct player) {
        .depth = player_depth, .cave = cave_new(9, 9),
        .upkeep = &upkeep, .obj_k = &learned,
    };
    actor.opts.opt[OPT_birth_stacking] = true;
    player = &actor;
    if (floor) {
        cave->squares[start.y][start.x].feat = FEAT_FLOOR;
        cave->squares[right.y][right.x].feat = FEAT_FLOOR;
    }
    messages_init();
    Rand_quick = true;
    Rand_value = seed;
    acquirement(start, 5, count, great);
    printf("acquirement %s %" PRIu32 " %u", label, Rand_value, messages_num());
    for (int i = 1; i < cave->obj_max; ++i) {
        const struct object *obj = cave->objects[i];
        if (obj) {
            printf(" %d %d %d %d %u %u %d %d", i, obj->kind->kidx,
                   obj->number, obj->known != NULL, obj->origin, obj->origin_depth,
                   obj->grid.x, obj->grid.y);
        }
    }
    puts("");
    cave_free(cave);
    cave = NULL;
    cave_free(actor.cave);
    actor.cave = NULL;
    messages_free();
    (*obj_make_module.cleanup)();
}

int main(void)
{
    z_info = &bounds;
    k_info = kinds;
    f_info = features;
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_LOS);
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_OBJECT);
    flag_on(features[FEAT_FLOOR].flags, TF_SIZE, TF_FLOOR);
    run("ordinary", 31, 25, 3, false, 10, true);
    run("great", 71, 320, 4, true, 10, true);
    run("empty", 101, 25, 3, false, 0, true);
    run("zero", 27, 25, 0, true, 10, true);
    run("blocked", 53, 25, 2, false, 10, false);
}
