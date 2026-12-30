#include "angband.h"
#include "effect-handler.h"
#include "game-event.h"
#include "message.h"
#include "player.h"
#include "z-rand.h"
#include <inttypes.h>

static unsigned message_events;

static void observe_message(game_event_type event, game_event_data *data, void *user)
{
    ++message_events;
}

int main(void)
{
    const struct {
        const char *name;
        uint32_t seed;
        int16_t hp;
        int16_t maximum;
        uint16_t fraction;
        uint32_t redraw;
        bool ident;
        random_value value;
    } cases[] = {
        { "full", 17, 60, 60, 37, 8, false, { 100, 3, 7, 50 } },
        { "above-max", 17, 61, 60, 37, 8, true, { 100, 3, 7, 50 } },
        { "zero", 17, 59, 60, 42, 8, false, { 0, 0, 0, 0 } },
        { "percentage-rounds-zero", 17, 59, 60, 54, 8, true, { 0, 2, 0, 99 } },
        { "negative", 17, 40, 60, 61, 8, false, { -5, 0, 0, -100 } },
        { "one", 17, 10, 120, 117, 2, false, { 1, 0, 0, 0 } },
        { "four", 17, 10, 120, 117, 2, false, { 4, 0, 0, 0 } },
        { "five", 17, 10, 120, 117, 2, true, { 5, 0, 0, 0 } },
        { "fourteen", 17, 10, 120, 117, 2, false, { 14, 0, 0, 0 } },
        { "fifteen", 17, 10, 120, 117, 2, false, { 15, 0, 0, 0 } },
        { "thirty-four", 17, 10, 120, 117, 2, false, { 34, 0, 0, 0 } },
        { "thirty-five", 17, 10, 120, 117, 2, false, { 35, 0, 0, 0 } },
        { "exact-cap", 17, 115, 120, 501, 2, false, { 5, 0, 0, 0 } },
        { "over-heal", 17, 119, 120, 501, 2, false, { 35, 0, 0, 0 } },
        { "percentage", 17, 17, 120, 501, 64, false, { 1, 0, 0, 30 } },
        { "percentage-wins-after-roll", 17, 10, 120, 52, 4, false, { 1, 3, 6, 40 } },
        { "different-roll", 101, 10, 120, 52, 4, false, { 1, 3, 6, 40 } },
        { "minimum-wins", 17, 25, 120, 81, 4, false, { 15, 3, 6, 10 } },
        { "rolled-no-op", 101, 25, 120, 81, 4, false, { -100, 3, 6, 0 } },
        { "negative-hp", 101, -5, 50, 1234, 128, false, { 0, 0, 0, 80 } },
    };

    puts("case\tseed\thp\tmax\tfraction\tredraw\tident\tbase\tdice\tsides\tbonus\treturned\t"
        "out_hp\tout_fraction\tout_redraw\tout_ident\tmessages\tevents\tnext\tmessage");
    for (size_t i = 0; i < N_ELEMENTS(cases); ++i) {
        struct player_upkeep upkeep = { .redraw = cases[i].redraw };
        struct player subject = {
            .chp = cases[i].hp,
            .mhp = cases[i].maximum,
            .chp_frac = cases[i].fraction,
            .upkeep = &upkeep,
        };
        effect_handler_context_t context = { .value = cases[i].value, .ident = cases[i].ident };
        state_i = 0;
        Rand_state_init(cases[i].seed);
        Rand_quick = false;
        player = &subject;
        messages_init();
        message_events = 0;
        event_add_handler(EVENT_MESSAGE, observe_message, NULL);
        bool result = effect_handler_HEAL_HP(&context);
        event_remove_handler(EVENT_MESSAGE, observe_message, NULL);
        int next = randint0(100000);

        printf("%s\t%" PRIu32 "\t%d\t%d\t%u\t%" PRIu32 "\t%d\t%d\t%d\t%d\t%d\t%d\t",
            cases[i].name, cases[i].seed, cases[i].hp, cases[i].maximum,
            (unsigned)cases[i].fraction, cases[i].redraw, cases[i].ident,
            cases[i].value.base, cases[i].value.dice, cases[i].value.sides,
            cases[i].value.m_bonus, result);
        printf("%d\t%u\t%" PRIu32 "\t%d\t%u\t%u\t%d\t%s\n", subject.chp,
            (unsigned)subject.chp_frac, (uint32_t)subject.upkeep->redraw, context.ident,
            (unsigned)messages_num(), message_events, next, messages_num() ? message_str(0) : "-");
        messages_free();
    }
    player = NULL;
    return 0;
}
