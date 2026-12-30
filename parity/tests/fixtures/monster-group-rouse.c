#include "angband.h"
#include "cave.h"
#include "game-event.h"
#include "message.h"
#include "mon-group.h"
#include "mon-msg.h"
#include "mon-timed.h"
#include "player.h"
#include "z-rand.h"
#include <inttypes.h>

#define MAP_SIDE 11
#define MONSTERS 9

static unsigned message_events;

static void observe_message(game_event_type event, game_event_data *data,
    void *user)
{
    ++message_events;
}

static void rouse(const char *scenario, uint32_t seed, bool quick, bool aware,
    bool reverse, bool self_sleep, bool empty)
{
    static const struct loc locations[MONSTERS] = {
        {0, 0}, {5, 5}, {6, 5}, {3, 5}, {5, 8}, {4, 4}, {5, 1}, {6, 4}, {9, 9}
    };
    struct feature terrain[2] = { {0} };
    struct square squares[MAP_SIDE][MAP_SIDE] = { { {0} } };
    struct square *rows[MAP_SIDE];
    struct monster_race race = { .name = "Lumen" };
    struct monster monsters[MONSTERS] = { {0} };
    struct mon_group_list_entry entries[MONSTERS - 2] = { {0} };
    struct monster_group group = { .index = 1, .leader = 1 };
    struct monster_group *groups[] = { NULL, &group };
    struct chunk room = {
        .height = MAP_SIDE, .width = MAP_SIDE, .squares = rows,
        .monsters = monsters, .mon_max = MONSTERS, .monster_groups = groups
    };
    struct player_upkeep upkeep = { .health_who = &monsters[2], .redraw = 8 };
    struct player observer = { .upkeep = &upkeep };
    size_t i;
    int next;

    f_info = terrain;
    cave = &room;
    player = &observer;
    flag_on(terrain[0].flags, TF_SIZE, TF_PROJECT);
    for (i = 0; i < MAP_SIDE; ++i) rows[i] = squares[i];
    squares[5][4].feat = 1;
    squares[6][5].feat = 1;
    for (i = 1; i < MONSTERS; ++i) {
        struct monster *monster = &monsters[i];
        monster->midx = (int16_t)i;
        monster->race = &race;
        monster->grid = locations[i];
        monster->m_timed[MON_TMD_SLEEP] = (i == 1 || i == 7) ? 0 : (int16_t)(5 + i);
        if (i != 5) mflag_on(monster->mflag, MFLAG_VISIBLE);
        if (i == 6) mflag_on(monster->mflag, MFLAG_AWARE);
    }
    monsters[1].group_info[PRIMARY_GROUP].index = 1;
    if (aware) mflag_on(monsters[1].mflag, MFLAG_AWARE);
    if (self_sleep) monsters[1].m_timed[MON_TMD_SLEEP] = 4;
    for (i = 0; i < N_ELEMENTS(entries); ++i) {
        entries[i].midx = 1 + (int)(reverse ? N_ELEMENTS(entries) - 1 - i : i);
        entries[i].next = i + 1 < N_ELEMENTS(entries) ? &entries[i + 1] : NULL;
    }
    if (!empty) group.member_list = entries;

    state_i = 0;
    Rand_state_init(seed);
    Rand_value = seed;
    Rand_quick = quick;
    messages_init();
    message_events = 0;
    event_add_handler(EVENT_MESSAGE, observe_message, NULL);
    monster_group_rouse(&room, &monsters[1]);
    show_monster_messages();
    next = randint0(1000000);
    printf("%s\t%" PRIu32 "\t%d\t%d\t%d\t%d\t%d\t%" PRIu32
           "\t%u\t%u\t%d\t%s\t", scenario, seed, quick, aware, reverse,
        self_sleep, empty, (uint32_t)upkeep.redraw, (unsigned)messages_num(),
        message_events, next, messages_num() ? message_str(0) : "-");
    for (i = 1; i < MONSTERS; ++i) {
        if (i > 1) putchar(',');
        printf("%d:%d", monsters[i].m_timed[MON_TMD_SLEEP],
            mflag_has(monsters[i].mflag, MFLAG_AWARE));
    }
    putchar('\n');
    event_remove_handler(EVENT_MESSAGE, observe_message, NULL);
    messages_free();
    player = NULL;
    cave = NULL;
    f_info = NULL;
}

int main(void)
{
    static const uint32_t seeds[] = {0, 1, 5, 17, 26, 28, 63, 103, 207, 10000, 29321, UINT32_MAX};
    size_t i;
    puts("scenario\tseed\tquick\taware\treverse\tself_sleep\tempty\tredraw\tmessage_count\tevents\tnext_rng\tlatest_message\tsleep_and_awareness");
    for (i = 0; i < N_ELEMENTS(seeds); ++i) {
        rouse("forward", seeds[i], true, true, false, false, false);
        rouse("reverse", seeds[i], true, true, true, false, false);
        rouse("complex", seeds[i], false, true, false, false, false);
    }
    rouse("unaware", 17, true, false, false, false, false);
    rouse("self-asleep", 17, true, true, false, true, false);
    rouse("empty", 17, true, true, false, false, true);
    return 0;
}
