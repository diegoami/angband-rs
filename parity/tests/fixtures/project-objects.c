#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "mon-util.h"
#include "obj-ignore.h"
#include "obj-knowledge.h"
#include "obj-make.h"
#include "obj-pile.h"
#include "obj-util.h"
#include "player-birth.h"
#include "project.h"
#include "source.h"
#include "z-rand.h"

#define SIDE 40

static struct object *put(struct loc grid, int tval, const char *name, int number)
{
    struct object *obj = object_new();
    struct object_kind *kind = lookup_kind(tval, lookup_sval(tval, name));
    bool note = false;
    if (!kind) exit(6);
    object_prep(obj, kind, 0, MINIMISE);
    obj->number = number;
    if (!floor_carry(cave, grid, obj, &note)) exit(7);
    return obj;
}

static void pile(const char *label, const struct object *obj)
{
    printf("\t%s", label);
    for (; obj; obj = obj->next)
        printf(",%d:%d:%d:%d:%d", obj->oidx, obj->tval, obj->number, obj->pval,
            obj->notice & OBJ_NOTICE_IMAGINED ? 1 : 0);
}

int main(int argc, char **argv)
{
    static const int types[] = {
        PROJ_FIRE, PROJ_COLD, PROJ_ELEC, PROJ_ACID, PROJ_PLASMA, PROJ_METEOR,
        PROJ_MANA, PROJ_FIRE, PROJ_FIRE, PROJ_FIRE, PROJ_FIRE, PROJ_KILL_TRAP,
        PROJ_FIRE, PROJ_MANA, PROJ_POIS, PROJ_FIRE, PROJ_SHARD, PROJ_KILL_TRAP
    };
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
    cave->depth = player->depth = 1;
    player->grid = loc(20, 20);
    cave->squares[20][20].mon = -1;
    struct loc grid = mode == 12 ? player->grid : loc(20, 22);
    if (mode != 9) {
        sqinfo_on(square(cave, grid)->info, SQUARE_SEEN);
        sqinfo_on(square(cave, grid)->info, SQUARE_VIEW);
    }

    struct object *first = NULL;
    struct monster *mimic = NULL;
    if (mode == 13) {
        first = put(grid, TV_GOLD, "copper", 1);
        mimic = cave_monster(cave, 1);
        memset(mimic, 0, sizeof(*mimic));
        mimic->race = lookup_monster("creeping copper coins");
        if (!mimic->race) return 5;
        mimic->midx = 1;
        mimic->grid = grid;
        mimic->hp = mimic->maxhp = 10;
        mimic->mimicked_obj = first;
        mflag_on(mimic->mflag, MFLAG_CAMOUFLAGE);
        first->mimicking_m_idx = 1;
        cave->squares[grid.y][grid.x].mon = 1;
        cave->mon_max = 2;
        cave->mon_cnt = 1;
    } else if (mode == 11 || mode == 17) {
        first = put(grid, TV_CHEST, "Small wooden chest", 1);
        first->pval = mode == 11 ? 5 : -5;
    } else {
        first = put(grid, TV_SCROLL, "Phase Door", 1);
        put(grid, TV_POTION, "Cure Light Wounds", 1);
        put(grid, TV_WAND, "Magic Missile", 1);
        put(grid, TV_FOOD, "Ration of Food", 2);
    }
    if (mode == 8) first->el_info[ELEM_FIRE].flags |= EL_INFO_IGNORE;
    if (mode == 10) {
        first->kind->aware = true;
        first->kind->ignore |= IGNORE_IF_AWARE;
    }
    if (mode != 15) square_know_pile(cave, grid, NULL);
    if (mode == 11 && first->known) first->known->pval = 0;

    messages_free();
    messages_init();
    state_i = 0;
    Rand_state_init(0x6712U);
    Rand_quick = false;
    bool obvious = project_o(source_player(), grid, 0, grid, 100, types[mode],
        mode == 7 ? first : NULL);

    printf("%d\t%d", mode, obvious);
    pile("floor", square_object(cave, grid));
    pile("known", player->cave->squares[grid.y][grid.x].obj);
    printf("\tremembered");
    for (int i = 1; i < player->cave->obj_max; ++i)
        if (player->cave->objects[i])
            printf(",%d:%d:%d", i, player->cave->objects[i]->tval,
                player->cave->objects[i]->notice & OBJ_NOTICE_IMAGINED ? 1 : 0);
    printf("\t%d", mimic ? mflag_has(mimic->mflag, MFLAG_CAMOUFLAGE) : -1);
    printf("\t%d\t%u", randint0(100000), messages_num());
    for (uint16_t i = 0; i < messages_num(); ++i)
        printf("\t%u:%u:%s", message_type(i), message_count(i), message_str(i));
    putchar('\n');
    return 0;
}
