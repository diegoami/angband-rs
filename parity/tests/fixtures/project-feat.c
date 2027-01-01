#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "obj-knowledge.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "obj-util.h"
#include "player-birth.h"
#include "player-timed.h"
#include "project.h"
#include "source.h"
#include "trap.h"
#include "z-rand.h"

#define SIDE 40

static int projection(const char *name)
{
    static const char *names[] = {
#define ELEM(a) #a,
#include "list-elements.h"
#undef ELEM
#define PROJ(a) #a,
#include "list-projections.h"
#undef PROJ
    };
    for (size_t i = 0; i < N_ELEMENTS(names); ++i)
        if (streq(names[i], name)) return (int)i;
    exit(4);
}

int main(int argc, char **argv)
{
    if (argc != 10) return 1;
    const char *type = argv[2];
    int feat = atoi(argv[3]), trap = atoi(argv[4]), object = atoi(argv[5]);
    int dam = atoi(argv[6]), seed = atoi(argv[7]), depth = atoi(argv[8]);
    int flags = atoi(argv[9]);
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
    cave->depth = player->depth = depth;
    player->grid = loc(20, 20);
    cave->squares[20][20].mon = -1;

    const struct loc grid = loc(22, 20);
    cave->squares[grid.y][grid.x].feat = feat;
    /* trap: 1 web, 2 hidden trap door, 3 visible trap door, 4 door lock */
    if (trap == 4) {
        square_set_door_lock(cave, grid, 5);
    } else if (trap) {
        struct trap_kind *kind = lookup_trap(trap == 1 ? "web" : "trap door");
        place_trap(cave, grid, kind->tidx, 0);
        if (trap == 3) trf_on(cave->squares[grid.y][grid.x].trap->flags, TRF_VISIBLE);
    }
    if (object) {
        struct object *obj = object_new();
        object_prep(obj, lookup_kind(TV_FOOD, lookup_sval(TV_FOOD, "Ration of Food")),
            0, MINIMISE);
        list_object(cave, obj);
        obj->grid = grid;
        cave->squares[grid.y][grid.x].obj = obj;
    }
    /* flags: 1 in view, 2 seen, 4 blind, 8 lit */
    if (flags & 1) sqinfo_on(square(cave, grid)->info, SQUARE_VIEW);
    if (flags & 2) sqinfo_on(square(cave, grid)->info, SQUARE_SEEN);
    if (flags & 4) player->timed[TMD_BLIND] = 5;
    if (flags & 8) sqinfo_on(square(cave, grid)->info, SQUARE_GLOW);

    player->upkeep->update = 0;
    player->upkeep->redraw = 0;
    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init((uint32_t)seed);
    Rand_quick = false;

    bool obvious = project_f(source_player(), player->grid, 0, grid, dam,
        projection(type));

    printf("%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d", type, feat, trap, object, dam,
        seed, depth, flags);
    printf("\t%d\t%d\t", obvious, cave->squares[grid.y][grid.x].feat);
    for (size_t i = 0; i < SQUARE_SIZE; ++i)
        printf("%02x", cave->squares[grid.y][grid.x].info[i]);
    printf("\t%d\t", player->cave->squares[grid.y][grid.x].feat);
    for (const struct trap *t = cave->squares[grid.y][grid.x].trap; t; t = t->next) {
        printf("%d:%d:", t->t_idx, t->timeout);
        for (size_t i = 0; i < TRF_SIZE; ++i) printf("%02x", t->flags[i]);
        putchar(',');
    }
    putchar('\t');
    for (int y = grid.y - 2; y <= grid.y + 2; ++y)
        for (int x = grid.x - 2; x <= grid.x + 2; ++x)
            for (const struct object *obj = cave->squares[y][x].obj; obj; obj = obj->next)
                printf("%d:%d:%d:%d:%d,", x, y, obj->tval, obj->number, obj->pval);
    printf("\t%u\t%u\t%d\t%u", player->upkeep->update, player->upkeep->redraw,
        randint0(100000), messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
    return 0;
}
