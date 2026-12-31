#include "angband.h"
#include "effect-handler.h"
#include "game-event.h"
#include "init.h"
#include "message.h"
#include "player-birth.h"
#include "player.h"
#include "z-file.h"
#include <inttypes.h>

static unsigned message_events;

static void observe_message(game_event_type event, game_event_data *data,
    void *user)
{
    ++message_events;
}

static void seed_rng(uint32_t seed)
{
    state_i = 0;
    Rand_state_init(seed);
    Rand_value = seed;
    Rand_quick = false;
}

static void prepare(int drained)
{
    int i;
    for (i = 0; i < STAT_MAX; ++i) {
        player->stat_cur[i] = (drained & (1 << i)) ? 5 + i : 12 + i;
        player->stat_max[i] = 12 + i;
    }
    player->upkeep->update = 0;
    player->upkeep->redraw = 0;
    messages_free();
    messages_init();
    message_events = 0;
    seed_rng(1701);
}

static void report(const char *scenario, int restored_input, int drained,
    bool result, bool ident)
{
    unsigned count = messages_num();
    int i;
    printf("%s\t%d\t%d\t%d\t%d\t%d\t%d\t%" PRId32 "\t%" PRIu32
           "\t%" PRIu32 "\t%u\t%u\t%d\t", scenario, restored_input,
        drained, result, ident, player->lev, player->max_lev, player->exp,
        player->upkeep->update, player->upkeep->redraw, count, message_events,
        randint0(1000000));
    for (i = 0; i < STAT_MAX; ++i) {
        if (i) putchar(',');
        printf("%d:%d", player->stat_cur[i], player->stat_max[i]);
    }
    for (i = (int)count - 1; i >= 0; --i) {
        printf("\t%d:%s", message_type((uint16_t)i), message_str((uint16_t)i));
    }
    putchar('\n');
}

int main(int argc, char **argv)
{
    int stat;
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    if (!dir_create(ANGBAND_DIR_USER)) return 2;
    init_angband();
    seed_rng(85);
    if (!player_make_simple("Human", "Warrior", "Restore")) return 3;
    event_add_handler(EVENT_MESSAGE, observe_message, NULL);
    puts("scenario\tinput\tdrained\tresult\tident\tlevel\tmax_level\texperience\tupdate\tredraw\tmessage_count\tevents\tnext_rng\tstats_cur_max\tmessages_oldest_first");
    for (stat = -1; stat <= STAT_MAX; ++stat) {
        effect_handler_context_t context = { .subtype = stat };
        bool result;
        prepare(0x1f);
        result = effect_handler_RESTORE_STAT(&context);
        report("direct-drained", stat, 0x1f, result, context.ident);
    }
    for (stat = 0; stat < STAT_MAX; ++stat) {
        effect_handler_context_t context = { .subtype = stat };
        bool result;
        prepare(0);
        result = effect_handler_RESTORE_STAT(&context);
        report("direct-unchanged", stat, 0, result, context.ident);
    }
    prepare(0x1f);
    player_exp_gain(player, 1);
    report("below-threshold", 1, 0x1f, true, false);
    prepare(0x15);
    player_exp_gain(player, 14);
    report("single-level", 14, 0x15, true, false);
    prepare(0x1f);
    player_exp_gain(player, 1000);
    report("multi-level", 1000, 0x1f, true, false);
    event_remove_handler(EVENT_MESSAGE, observe_message, NULL);
    cleanup_angband();
    return 0;
}
