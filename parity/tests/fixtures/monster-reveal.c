/* Exercise monster reveals against synthetic terrain, lore and disguises. */
#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "mon-lore.h"
#include "mon-util.h"
#include "obj-pile.h"
#include "player-timed.h"

struct reveal_case {
    const char *name;
    bool camouflaged, disguise, remembered, seen, keep, memory;
    int light;
};

static void count_map(game_event_type event, game_event_data *data, void *user)
{
    int *maps = user;
    ++*maps;
}

static void dispose(struct chunk *level, struct loc spot)
{
    level->squares[spot.y][spot.x].obj = NULL;
    for (int i = 1; i < level->obj_max; ++i) {
        if (level->objects[i]) object_free(level->objects[i]);
        level->objects[i] = NULL;
    }
    cave_free(level);
}

static void run(const struct reveal_case *test)
{
    struct feature terrain[FEAT_MAX] = { 0 };
    struct object_base base = { .max_stack = 8 };
    struct object_kind kind = { .tval = TV_LIGHT, .sval = 1, .name = "& Test lamp~",
        .base = &base, .aware = true };
    struct monster_base monster_base = { 0 };
    struct monster_race race = { .ridx = 0, .base = &monster_base, .light = test->light };
    struct monster_blow blows[1] = { { 0 } };
    bool blow_known[1] = { false };
    struct monster_lore lore = { .blows = blows, .blow_known = blow_known };
    struct player_upkeep upkeep = { 0 };
    int16_t timed[TMD_MAX] = { 0 };
    struct object learned = { 0 };
    struct chunk *live = cave_new(7, 7);
    struct chunk *memory = test->memory ? cave_new(7, 7) : NULL;
    struct loc spot = loc(4, 3);
    struct player actor = { .grid = loc(3, 3), .cave = memory, .upkeep = &upkeep,
        .obj_k = &learned, .timed = timed };
    f_info = terrain;
    flag_on(terrain[FEAT_FLOOR].flags, TF_SIZE, TF_LOS);
    flag_on(terrain[FEAT_FLOOR].flags, TF_SIZE, TF_PROJECT);
    l_list = &lore;
    player = &actor;
    cave = live;
    character_dungeon = true;
    rf_on(race.flags, RF_UNAWARE);
    if (test->keep) rf_on(race.flags, RF_MIMIC_INV);
    struct monster *mon = &live->monsters[1];
    *mon = (struct monster) { .race = &race, .grid = spot, .cdis = 1, .midx = 1 };
    live->mon_max = 2;
    live->squares[spot.y][spot.x].mon = 1;
    live->squares[spot.y][spot.x].feat = FEAT_FLOOR;
    live->squares[actor.grid.y][actor.grid.x].feat = FEAT_FLOOR;
    if (test->seen) {
        sqinfo_on(square(live, spot)->info, SQUARE_SEEN);
        sqinfo_on(square(live, spot)->info, SQUARE_VIEW);
    }
    if (test->camouflaged) mflag_on(mon->mflag, MFLAG_CAMOUFLAGE);
    if (test->disguise) {
        struct object *item = object_new();
        *item = (struct object) { .oidx = 1, .grid = spot, .kind = &kind,
            .tval = kind.tval, .sval = kind.sval, .number = 1, .mimicking_m_idx = 1 };
        live->objects[1] = item;
        live->squares[spot.y][spot.x].obj = item;
        mon->mimicked_obj = item;
        if (test->remembered) {
            struct object *known = object_new();
            *known = *item;
            known->mimicking_m_idx = 0;
            item->known = known;
            memory->objects[1] = known;
            memory->squares[spot.y][spot.x].obj = known;
        }
    }
    messages_init();
    int maps = 0;
    event_add_handler(EVENT_MAP, count_map, &maps);

    become_aware(live, mon);

    printf("%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%lu\t%lu\t%d\t%d\t%s\n",
        test->name, test->camouflaged, test->disguise, test->remembered, test->seen,
        test->keep, test->memory, test->light, mflag_has(mon->mflag, MFLAG_CAMOUFLAGE),
        rf_has(lore.flags, RF_UNAWARE), mon->mimicked_obj != NULL,
        square(live, spot)->obj != NULL, live->objects[1] != NULL,
        memory && square(memory, spot)->obj, memory && memory->objects[1],
        mon->held_obj ? mon->held_obj->number : 0,
        mon->held_obj && mon->held_obj->known, mflag_has(mon->mflag, MFLAG_VISIBLE),
        kind.everseen, (unsigned long)upkeep.update, (unsigned long)upkeep.redraw,
        maps, messages_num(), message_str(0));
    event_remove_handler(EVENT_MAP, count_map, &maps);
    messages_free();
    cave = NULL;
    player = NULL;
    dispose(live, spot);
    if (memory) dispose(memory, spot);
}

int main(void)
{
    struct angband_constants constants = { .mon_blows_max = 1, .level_monster_max = 3,
        .max_sight = 6, .max_range = 6 };
    z_info = &constants;
    const struct reveal_case cases[] = {
        { "already-aware", false, false, false, false, false, true, 2 },
        { "hidden-no-item", true, false, false, false, false, true, 0 },
        { "light-no-item", true, false, false, false, false, true, 2 },
        { "no-memory", true, false, false, false, false, false, 0 },
        { "seen-remove", true, true, true, true, false, true, 0 },
        { "seen-keep", true, true, true, true, true, true, 2 },
        { "unseen-remove", true, true, true, false, false, true, 0 },
        { "unseen-keep", true, true, true, false, true, true, 2 },
        { "unseen-unremembered", true, true, false, false, true, true, 0 },
    };
    puts("case\tcamo\tdisguise\tknown\tseen\tkeep\tmemory\tlight\tfinal_camo\tlearned\tlinked_mimic\tfloor_item\tlive_original\tremembered_floor\tremembered_original\theld_count\theld_known\tvisible\teverseen\tupdate\tredraw\tmaps\tmessages\tmessage");
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) run(&cases[i]);
    return 0;
}
