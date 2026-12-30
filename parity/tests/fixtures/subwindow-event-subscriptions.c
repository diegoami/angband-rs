#include "angband.h"
#include "game-event.h"
#include "ui-term.h"
#include <inttypes.h>

static unsigned current_bit;
static unsigned phase;
static struct { int win_idx; } minimap_data[ANGBAND_TERM_MAX];

static int window_user(const void *user)
{
    if (user == &minimap_data[2]) return 100 + minimap_data[2].win_idx;
    if (user == &minimap_data[5]) return 100 + minimap_data[5].win_idx;
    if (user == angband_term[2]) return 2;
    if (user == angband_term[5]) return 5;
    return -1;
}

#define SCOPED_HANDLER(name, renderer) \
    static void name(game_event_type event, game_event_data *data, void *user) \
    { printf("%u\t%u\t%d\t%d\t%d\n", current_bit, phase, (int)event, renderer, window_user(user)); }

SCOPED_HANDLER(update_inven_subwindow, 0)
SCOPED_HANDLER(update_equip_subwindow, 1)
SCOPED_HANDLER(update_player0_subwindow, 2)
SCOPED_HANDLER(update_player1_subwindow, 3)
SCOPED_HANDLER(update_player_compact_subwindow, 4)
SCOPED_HANDLER(update_minimap_subwindow, 5)
SCOPED_HANDLER(update_messages_subwindow, 6)
SCOPED_HANDLER(update_maps, 7)
SCOPED_HANDLER(flush_subwindow, 8)
SCOPED_HANDLER(update_monster_subwindow, 9)
SCOPED_HANDLER(update_object_subwindow, 10)
SCOPED_HANDLER(update_monlist_subwindow, 11)
SCOPED_HANDLER(update_itemlist_subwindow, 12)
SCOPED_HANDLER(update_topbar_subwindow, 13)

/* PINNED_WINDOW_SUBSCRIPTIONS */

static void signal_events(void)
{
    const game_event_type events[] = {
        EVENT_INVENTORY, EVENT_EQUIPMENT, EVENT_RACE_CLASS, EVENT_PLAYERTITLE,
        EVENT_EXPERIENCE, EVENT_PLAYERLEVEL, EVENT_GOLD, EVENT_STATS, EVENT_HP,
        EVENT_MANA, EVENT_AC, EVENT_MONSTERHEALTH, EVENT_PLAYERSPEED,
        EVENT_DUNGEONLEVEL, EVENT_STUDYSTATUS, EVENT_STATUS,
        EVENT_DETECTIONSTATUS, EVENT_STATE, EVENT_FEELING, EVENT_LIGHT,
        EVENT_MAP, EVENT_END, EVENT_MONSTERTARGET, EVENT_OBJECTTARGET,
        EVENT_MONSTERLIST, EVENT_ITEMLIST,
    };
    for (size_t i = 0; i < N_ELEMENTS(events); i++) event_signal(events[i]);
}

int main(void)
{
    term windows[2] = {0};
    angband_term[2] = &windows[0];
    angband_term[5] = &windows[1];
    puts("bit\tphase\tevent\trenderer\twindow");
    for (current_bit = 0; current_bit <= 15; current_bit++) {
        const uint32_t flag = UINT32_C(1) << current_bit;
        event_remove_all_handlers();
        subwindow_flag_changed(2, flag, true);
        subwindow_flag_changed(5, flag, true);
        phase = 0;
        signal_events();
        subwindow_flag_changed(2, flag, false);
        phase = 1;
        signal_events();
        subwindow_flag_changed(5, flag, false);
        phase = 2;
        signal_events();
    }
    angband_term[2] = NULL;
    angband_term[5] = NULL;
    event_remove_all_handlers();
    return 0;
}
