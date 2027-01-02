#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "game-world.h"
#include "init.h"
#include "message.h"
#include "player.h"
#include "player-birth.h"
#include "trap.h"

static struct trap_kind kinds[] = {
    { 0 }, { .name = "alpha mechanism" }, { .name = "beta mechanism" },
};
static char events[8];
static size_t event_count;

static void observe(game_event_type event, game_event_data *data, void *user)
{
    (void)user;
    if (event_count == sizeof(events) - 1) abort();
    if (event == EVENT_MAP && (data->point.x != 1 || data->point.y != 1)) abort();
    events[event_count++] = event == EVENT_MAP ? 'r' : 'm';
}

static void push_trap(struct chunk *chunk, struct loc grid, int kind, int timeout,
        bool visible, bool player_trap)
{
    struct trap *trap = mem_zalloc(sizeof(*trap));
    trap->kind = &kinds[kind];
    trap->t_idx = kind;
    trap->grid = grid;
    trap->timeout = timeout;
    if (visible) trf_on(trap->flags, TRF_VISIBLE);
    if (player_trap) trf_on(trap->flags, TRF_TRAP);
    trap->next = square(chunk, grid)->trap;
    square_set_trap(chunk, grid, trap);
    sqinfo_on(square(chunk, grid)->info, SQUARE_TRAP);
}

static void print_traps(const struct square *tile)
{
    if (!tile->trap) putchar('-');
    for (const struct trap *trap = tile->trap; trap; trap = trap->next) {
        printf("%u:%u", (unsigned)trap->t_idx, (unsigned)trap->timeout);
        if (trap->next) putchar(',');
    }
}

static void capture(bool caller, bool active, bool seen, bool visible, bool player_trap,
        bool occupied, bool notify, int index, int time)
{
    struct loc grid = loc(1, 1);
    struct chunk *chunk = cave_new(3, 3);
    cave = active ? chunk : NULL;
    player->cave = cave_new(3, 3);
    if (seen) sqinfo_on(square(chunk, grid)->info, SQUARE_SEEN);
    if (occupied) {
        push_trap(chunk, grid, 1, 5, false, false);
        push_trap(chunk, grid, 2, 7, false, false);
        push_trap(chunk, grid, 1, 3, visible, player_trap);
    }
    push_trap(player->cave, grid, 2, 99, true, true);
    player->upkeep->redraw = 0;
    event_count = 0;
    messages_free();
    messages_init();

    int changed = -1;
    if (caller) {
        square_disable_trap(chunk, grid);
    } else {
        changed = square_set_trap_timeout(chunk, grid, notify, index, time);
    }
    events[event_count] = '\0';
    const struct square *known = square(player->cave, grid);
    printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t", caller, active, seen, visible,
        player_trap, occupied, notify, index, time, changed);
    print_traps(square(chunk, grid));
    putchar('\t');
    print_traps(known);
    printf("\t%d\t%u\t%s\t", sqinfo_has(known->info, SQUARE_TRAP) ? 1 : 0,
        player->upkeep->redraw, event_count ? events : "-");
    if (!messages_num()) putchar('-');
    for (uint16_t age = 0; age < messages_num(); ++age) {
        if (age) putchar('|');
        printf("%u:%s", (unsigned)message_count(age), message_str(age));
    }
    putchar('\n');
    cave = NULL;
    cave_free(chunk);
    cave_free(player->cave);
    player->cave = NULL;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    player_init(player);
    event_add_handler(EVENT_MESSAGE, observe, NULL);
    event_add_handler(EVENT_MAP, observe, NULL);
    puts("caller\tactive\tseen\tvisible\tplayer_trap\toccupied\tnotify\tindex\ttime"
        "\tchanged\ttimers\tknown\tknown_mark\tredraw\tevents\tmessages");
    const int cases[][9] = {
        { 0, 1, 1, 1, 1, 1, 1, -1, 12 },
        { 0, 1, 1, 1, 1, 1, 1, 1, 300 },
        { 0, 1, 0, 1, 1, 1, 0, 2, -1 },
        { 0, 1, 1, 1, 1, 1, 1, 9, 5 },
        { 0, 1, 1, 0, 1, 1, 0, -2, 0 },
        { 0, 1, 1, 1, 1, 0, 1, -1, 12 },
        { 0, 0, 1, 1, 1, 1, 1, 2, 7 },
        { 1, 1, 1, 1, 1, 1, 0, 0, 0 },
        { 1, 1, 1, 1, 0, 1, 0, 0, 0 },
    };
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
        const int *c = cases[i];
        capture(c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8]);
    }
    event_remove_handler(EVENT_MAP, observe, NULL);
    event_remove_handler(EVENT_MESSAGE, observe, NULL);
    cleanup_angband();
    return 0;
}
