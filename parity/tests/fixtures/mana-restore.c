#include "angband.h"
#include "game-event.h"
#include "message.h"
#include "player.h"

static int notices;

static void observe_message(game_event_type event, game_event_data *data, void *user)
{
    (void)user;
    if (event != EVENT_MESSAGE || !data || data->message.type != MSG_GENERIC) exit(2);
    ++notices;
}

int main(void)
{
    const int states[][2] = {
        {0, 0}, {0, 8}, {-3, 10}, {3, 10}, {9, 10}, {10, 10}, {12, 10},
        {0, 32767}, {32766, 32767}, {-32768, 0}
    };
    const int amounts[] = {-32768, -20, -1, 0, 1, 3, 11, 32767};
    puts("mana\tmax\tfraction\tredraw\tamount\tchanged\tnew_mana\tnew_fraction\tnew_redraw\tnotices\tmessage");
    event_add_handler(EVENT_MESSAGE, observe_message, NULL);
    for (size_t i = 0; i < N_ELEMENTS(states); ++i) {
        for (size_t j = 0; j < N_ELEMENTS(amounts); ++j) {
            uint16_t fraction = 65535 - (i * 331 + j * 57);
            uint32_t redraw = i & 1 ? 0x00400002 : 0;
            struct player_upkeep upkeep = { .redraw = redraw };
            struct player p = {
                .csp = states[i][0], .msp = states[i][1], .csp_frac = fraction,
                .upkeep = &upkeep
            };
            messages_init();
            notices = 0;
            bool changed = player_restore_mana(&p, amounts[j]);
            printf("%d\t%d\t%u\t%u\t%d\t%d\t%d\t%u\t%u\t%d\t%s\n",
                states[i][0], states[i][1], fraction, redraw, amounts[j],
                changed, p.csp, p.csp_frac, p.upkeep->redraw, notices, message_str(0));
            messages_free();
        }
    }
    event_remove_handler(EVENT_MESSAGE, observe_message, NULL);
    return 0;
}
