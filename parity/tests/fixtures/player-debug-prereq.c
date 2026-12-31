#include "angband.h"
#include "game-input.h"
#include "player.h"
#include "player-util.h"

static bool reply;
static int calls;

static bool confirm(void)
{
    ++calls;
    return reply;
}

int main(void)
{
    const uint16_t flags[] = { 0, NOSCORE_WIZARD, NOSCORE_DEBUG, NOSCORE_DEBUG | NOSCORE_WIZARD };
    confirm_debug_hook = confirm;
    puts("previous\tconsent\tallowed\tflags\tprompts");
    for (size_t i = 0; i < N_ELEMENTS(flags); ++i) {
        for (int consent = 0; consent <= 1; ++consent) {
            struct player character = { .noscore = flags[i] };
            player = &character;
            reply = consent != 0;
            calls = 0;
            bool allowed = player_can_debug_prereq();
            printf("%u\t%d\t%d\t%u\t%d\n", (unsigned)flags[i], consent, allowed,
                (unsigned)character.noscore, calls);
        }
    }
    player = NULL;
    confirm_debug_hook = NULL;
    return 0;
}
