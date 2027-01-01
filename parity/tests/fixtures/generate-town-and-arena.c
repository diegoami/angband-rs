#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "game-input.h"
#include "game-world.h"
#include "generate.h"
#include "init.h"
#include "message.h"
#include "mon-group.h"
#include "mon-timed.h"
#include "player.h"
#include "z-rand.h"
#include "z-util.h"
#include <setjmp.h>

static jmp_buf failed_generation;
static char trace[512];
static size_t trace_length;
static const char *failure;

static void record(char code)
{
    if (trace_length >= sizeof(trace) - 1) exit(4);
    trace[trace_length++] = code;
    trace[trace_length] = '\0';
}

static bool observe_break(bool user_event, int messaging)
{
    if (user_event || messaging) exit(5);
    record('b');
    return false;
}

static void observe_generation(game_event_type event, game_event_data *data, void *unused)
{
    (void)unused;
    if (event == EVENT_GEN_LEVEL_START) {
        if (streq(data->string, "town")) record('T');
        else if (streq(data->string, "arena")) record('A');
        else exit(6);
    } else if (event == EVENT_GEN_LEVEL_END) {
        record(data->flag ? '+' : '-');
    } else if (event == EVENT_MESSAGE && data->message.msg
        && streq(data->message.msg, "Generation restarted: too many monsters.")) {
        record('r');
    }
}

static void observe_quit(const char *error)
{
    if (!error || !streq(error, "cave_generate() failed 100 times!")) exit(7);
    failure = "cave_generate() failed 100 times!";
    longjmp(failed_generation, 1);
}

static void print_tile_run(const struct square *tile, size_t count)
{
    if (!tile) return;
    printf("\t%zu:%u:%d:%d:", count, (unsigned)tile->feat, tile->mon, tile->light);
    for (size_t j = 0; j < SQUARE_SIZE; ++j) printf("%02x", (unsigned)tile->info[j]);
}

static bool same_tile(const struct square *a, const struct square *b)
{
    return a && a->feat == b->feat && a->mon == b->mon && a->light == b->light
        && !memcmp(a->info, b->info, SQUARE_SIZE);
}

static void print_chunk(const char *kind, struct chunk *c)
{
    if (!c) return;
    unsigned int occupied = 0;
    /* Match object_lists_check_integrity(): obj_max is the capacity boundary. */
    for (int i = 0; i < c->obj_max; ++i) occupied += c->objects[i] != NULL;
    printf("chunk\t%s\t%s\t%d\t%d\t%d\t%ld\t%u\t%u\t%u\t%u\t%u\n",
        kind, c->name ? c->name : "-", c->width, c->height, c->depth, (long)c->turn,
        (unsigned)c->obj_max, occupied, (unsigned)c->mon_max, (unsigned)c->mon_cnt,
        (unsigned)c->feeling);
    for (const struct connector *join = c->join; join; join = join->next) {
        printf("join\t%s\t%d\t%d\t%u\t", kind, join->grid.x, join->grid.y, (unsigned)join->feat);
        for (size_t j = 0; j < SQUARE_SIZE; ++j) printf("%02x", (unsigned)join->info[j]);
        putchar('\n');
    }

    printf("tiles\t%s", kind);
    const struct square *previous = NULL;
    size_t count = 0;
    for (int y = 0; y < c->height; ++y) {
        for (int x = 0; x < c->width; ++x) {
            const struct square *tile = square(c, loc(x, y));
            if (same_tile(previous, tile)) ++count;
            else {
                print_tile_run(previous, count);
                previous = tile;
                count = 1;
            }
        }
    }
    print_tile_run(previous, count);
    putchar('\n');
}

static void start_old_level(void)
{
    player->depth = 7;
    player->grid = loc(2, 2);
    cave = cave_new(7, 8);
    cave->depth = 7;
    player->cave = cave_new(7, 8);
    player->cave->depth = 7;
    square_set_feat(player->cave, player->grid, FEAT_FLOOR);
    square_set_mon(cave, player->grid, -1);

    struct monster *opponent = &cave->monsters[5];
    opponent->race = &r_info[1];
    opponent->midx = 5;
    opponent->grid = loc(4, 3);
    opponent->hp = 25;
    opponent->maxhp = 33;
    opponent->mspeed = 117;
    opponent->energy = 19;
    opponent->m_timed[MON_TMD_SLEEP] = 4;
    square_set_mon(cave, opponent->grid, opponent->midx);
    cave->mon_max = 6;
    cave->mon_cnt = 1;
    monster_group_start(cave, opponent, PRIMARY_GROUP);
    player->upkeep->health_who = opponent;
    player->upkeep->arena_level = true;
    character_dungeon = true;
}

int main(int argc, char **argv)
{
    if (argc != 3) return 1;
    const char *scenario = argv[2];
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    turn = 1;
    state_i = 0;
    Rand_state_init(17);
    Rand_quick = false;
    player->opts.opt[OPT_birth_levels_persist] = false;
    player->opts.opt[OPT_cheat_room] = false;
    check_break_hook = observe_break;
    quit_aux = observe_quit;
    event_add_handler(EVENT_GEN_LEVEL_START, observe_generation, NULL);
    event_add_handler(EVENT_GEN_LEVEL_END, observe_generation, NULL);
    event_add_handler(EVENT_MESSAGE, observe_generation, NULL);

    if (streq(scenario, "arena")) {
        start_old_level();
        turn = 348;
        player->upkeep->light_level = true;
    } else if (streq(scenario, "persistent-night")) {
        turn = z_info->day_length * 5 + 1;
        player->opts.opt[OPT_birth_levels_persist] = true;
        player->upkeep->light_level = true;
    } else if (streq(scenario, "exhausted-retries")) {
        z_info->level_monster_max = 1;
        z_info->town_monsters_day = 0;
        player->opts.opt[OPT_cheat_room] = true;
    } else if (!streq(scenario, "town-return")) return 3;

    player->noise_grid = loc(8, 9);
    if (!setjmp(failed_generation)) {
        prepare_next_level(player);
        if (streq(scenario, "town-return")) {
            turn = 348;
            player->noise_grid = loc(8, 9);
            prepare_next_level(player);
        }
    }

    printf("case\t%s\n", scenario);
    printf("flow\t%s\t%s\t%u\t%u\n", trace, failure ? failure : "-",
        (unsigned)messages_num(), (unsigned)message_count(0));
    printf("player\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%u\t%d\t%u\n",
        player->grid.x, player->grid.y, player->depth, character_dungeon,
        player->noise_grid.x, player->noise_grid.y, player->upkeep->light_level,
        player->upkeep->update, player->upkeep->redraw,
        player->upkeep->health_who ? player->upkeep->health_who->midx : 0,
        (unsigned)randint0(100000));
    print_chunk("actual", cave);
    print_chunk("known", player->cave);
    for (int i = 0; i < chunk_list_max; ++i) print_chunk("stored", chunk_list[i]);
    return 0;
}
