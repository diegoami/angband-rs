#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "player.h"
#include "savefile.h"
#include "z-quark.h"

static char trace[8];
static size_t trace_length;

static void observe_event(game_event_type event, game_event_data *data, void *user)
{
    (void)user;
    if (trace_length >= sizeof(trace) - 1) exit(2);
    switch (event) {
    case EVENT_INITSTATUS:
        if (!data || data->message.type != MSG_BIRTH ||
            strcmp(data->message.msg, "Savefile is corrupted -- incorrect file header.")) exit(3);
        trace[trace_length++] = 'B';
        break;
    case EVENT_INVENTORY: trace[trace_length++] = 'I'; break;
    case EVENT_EQUIPMENT: trace[trace_length++] = 'E'; break;
    default: exit(4);
    }
    trace[trace_length] = '\0';
}

static void run(const char *name, const char *path, bool good_header, bool dead,
                bool cheat_death, bool dungeon, bool with_cave, struct loc origin)
{
    struct object_kind kind = { .kidx = 1, .tval = TV_FLASK };
    struct object remembered = {
        .kind = &kind, .tval = TV_FLASK, .number = 1, .pval = 7,
        .notice = OBJ_NOTICE_ASSESSED,
    };
    struct object gear = {
        .kind = &kind, .tval = TV_FLASK, .number = 1, .pval = 23,
        .known = &remembered,
    };
    struct object learned = { 0 };
    struct player_upkeep upkeep = { 0 };
    struct player actor = {
        .grid = { 2, 1 }, .noise_grid = origin, .noise_falloff = 2,
        .is_dead = dead, .chp = dead ? -3 : 12, .mhp = 37, .noscore = 0x0010,
        .upkeep = &upkeep, .obj_k = &learned, .gear = &gear, .gear_k = &remembered,
    };
    player = &actor;
    character_generated = false;
    character_dungeon = dungeon;
    trace[0] = '\0';
    trace_length = 0;

    cave = with_cave ? cave_new(7, 9) : NULL;
    if (cave) {
        for (int y = 0; y < cave->height; ++y) {
            for (int x = 0; x < cave->width; ++x) {
                bool edge = x == 0 || y == 0 || x == cave->width - 1 || y == cave->height - 1;
                cave->squares[y][x].feat = edge ? FEAT_PERM : (x == 4 && y != 5 ? FEAT_GRANITE : FEAT_FLOOR);
                cave->noise.grids[y][x] = edge ? 77 : 88;
            }
        }
    }

    FILE *file = fopen(path, "wb");
    if (!file || fwrite(good_header ? "SaveVNLA" : "Bad!VNLA", 1, 8, file) != 8 || fclose(file)) exit(5);
    bool ok = savefile_load(path, cheat_death);
    printf("%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%d\t%d\t%d\t%d\t%d\t%u\t%s\t",
        name, good_header, dead, cheat_death, dungeon, with_cave, origin.x, origin.y,
        ok, actor.is_dead, actor.chp, (unsigned)actor.noscore, character_generated,
        upkeep.playing, remembered.pval, actor.noise_grid.x, actor.noise_grid.y,
        (unsigned)actor.noise_falloff, trace);
    if (cave) {
        for (int y = 0; y < cave->height; ++y) {
            for (int x = 0; x < cave->width; ++x) {
                printf("%s%u", y == 0 && x == 0 ? "" : ",", (unsigned)cave->noise.grids[y][x]);
            }
        }
        cave_free(cave);
        cave = NULL;
    } else {
        putchar('-');
    }
    putchar('\n');
    player = NULL;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    static struct angband_constants constants = {
        .ordinary_kind_max = 2, .level_monster_max = 2, .max_hearing = 20,
    };
    static struct feature features[FEAT_MAX];
    z_info = &constants;
    f_info = features;
    quarks_init();
    flag_on(features[FEAT_PERM].flags, TF_SIZE, TF_NO_FLOW);
    flag_on(features[FEAT_GRANITE].flags, TF_SIZE, TF_NO_FLOW);
    event_add_handler(EVENT_INITSTATUS, observe_event, NULL);
    event_add_handler(EVENT_INVENTORY, observe_event, NULL);
    event_add_handler(EVENT_EQUIPMENT, observe_event, NULL);
    char path[1024];
    int size = snprintf(path, sizeof(path), "%s/readable-save", argv[1]);
    if (size < 0 || (size_t)size >= sizeof(path)) return 6;

    puts("case\tgood_header\tdead_in\tcheat\tdungeon\tcave\torigin_x\torigin_y\tok\tdead\thp\tnoscore\tgenerated\tplaying\tpval\tnoise_x\tnoise_y\tfalloff\tevents\theatmap");
    run("living-valid", path, true, false, false, true, true, loc(6, 2));
    run("living-rejected", path, false, false, false, true, true, loc(6, 2));
    run("dead-valid", path, true, true, false, true, true, loc(6, 2));
    run("dead-rejected", path, false, true, false, true, true, loc(6, 2));
    run("cheat-valid", path, true, true, true, true, true, loc(6, 2));
    run("cheat-rejected", path, false, true, true, true, true, loc(6, 2));
    run("already-alive", path, true, false, true, true, true, loc(6, 2));
    run("town", path, true, false, false, false, true, loc(6, 2));
    run("no-cave", path, true, false, false, false, false, loc(6, 2));
    run("unset-origin", path, true, false, false, true, true, loc(0, 0));
    run("nonzero-edge", path, true, false, false, true, true, loc(0, 2));
    run("out-of-bounds", path, true, false, false, true, true, loc(9, 3));
    run("negative-origin", path, true, false, false, true, true, loc(-1, 4));

    event_remove_handler(EVENT_INITSTATUS, observe_event, NULL);
    event_remove_handler(EVENT_INVENTORY, observe_event, NULL);
    event_remove_handler(EVENT_EQUIPMENT, observe_event, NULL);
    quarks_free();
    return 0;
}
