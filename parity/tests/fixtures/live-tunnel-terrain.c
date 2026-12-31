#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "player.h"
#include "player-birth.h"
#include "player-calcs.h"
#include "z-file.h"

/* PINNED_TUNNEL_HELPERS */

enum operation { TEST, REMOVE };
static const struct tunnel_case {
    enum operation operation;
    const char *name;
    int live;
    int known;
    bool seen;
    bool quiet;
} cases[] = {
    { .name = "missing memory cave", .live = FEAT_GRANITE, .known = -1 },
    { .name = "unknown granite", .live = FEAT_GRANITE, .known = FEAT_NONE },
    { .name = "unknown permanent rock", .live = FEAT_PERM, .known = FEAT_NONE },
    { .name = "known permanent rock", .live = FEAT_PERM, .known = FEAT_PERM },
    { .name = "permanent rock remembered as granite", .live = FEAT_PERM, .known = FEAT_GRANITE },
    { .name = "permanent rock remembered as floor", .live = FEAT_PERM, .known = FEAT_FLOOR },
    { .name = "permanent rock remembered as door", .live = FEAT_PERM, .known = FEAT_CLOSED },
    { .name = "known floor", .live = FEAT_FLOOR, .known = FEAT_FLOOR },
    { .name = "floor remembered as granite", .live = FEAT_FLOOR, .known = FEAT_GRANITE },
    { .name = "floor remembered as permanent rock", .live = FEAT_FLOOR, .known = FEAT_PERM },
    { .name = "open door remembered as closed", .live = FEAT_OPEN, .known = FEAT_CLOSED, .seen = true },
    { .name = "lava remembered as rubble", .live = FEAT_LAVA, .known = FEAT_RUBBLE },
    { .name = "granite remembered as floor", .live = FEAT_GRANITE, .known = FEAT_FLOOR },
    { .name = "closed door remembered as open", .live = FEAT_CLOSED, .known = FEAT_OPEN },
    { .name = "known secret door", .live = FEAT_SECRET, .known = FEAT_SECRET },
    { .name = "known passable rubble", .live = FEAT_PASS_RUBBLE, .known = FEAT_PASS_RUBBLE },
    { .operation = REMOVE, .name = "reject floor", .live = FEAT_FLOOR, .known = FEAT_GRANITE },
    { .operation = REMOVE, .name = "reject open door", .live = FEAT_OPEN, .known = FEAT_CLOSED },
    { .operation = REMOVE, .name = "reject permanent rock", .live = FEAT_PERM, .known = FEAT_PERM },
    { .operation = REMOVE, .name = "reject lava", .live = FEAT_LAVA, .known = FEAT_LAVA },
    { .operation = REMOVE, .name = "remove unseen granite", .live = FEAT_GRANITE, .known = FEAT_GRANITE },
    { .operation = REMOVE, .name = "remove seen granite", .live = FEAT_GRANITE, .known = FEAT_GRANITE, .seen = true },
    { .operation = REMOVE, .name = "remove granite quietly", .live = FEAT_GRANITE, .known = FEAT_GRANITE, .quiet = true },
    { .operation = REMOVE, .name = "remove unseen secret door", .live = FEAT_SECRET, .known = FEAT_GRANITE },
    { .operation = REMOVE, .name = "remove seen closed door", .live = FEAT_CLOSED, .known = FEAT_CLOSED, .seen = true },
    { .operation = REMOVE, .name = "remove unknown closed door", .live = FEAT_CLOSED, .known = FEAT_NONE },
    { .operation = REMOVE, .name = "remove seen passable rubble", .live = FEAT_PASS_RUBBLE, .known = FEAT_PASS_RUBBLE, .seen = true },
    { .operation = REMOVE, .name = "remove unseen quartz vein", .live = FEAT_QUARTZ_K, .known = FEAT_QUARTZ_K },
};

static char events[8];
static size_t event_count;

static void observe(game_event_type event, game_event_data *data, void *user)
{
    (void)user;
    if (event_count == sizeof(events) - 1) abort();
    if (event == EVENT_MAP) {
        if (data->point.x != 2 || data->point.y != 1) abort();
        events[event_count++] = 'r';
    } else if (event == EVENT_SOUND) {
        if (data->message.type != MSG_DIG || data->message.msg) abort();
        events[event_count++] = 's';
    } else {
        if (event != EVENT_MESSAGE || data->message.type != MSG_GENERIC || !data->message.msg) abort();
        events[event_count++] = 'm';
    }
}

static void capture_case(const struct tunnel_case *test)
{
    struct loc grid = loc(2, 1);
    cave = cave_new(4, 5);
    player->cave = test->known < 0 ? NULL : cave_new(4, 5);
    character_dungeon = true;
    cave->squares[grid.y][grid.x].feat = (uint8_t)test->live;
    cave->feat_count[test->live] = 1;
    if (player->cave) player->cave->squares[grid.y][grid.x].feat = (uint8_t)test->known;
    if (test->seen) sqinfo_on(square(cave, grid)->info, SQUARE_SEEN);
    player->upkeep->update = PU_BONUS;
    player->upkeep->redraw = PR_TITLE;
    OPT(player, use_sound) = !test->quiet;
    messages_free();
    messages_init();
    event_count = 0;

    bool result = test->operation == REMOVE ? twall(grid) : do_cmd_tunnel_test(player, grid);
    events[event_count] = '\0';
    const char *message = message_str(0);
    const int known = player->cave ? square(player->cave, grid)->feat : -1;
    printf("%s\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%u\t%s\t%u\t%s\n",
        test->name, test->operation == REMOVE ? "remove" : "test", test->live, test->known,
        test->seen, !test->quiet, result, (int)square(cave, grid)->feat, known,
        cave->feat_count[test->live], cave->feat_count[FEAT_FLOOR],
        (unsigned)player->upkeep->update, (unsigned)player->upkeep->redraw,
        event_count ? events : "-", (unsigned)messages_num(), *message ? message : "-");
    if (player->cave) cave_free(player->cave);
    player->cave = NULL;
    cave_free(cave);
    cave = NULL;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 2;
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER) || !init_angband()) return 2;
    player_init(player);
    event_add_handler(EVENT_MESSAGE, observe, NULL);
    event_add_handler(EVENT_SOUND, observe, NULL);
    event_add_handler(EVENT_MAP, observe, NULL);
    puts("case\toperation\tlive\tknown\tseen\tsound\tresult\tlive_after\tknown_after"
        "\tlive_count\tfloor_count\tupdate\tredraw\tevents\tmessage_count\tmessage");
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) capture_case(&cases[i]);
    cleanup_angband();
    return 0;
}
