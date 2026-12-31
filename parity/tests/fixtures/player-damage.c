#include "angband.h"
#include "game-event.h"
#include "game-input.h"
#include "message.h"
#include "player-util.h"
#include "player-timed.h"

#include <inttypes.h>

#define CASE_DEAD 1u
#define CASE_REGEN 2u
#define CASE_WIZARD 4u
#define CASE_CHEAT 8u
#define CASE_ACCEPT 16u
#define CASE_RUNNING 32u
#define CASE_SOUND 64u

static bool accept_prompt;

static bool respond(const char *prompt)
{
    printf("P\t%s\t!\n", prompt);
    return accept_prompt;
}

static void record_event(game_event_type event, game_event_data *data, void *user)
{
    printf("E\t%d\n", (int)event);
}

static const game_event_type observed[] = {
    EVENT_INPUT_FLUSH, EVENT_PLAYERMOVED, EVENT_MAP, EVENT_MESSAGE, EVENT_SOUND,
    EVENT_BELL, EVENT_MESSAGE_FLUSH, EVENT_CHEAT_DEATH,
};

static void run(const char *scenario, int hp, int mana, int damage, int bloodlust,
    unsigned flags, uint32_t seed, const char *cause)
{
    struct player_upkeep upkeep = { 0 };
    int16_t timed[TMD_MAX] = { 0 };
    struct player actor = {
        .upkeep = &upkeep, .timed = timed, .lev = 7, .mhp = 100, .chp = hp,
        .chp_frac = 13, .msp = mana, .csp = 1, .csp_frac = 59, .total_winner = 1,
    };
    player = &actor;
    actor.opts.hitpoint_warn = 5;
    actor.is_dead = (flags & CASE_DEAD) != 0;
    actor.wizard = (flags & CASE_WIZARD) != 0;
    actor.opts.opt[OPT_cheat_live] = (flags & CASE_CHEAT) != 0;
    actor.opts.opt[OPT_use_sound] = (flags & CASE_SOUND) != 0;
    if (flags & CASE_REGEN) pf_on(actor.state.pflags, PF_COMBAT_REGEN);
    if (flags & CASE_RUNNING) {
        upkeep.running = 4;
        upkeep.resting = 3;
    }
    timed[TMD_BLOODLUST] = bloodlust;
    my_strcpy(actor.died_from, "old cause", sizeof(actor.died_from));
    messages_init();
    Rand_quick = true;
    Rand_value = seed;
    accept_prompt = (flags & CASE_ACCEPT) != 0;
    get_check_hook = respond;
    for (size_t i = 0; i < N_ELEMENTS(observed); ++i) {
        event_add_handler(observed[i], record_event, NULL);
    }

    printf("C\t%s\n", scenario);
    take_hit(&actor, damage, cause);
    printf("R\t%d\t%u\t%d\t%u\t%d\t%u\t%" PRIu32 "\t%" PRIu32 "\t%d\t%d\t%" PRIu32 "\t%s\n",
        actor.chp, (unsigned)actor.chp_frac, actor.csp, (unsigned)actor.csp_frac,
        actor.is_dead, (unsigned)actor.total_winner, upkeep.redraw, upkeep.update,
        upkeep.running, upkeep.resting, Rand_value, actor.died_from);
    for (int i = messages_num() - 1; i >= 0; --i) {
        printf("M\t%u\t%s\t!\n", (unsigned)message_type(i), message_str(i));
    }

    for (size_t i = 0; i < N_ELEMENTS(observed); ++i) {
        event_remove_handler(observed[i], record_event, NULL);
    }
    get_check_hook = NULL;
    messages_free();
    player = NULL;
}

int main(void)
{
    char long_cause[96];
    memset(long_cause, 'x', sizeof(long_cause) - 1);
    long_cause[sizeof(long_cause) - 1] = '\0';
    run("zero", 20, 12, 0, 0, CASE_RUNNING, 17, "blunt damage");
    run("negative", 20, 12, -5, 0, CASE_REGEN, 17, "blunt damage");
    run("already-dead", 20, 12, 10, 0, CASE_DEAD | CASE_RUNNING, 17, "blunt damage");
    run("exact-zero", 15, 12, 15, 0, 0, 17, "blunt damage");
    run("equal-warning", 51, 12, 1, 0, 0, 17, "blunt damage");
    run("new-warning", 51, 12, 2, 0, CASE_SOUND, 17, "blunt damage");
    run("below-warning", 49, 12, 1, 0, 0, 17, "blunt damage");
    run("old-equals-warning", 50, 12, 1, 0, 0, 17, "blunt damage");
    run("regen", 85, 12, 6, 0, CASE_REGEN, 17, "blunt damage");
    run("regen-minimum", 85, 5, 6, 0, CASE_REGEN, 17, "blunt damage");
    run("regen-clamp", 85, 2, 20, 0, CASE_REGEN, 17, "blunt damage");
    run("poison", 85, 12, 9, 0, CASE_REGEN, 17, "poison");
    run("wound", 85, 12, 9, 0, CASE_REGEN, 17, "a fatal wound");
    run("starvation", 85, 12, 9, 0, CASE_REGEN, 17, "starvation");
    run("ordinary-death", 4, 12, 5, 0, CASE_SOUND, 17, "lava");
    run("wizard-accept", 4, 12, 5, 0, CASE_WIZARD | CASE_ACCEPT, 17, "lava");
    run("wizard-decline", 4, 12, 5, 0, CASE_WIZARD, 17, "lava");
    run("cheat-decline", 4, 12, 5, 0, CASE_CHEAT, 17, "lava");
    run("bloodlust", 4, 12, 6, 3, 0, 17, "lava");
    run("bloodlust-quoted", 4, 12, 6, 3, 0, 0, "lava");
    run("bloodlust-overkill", 4, 12, 16, 3, 0, 17, "lava");
    run("long-cause", 4, 12, 5, 0, 0, 17, long_cause);
    run("interrupt-running", 80, 12, 5, 0, CASE_RUNNING, 17, "blunt damage");
    return 0;
}
