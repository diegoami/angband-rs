#include <inttypes.h>

#include "angband.h"
#include "effects.h"
#include "game-input.h"
#include "init.h"
#include "player-birth.h"
#include "player-timed.h"
#include "player-util.h"

struct step {
    int effect;
    const char *dice;
};

static int choice;
static int prompts;

static int select_effect(const char *prompt, struct effect *effect, int count,
    bool allow_random)
{
    if (!effect || count != 2 || !allow_random) quit("unexpected effect selection prompt");
    ++prompts;
    return choice;
}

static int run_chain(int mode, uint32_t seed, const struct step *steps, size_t count)
{
    struct effect chain[8] = { { 0 } };
    struct source origin = mode == 9 ? source_none() : source_player();
    bool identified = false, completed;
    size_t i;
    if (count > N_ELEMENTS(chain)) return 4;
    for (i = 0; i < count; ++i) {
        chain[i].index = steps[i].effect;
        chain[i].subtype = TMD_STUN;
        if (steps[i].dice) {
            chain[i].dice = dice_new();
            if (!dice_parse_string(chain[i].dice, steps[i].dice)) return 5;
        }
        if (i + 1 < count) chain[i].next = &chain[i + 1];
    }
    player->timed[TMD_STUN] = 0;
    Rand_quick = true;
    Rand_value = seed;
    prompts = 0;
    choice = mode == 3 ? 0 : mode == 5 ? -2 : -1;
    get_effect_from_list_hook = (mode >= 3 && mode <= 5) || mode == 9 || mode == 10
        ? select_effect : NULL;
    completed = effect_do(&chain[0], origin, NULL, &identified, true, 0, 0, 0, NULL);
    printf("%d\t%" PRIu32 "\t%d\t%d\t%d\t%d\t%d\n", mode, seed, completed,
        identified, player->timed[TMD_STUN], prompts, randint0(100000));
    for (i = 0; i < count; ++i) dice_free(chain[i].dice);
    get_effect_from_list_hook = NULL;
    return 0;
}

int main(int argc, char **argv)
{
    static const uint32_t seeds[] = { 1, 2, 17, 47, 123, 837 };
    static const struct step ordinary[] = {
        { EF_SET_VALUE, "5" }, { EF_TIMED_INC_NO_RES, "2" },
        { EF_CLEAR_VALUE, NULL }, { EF_TIMED_INC_NO_RES, "3" },
    };
    static const struct step random[] = {
        { EF_RANDOM, "2" }, { EF_TIMED_INC_NO_RES, "1+d3" },
        { EF_TIMED_INC_NO_RES, "4" }, { EF_TIMED_INC_NO_RES, "2" },
    };
    static const struct step select[] = {
        { EF_SELECT, "2" }, { EF_TIMED_INC_NO_RES, "1+d3" },
        { EF_TIMED_INC_NO_RES, "4" }, { EF_TIMED_INC_NO_RES, "2" },
    };
    static const struct step zero[] = {
        { EF_TIMED_INC_NO_RES, "2" }, { EF_RANDOM, NULL }, { EF_TIMED_INC_NO_RES, "4" },
    };
    static const struct step short_list[] = { { EF_RANDOM, "3" }, { EF_TIMED_INC_NO_RES, "4" } };
    static const struct step inherited[] = {
        { EF_RANDOM, "1+d2" }, { EF_TIMED_INC_NO_RES, NULL },
        { EF_TIMED_INC_NO_RES, NULL }, { EF_TIMED_INC_NO_RES, NULL },
    };
    static const struct step cancel_after[] = {
        { EF_TIMED_INC_NO_RES, "3" }, { EF_SELECT, "2" },
        { EF_TIMED_INC_NO_RES, "1" }, { EF_TIMED_INC_NO_RES, "2" },
    };
    static const struct step nested[] = {
        { EF_RANDOM, "2" }, { EF_RANDOM, "2" },
        { EF_TIMED_INC_NO_RES, "4" }, { EF_TIMED_INC_NO_RES, "2" },
    };
    static const struct scenario {
        const struct step *steps;
        size_t count;
    } scenarios[] = {
        { ordinary, N_ELEMENTS(ordinary) }, { random, N_ELEMENTS(random) },
        { select, N_ELEMENTS(select) }, { select, N_ELEMENTS(select) },
        { select, N_ELEMENTS(select) }, { select, N_ELEMENTS(select) },
        { zero, N_ELEMENTS(zero) }, { short_list, N_ELEMENTS(short_list) },
        { inherited, N_ELEMENTS(inherited) }, { select, N_ELEMENTS(select) },
        { cancel_after, N_ELEMENTS(cancel_after) }, { nested, N_ELEMENTS(nested) },
    };
    size_t mode, seed;
    if (argc != 2) return 1;
    init_file_paths("./lib/", "./lib/", argv[1]);
    init_angband();
    create_needed_dirs();
    player_init(player);
    options_init_defaults(&player->opts);
    player->opts.opt[OPT_birth_randarts] = false;
    Rand_state_init(17);
    if (!player_make_simple(NULL, NULL, "M6Fixture")) return 2;
    puts("mode\tseed\tcompleted\tidentified\tstun\tprompts\tnext_rng");
    for (mode = 0; mode < N_ELEMENTS(scenarios); ++mode) {
        for (seed = 0; seed < N_ELEMENTS(seeds); ++seed) {
            int error = run_chain(mode, seeds[seed], scenarios[mode].steps, scenarios[mode].count);
            if (error) return error;
        }
    }
    cleanup_angband();
    return 0;
}
