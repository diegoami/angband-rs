#include "angband.h"
#include "cave.h"
#include "effect-handler.h"
#include "game-event.h"
#include "init.h"
#include "message.h"
#include "mon-msg.h"
#include "mon-timed.h"
#include "monster.h"
#include "object.h"
#include "player.h"
#include "project.h"
#include "source.h"
#include "trap.h"
#include "z-rand.h"
#include <inttypes.h>

enum origin_kind { NONE, TRAP, PLAYER, MONSTER, OBJECT, CHEST, EMPTY, ZERO, NEGATIVE };

static const char *origin_names[] = {
    "none", "trap", "player", "monster", "object", "chest", "empty", "zero", "negative"
};

static const struct {
    int slot;
    int x;
    int y;
    int sleep;
    bool aware;
} placements[] = {
    { 1, 39, 20,  5, false },
    { 2, 28, 20,  9, false },
    { 4, 34, 32,  7, false },
    { 5, 20, 21,  0, false },
    { 6, 10, 10, 12, true },
    { 7, 38, 20,  0, false },
    { 8, 40, 20,  8, false },
};

static struct trap trap = { .grid = { .x = 10, .y = 10 } };
static struct object object = { .grid = { .x = 50, .y = 50 } };
static struct chest_trap chest;
static unsigned message_events;

static struct source choose_origin(enum origin_kind kind)
{
    switch (kind) {
        case NONE: return source_none();
        case TRAP: return source_trap(&trap);
        case PLAYER: return source_player();
        case MONSTER: return source_monster(7);
        case OBJECT: return source_object(&object);
        case CHEST: return source_chest_trap(&chest);
        case EMPTY: return source_monster(3);
        case ZERO: return source_monster(0);
        case NEGATIVE: return source_monster(-3);
    }
    abort();
}

static void observe_message(game_event_type event, game_event_data *data, void *user)
{
    ++message_events;
}

static void probe_wake(enum origin_kind kind, uint32_t seed, bool quick, unsigned sight, bool awake)
{
    struct angband_constants constants = { .max_sight = sight };
    struct monster_race race = { .name = "Lumen" };
    struct monster monsters[9] = { {0} };
    struct chunk arena = { .monsters = monsters, .mon_max = N_ELEMENTS(monsters) };
    struct player_upkeep upkeep = { .health_who = &monsters[2], .redraw = 8 };
    struct player participant = { .grid = { .x = 20, .y = 20 }, .upkeep = &upkeep };
    z_info = &constants;
    player = &participant;
    cave = &arena;

    for (size_t i = 0; i < N_ELEMENTS(placements); ++i) {
        struct monster *monster = &monsters[placements[i].slot];
        monster->midx = placements[i].slot;
        monster->race = &race;
        monster->grid = loc(placements[i].x, placements[i].y);
        monster->m_timed[MON_TMD_SLEEP] = awake ? 0 : placements[i].sleep;
        mflag_on(monster->mflag, MFLAG_VISIBLE);
        if (placements[i].aware) mflag_on(monster->mflag, MFLAG_AWARE);
    }

    state_i = 0;
    Rand_state_init(seed);
    Rand_quick = quick;
    Rand_value = seed;
    messages_init();
    message_events = 0;
    event_add_handler(EVENT_MESSAGE, observe_message, NULL);

    effect_handler_context_t context = { .origin = choose_origin(kind) };
    bool result = effect_handler_WAKE(&context);
    show_monster_messages();
    uint32_t checkpoint = Rand_value;
    uint32_t state_index = state_i;
    int next = randint0(100000);

    printf("wake\t%s\t%" PRIu32 "\t%d\t%u\t%d\t%d\t%d\t%" PRIu32 "\t%" PRIu32 "\t%" PRIu32
           "\t%d\t%u\t%u\t%s\t", origin_names[kind], seed, quick, sight, awake, result, context.ident,
           (uint32_t)upkeep.redraw, checkpoint, state_index, next, (unsigned)messages_num(), message_events,
           messages_num() ? message_str(0) : "-");
    for (int i = 1; i < arena.mon_max; ++i) {
        if (i > 1) putchar(',');
        printf("%d:%d", monsters[i].m_timed[MON_TMD_SLEEP], mflag_has(monsters[i].mflag, MFLAG_AWARE));
    }
    putchar('\n');
    event_remove_handler(EVENT_MESSAGE, observe_message, NULL);
    messages_free();
}

int main(void)
{
    struct monster_race race = { .name = "Lumen" };
    struct monster monsters[9] = { {0} };
    struct chunk arena = { .monsters = monsters, .mon_max = N_ELEMENTS(monsters) };
    struct player participant = { .grid = { .x = 20, .y = 20 } };
    cave = &arena;
    player = &participant;
    monsters[7].race = &race;
    monsters[7].grid = loc(38, 20);
    for (enum origin_kind kind = NONE; kind <= NEGATIVE; ++kind) {
        struct loc grid = origin_get_loc(choose_origin(kind));
        printf("origin\t%s\t%d\t%d\n", origin_names[kind], grid.x, grid.y);
    }

    const uint32_t seeds[] = {0, 17, 103, 10000, UINT32_MAX};
    for (size_t i = 0; i < N_ELEMENTS(seeds); ++i) {
        probe_wake(PLAYER, seeds[i], true, 10, false);
        probe_wake(PLAYER, seeds[i], false, 10, false);
    }
    for (enum origin_kind kind = NONE; kind <= NEGATIVE; ++kind) {
        if (kind != PLAYER) probe_wake(kind, 17, true, 10, false);
    }
    probe_wake(PLAYER, 17, true, 0, false);
    probe_wake(PLAYER, 17, true, 10, true);
    probe_wake(NONE, 17, false, 1, false);

    cave = NULL;
    player = NULL;
    z_info = NULL;
    return 0;
}
