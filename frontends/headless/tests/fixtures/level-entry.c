#include "cave.h"
#include "game-event.h"
#include "generate.h"
#include "message.h"
#include "target.h"

static game_event_type observed[] = {
    EVENT_SOUND, EVENT_PLAYERMOVED, EVENT_MAP, EVENT_INPUT_FLUSH, EVENT_MESSAGE_FLUSH,
    EVENT_NEW_LEVEL_DISPLAY, EVENT_HP, EVENT_MONSTERHEALTH, EVENT_INVENTORY, EVENT_EQUIPMENT,
    EVENT_END, EVENT_REFRESH, EVENT_MESSAGE,
};

static void record_event(game_event_type event, game_event_data *data, void *user)
{
    printf("%d,", event);
}

static void enter(int mode)
{
    player->upkeep->autosave = false;
    prepare_next_level(player);
    if (mode != 0) {
        player->opts.opt[OPT_use_sound] = true;
        player->energy = mode == 2 ? 200 : 20;
        target_set_location(1, 1);
        health_track(player->upkeep, cave_monster(cave, 1));
        player->upkeep->running = 3;
        player->max_lev = 0;
        if (mode == 3) player->upkeep->arena_level = true;
        if (mode == 4) {
            player->depth = 5;
            player->max_depth = 1;
            player->recall_depth = 2;
            player->opts.opt[OPT_birth_feelings] = true;
            cave->feeling = 52;
            cave->feeling_squares = z_info->feeling_need;
        }
    }
    printf("events\t");
    event_add_handler_set(observed, N_ELEMENTS(observed), record_event, NULL);
    on_new_level();
    event_remove_handler_set(observed, N_ELEMENTS(observed), record_event, NULL);
    putchar('\n');
    if (mode == 4) printf("last_message\t%s\n", message_str(0));
    printf("entered\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%u\t%u\t%u\t%u\n",
        player->energy, player->max_lev, player->max_depth, player->recall_depth, target_is_set(),
        player->upkeep->health_who ? player->upkeep->health_who->midx : 0,
        player->upkeep->only_partial, player->upkeep->running, player->upkeep->notice,
        player->upkeep->update, player->upkeep->redraw, (unsigned)randint0(100000));
}
