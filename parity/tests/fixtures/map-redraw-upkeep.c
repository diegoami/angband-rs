#include "angband.h"
#include "game-event.h"
#include "game-input.h"
#include "game-world.h"
#include "player.h"
#include "player-calcs.h"

static bool visible;
static unsigned map_updates;

static bool show_map(void)
{
    return visible;
}

static void update_map(game_event_type event, game_event_data *data, void *user)
{
    (void)user;
    if (event != EVENT_MAP || !data || data->point.x != -1 || data->point.y != -1) abort();
    ++map_updates;
    player->upkeep->redraw |= PR_REFRESH_MAP;
}

static void capture(bool generated, bool shown, int resting, uint32_t redraw)
{
    struct player_upkeep upkeep = { .resting = resting, .redraw = redraw };
    struct player subject = { .upkeep = &upkeep };
    player = &subject;
    character_generated = generated;
    visible = shown;
    map_updates = 0;
    redraw_stuff(player);
    printf("%d\t%d\t%d\t%u\t%u\t%u\n", generated, shown, resting, redraw, map_updates, upkeep.redraw);
    player = NULL;
}

int main(void)
{
    map_is_visible_hook = show_map;
    event_add_handler(EVENT_MAP, update_map, NULL);
    puts("generated\tvisible\tresting\tinitial_redraw\tmap_updates\tfinal_redraw");
    capture(true, true, 0, PR_MAP);
    capture(true, true, 0, PR_MAP | PR_REFRESH_MAP);
    capture(true, false, 0, PR_MAP | PR_INVEN);
    capture(false, true, 0, PR_MAP | PR_INVEN);
    capture(true, true, 0, PR_HP);
    capture(true, true, 0, 0);
    capture(true, true, 1, PR_HP);
    capture(true, true, 1, PR_MAP);
    event_remove_handler(EVENT_MAP, update_map, NULL);
    map_is_visible_hook = NULL;
    return 0;
}
