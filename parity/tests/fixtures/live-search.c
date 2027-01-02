#include "angband.h"
#include "cave.h"
#include "game-world.h"
#include "game-event.h"
#include "obj-util.h"
#include "init.h"
#include "player.h"
#include "player-birth.h"
#include "player-timed.h"
#include "player-util.h"
#include "trap.h"

struct search_messages {
    int door;
    int chest;
    int order;
};

static void count_message(game_event_type event, game_event_data *data, void *user)
{
    struct search_messages *counts = user;
    if (streq(data->message.msg, "You have found a secret door.")) {
        ++counts->door;
        counts->order = counts->order * 10 + 1;
    }
    if (streq(data->message.msg, "You have discovered a trap on the chest!")) {
        ++counts->chest;
        counts->order = counts->order * 10 + 2;
    }
}

static void capture(uint32_t seed, int condition)
{
    const struct loc start = loc(3, 3);
    const struct loc hiding = loc(4, 3);
    const struct loc second_door = loc(2, 2);
    struct chunk *live = cave_new(7, 7);
    live->depth = 30;
    for (int y = 0; y < live->height; ++y) {
        for (int x = 0; x < live->width; ++x) {
            square_set_feat(live, loc(x, y), FEAT_FLOOR);
        }
    }
    if (condition < 7 || condition == 10 || condition == 13 || condition == 14) square_set_feat(live, hiding, FEAT_SECRET);
    if (condition == 14) square_set_feat(live, second_door, FEAT_SECRET);
    const struct loc chest_grid = loc(2, condition == 13 ? 2 : 4);
    struct object chest = { 0 };
    struct object known = { 0 };
    if (condition >= 5 && condition <= 13) {
        for (int i = 1; i < z_info->k_max; ++i) {
            if (k_info[i].tval == TV_CHEST) {
                chest.kind = &k_info[i];
                break;
            }
        }
        if (!chest.kind) quit("No chest kind in the stock catalogue");
        chest.tval = TV_CHEST;
        chest.sval = chest.kind->sval;
        chest.grid = chest_grid;
        chest.pval = condition == 9 ? -4 : condition == 10 ? 1 : 4;
        if (condition != 6) chest.known = &known;
        known.kind = chest.kind;
        known.pval = condition == 8 ? chest.pval : 0;
        if (condition == 7 || condition == 11) known.notice |= OBJ_NOTICE_IGNORE;
        square_set_obj(live, chest_grid, &chest);
    }
    player->unignoring = condition == 11;
    if (condition != 4 && condition != 12) sqinfo_on(square(live, start)->info, SQUARE_SEEN);
    cave = live;
    player->cave = cave_new(7, 7);
    player->depth = 30;
    player->grid = start;
    player->upkeep->running = 3;
    player->upkeep->notice = 0;
    player->upkeep->update = 0;
    player->upkeep->redraw = 0;
    memset(player->timed, 0, TMD_MAX * sizeof(*player->timed));
    if (condition == 1) player->timed[TMD_BLIND] = 4;
    if (condition == 2) player->timed[TMD_CONFUSED] = 4;
    if (condition == 3) player->timed[TMD_IMAGE] = 4;
    character_dungeon = true;
    state_i = 0;
    Rand_state_init(seed);
    Rand_quick = false;
    struct search_messages counts = { 0 };
    event_add_handler(EVENT_MESSAGE, count_message, &counts);
    search(player);
    event_remove_handler(EVENT_MESSAGE, count_message, &counts);
    printf("%u\t%d\t%u\t%d\t%d\t%u\t%u\t%u\t%d\t%d\t%d\t%d\t%u\t%d\n", (unsigned)seed, condition,
        (unsigned)square(live, hiding)->feat, square_door_power(live, hiding),
        player->upkeep->running, player->upkeep->update, player->upkeep->redraw,
        (unsigned)randint0(100000), chest.known ? known.pval : -1, counts.door, counts.chest, counts.order,
        (unsigned)square(live, second_door)->feat, square_door_power(live, second_door));
    square_set_obj(live, chest_grid, NULL);
    cave_free(live);
    cave = NULL;
    cave_free(player->cave);
    player->cave = NULL;
    character_dungeon = false;
}

int main(int argc, char **argv)
{
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    player_init(player);
    puts("seed\tcondition\tfeature\tlock\trunning\tupdate\tredraw\tnext_rng\tknown_chest_pval\tdoor_messages\tchest_messages\tmessage_order\tsecond_feature\tsecond_lock");
    const uint32_t seeds[] = { 1, 3, 7, 10, 17, 101, 2026, 65535 };
    for (size_t s = 0; s < N_ELEMENTS(seeds); ++s) {
        for (int condition = 0; condition < 15; ++condition) {
            capture(seeds[s], condition);
        }
    }
    cleanup_angband();
    return 0;
}
